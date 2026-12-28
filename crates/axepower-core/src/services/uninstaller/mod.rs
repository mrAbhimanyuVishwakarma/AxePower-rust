pub mod leftovers;
pub mod treemap;

use crate::models::{
    ApplicationType, CertificateStatus, InstalledApplication, UninstallOutcome, UninstallPlan,
    UninstallResult, UninstallerKind,
};
use crate::services::processes::{executable_exists, run_program};
use chrono::Utc;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub fn detect_uninstaller_kind(uninstall_string: &str, app_type: ApplicationType) -> UninstallerKind {
    if matches!(app_type, ApplicationType::Msix) {
        return UninstallerKind::Appx;
    }
    if matches!(app_type, ApplicationType::Deb) {
        return UninstallerKind::Dpkg;
    }
    if matches!(app_type, ApplicationType::Flatpak) {
        return UninstallerKind::Flatpak;
    }
    if matches!(app_type, ApplicationType::Snap) {
        return UninstallerKind::Snap;
    }
    let low = uninstall_string.to_ascii_lowercase();
    if low.contains("msiexec") {
        UninstallerKind::Msi
    } else if low.contains("unins0") {
        UninstallerKind::InnoSetup
    } else if low.contains("nsis") || low.contains("uninstall.exe") {
        UninstallerKind::Nsis
    } else if low.contains("--uninstall") && low.contains("update.exe") {
        UninstallerKind::Squirrel
    } else if low.contains("installshield") {
        UninstallerKind::InstallShield
    } else if low.is_empty() {
        UninstallerKind::Unknown
    } else {
        UninstallerKind::Custom
    }
}

pub fn interpret_exit_code(code: i32) -> UninstallOutcome {
    match code {
        0 => UninstallOutcome::Success,
        3010 | 1641 => UninstallOutcome::RebootRequired,
        1602 | 1223 => UninstallOutcome::Cancelled,
        _ => UninstallOutcome::Failed,
    }
}

pub fn is_protected_app(name: &str, publisher: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let p = publisher.to_ascii_lowercase();
    n.contains("windows defender")
        || n.contains("microsoft visual c++")
        || n.contains("microsoft edge webview2")
        || n.contains("axepower")
        || (p == "debian" && matches!(n.as_str(), "libc6" | "systemd" | "bash" | "coreutils" | "dpkg" | "apt"))
}

pub struct ApplicationDiscoveryService;

impl ApplicationDiscoveryService {
    pub fn discover_installed() -> Vec<InstalledApplication> {
        #[cfg(windows)]
        {
            Self::discover_windows()
        }
        #[cfg(not(windows))]
        {
            Self::discover_linux()
        }
    }

    #[cfg(windows)]
    fn discover_windows() -> Vec<InstalledApplication> {
        let script = r#"
$paths = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
Get-ItemProperty $paths -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName } |
  Select-Object DisplayName, Publisher, DisplayVersion, InstallDate, InstallLocation, UninstallString, QuietUninstallString, EstimatedSize, SystemComponent, PSPath |
  ConvertTo-Json -Compress
"#;
        let res = run_program("powershell", &["-NoProfile", "-Command", script]);
        if !res.succeeded || res.stdout.trim().is_empty() {
            return Vec::new();
        }
        let val: serde_json::Value = match serde_json::from_str(&res.stdout) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };
        let rows = match val {
            serde_json::Value::Array(arr) => arr,
            obj @ serde_json::Value::Object(_) => vec![obj],
            _ => return Vec::new(),
        };
        let mut apps = Vec::new();
        for (idx, r) in rows.into_iter().enumerate() {
            let display_name = r["DisplayName"].as_str().unwrap_or_default().trim().to_string();
            if display_name.is_empty() {
                continue;
            }
            let publisher = r["Publisher"].as_str().unwrap_or("Unknown").to_string();
            let uninstall_string = r["UninstallString"].as_str().unwrap_or_default().to_string();
            let quiet = r["QuietUninstallString"].as_str().unwrap_or_default().to_string();
            let size_kb = r["EstimatedSize"].as_u64().unwrap_or(0);
            let sys_comp = r["SystemComponent"].as_u64().unwrap_or(0) == 1;
            let app_type = ApplicationType::Win32;
            apps.push(InstalledApplication {
                id: format!("win32-{idx}"),
                is_protected: is_protected_app(&display_name, &publisher),
                is_broken: uninstall_string.trim().is_empty(),
                uninstaller_kind: detect_uninstaller_kind(&uninstall_string, app_type),
                display_name,
                publisher,
                version: r["DisplayVersion"].as_str().unwrap_or("").to_string(),
                install_date: r["InstallDate"].as_str().unwrap_or("").to_string(),
                install_location: r["InstallLocation"].as_str().unwrap_or("").to_string(),
                uninstall_string,
                quiet_uninstall_string: quiet,
                estimated_size_bytes: size_kb * 1024,
                app_type,
                registry_key: r["PSPath"].as_str().unwrap_or("").to_string(),
                is_system_component: sys_comp,
                certificate_status: CertificateStatus::Unknown,
                discovery_source: "Registry ARP".to_string(),
            });
        }
        apps.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        apps
    }

    #[cfg(not(windows))]
    fn discover_linux() -> Vec<InstalledApplication> {
        let mut apps = Vec::new();
        if executable_exists("dpkg-query") {
            let res = run_program(
                "dpkg-query",
                &[
                    "-W",
                    "-f=${Package}\t${Version}\t${Installed-Size}\t${Maintainer}\t${Status}\n",
                ],
            );
            if res.succeeded {
                for line in res.stdout.lines() {
                    let cols: Vec<&str> = line.split('\t').collect();
                    if cols.len() < 5 || !cols[4].contains("installed") {
                        continue;
                    }
                    let name = cols[0].to_string();
                    let version = cols[1].to_string();
                    let size_kb = cols[2].parse::<u64>().unwrap_or(0);
                    let maintainer = cols[3].split('<').next().unwrap_or("Linux").trim().to_string();
                    let sys = name.starts_with("lib") || name.ends_with("-common") || name.ends_with("-data");
                    apps.push(InstalledApplication {
                        id: format!("deb-{name}"),
                        is_protected: is_protected_app(&name, &maintainer),
                        display_name: name.clone(),
                        publisher: maintainer,
                        version,
                        install_date: String::new(),
                        install_location: "/usr".to_string(),
                        uninstall_string: format!("apt remove {name}"),
                        quiet_uninstall_string: format!("apt remove -y {name}"),
                        estimated_size_bytes: size_kb * 1024,
                        app_type: ApplicationType::Deb,
                        uninstaller_kind: UninstallerKind::Dpkg,
                        registry_key: String::new(),
                        is_system_component: sys,
                        is_broken: false,
                        certificate_status: CertificateStatus::Trusted,
                        discovery_source: "dpkg".to_string(),
                    });
                }
            }
        }
        apps.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        apps
    }

    pub fn build_plan(app: &InstalledApplication, quiet: bool, backup: bool, scan_leftovers: bool) -> UninstallPlan {
        let mut warnings = Vec::new();
        if app.is_protected {
            warnings.push("This application is marked protected and cannot be removed automatically.".to_string());
        }
        if app.is_broken {
            warnings.push("Uninstall command is missing or broken; only entry cleanup may be available.".to_string());
        }
        let preview = if quiet && !app.quiet_uninstall_string.is_empty() {
            app.quiet_uninstall_string.clone()
        } else {
            app.uninstall_string.clone()
        };
        UninstallPlan {
            app: app.clone(),
            use_quiet_mode: quiet,
            create_restore_point: true,
            backup_registry: backup,
            scan_leftovers,
            command_preview: preview,
            warnings,
        }
    }

    pub fn default_leftover_roots() -> Vec<PathBuf> {
        let mut roots = Vec::new();
        if let Some(d) = dirs::data_local_dir() {
            roots.push(d);
        }
        if let Some(c) = dirs::config_dir() {
            roots.push(c);
        }
        if let Some(cache) = dirs::cache_dir() {
            roots.push(cache);
        }
        roots
    }
}

#[derive(Clone)]
pub struct UninstallHistoryService {
    path: Option<PathBuf>,
    entries: Arc<Mutex<Vec<UninstallResult>>>,
}

impl UninstallHistoryService {
    pub fn in_memory() -> Self {
        Self {
            path: None,
            entries: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn with_file(path: PathBuf) -> Self {
        let entries = if path.is_file() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        Self {
            path: Some(path),
            entries: Arc::new(Mutex::new(entries)),
        }
    }

    pub fn record(&self, result: UninstallResult) {
        if let Ok(mut g) = self.entries.lock() {
            g.push(result);
            if let Some(ref p) = self.path {
                let _ = p.parent().map(fs::create_dir_all);
                if let Ok(json) = serde_json::to_string_pretty(&*g) {
                    let _ = fs::write(p, json);
                }
            }
        }
    }

    pub fn list(&self) -> Vec<UninstallResult> {
        self.entries
            .lock()
            .map(|g| g.iter().rev().cloned().collect())
            .unwrap_or_default()
    }

    pub fn record_simulated(app: &InstalledApplication, msg: String) -> UninstallResult {
        UninstallResult {
            app_id: app.id.clone(),
            app_name: app.display_name.clone(),
            outcome: UninstallOutcome::Success,
            exit_code: 0,
            message: msg,
            leftovers_found: 0,
            leftovers_removed: 0,
            bytes_reclaimed: 0,
            timestamp: Utc::now(),
        }
    }
}
