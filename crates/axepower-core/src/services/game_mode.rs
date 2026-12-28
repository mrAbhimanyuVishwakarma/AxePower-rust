use crate::models::{BackgroundAppInfo, InstalledGameInfo, PowerMode, SystemServiceInfo};
use crate::services::processes::open_url_safe;
use crate::services::LogService;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use sysinfo::System;

/// Multi-platform game library scanner (Steam, Epic, GOG, Heroic, Lutris, custom executables).
pub struct GameScannerService;

impl GameScannerService {
    pub fn scan_all(custom: &[InstalledGameInfo]) -> Vec<InstalledGameInfo> {
        let mut games = Vec::new();
        let mut seen = HashSet::new();

        for g in custom {
            if seen.insert(g.id.clone()) {
                games.push(g.clone());
            }
        }

        for g in Self::scan_steam() {
            if seen.insert(g.id.clone()) {
                games.push(g);
            }
        }

        #[cfg(windows)]
        {
            for g in Self::scan_epic_windows() {
                if seen.insert(g.id.clone()) {
                    games.push(g);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            for g in Self::scan_heroic_linux() {
                if seen.insert(g.id.clone()) {
                    games.push(g);
                }
            }
        }

        games.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        games
    }

    fn steam_roots() -> Vec<PathBuf> {
        let mut roots = Vec::new();
        #[cfg(windows)]
        {
            roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
            roots.push(PathBuf::from(r"C:\Program Files\Steam"));
        }
        #[cfg(not(windows))]
        {
            if let Some(home) = dirs::home_dir() {
                roots.push(home.join(".steam/steam"));
                roots.push(home.join(".local/share/Steam"));
                roots.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
            }
        }
        roots
    }

    fn scan_steam() -> Vec<InstalledGameInfo> {
        let mut out = Vec::new();
        let mut libs = Vec::new();
        for root in Self::steam_roots() {
            if root.is_dir() {
                libs.push(root.clone());
                let vdf = root.join("steamapps/libraryfolders.vdf");
                if let Ok(content) = fs::read_to_string(vdf) {
                    for line in content.lines() {
                        if line.contains("\"path\"") {
                            let parts: Vec<&str> = line.split('"').collect();
                            if parts.len() >= 4 {
                                libs.push(PathBuf::from(parts[3].replace("\\\\", "\\")));
                            }
                        }
                    }
                }
            }
        }

        for lib in libs {
            let apps = lib.join("steamapps");
            let Ok(entries) = fs::read_dir(&apps) else {
                continue;
            };
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                    continue;
                }
                let Ok(acf) = fs::read_to_string(&p) else {
                    continue;
                };
                if let Some((appid, title, installdir)) = parse_steam_acf(&acf) {
                    // Skip Steamworks Common Redistributables / Proton runtimes.
                    let low = title.to_ascii_lowercase();
                    if low.contains("steamworks common")
                        || low.starts_with("proton ")
                        || low.contains("steam linux runtime")
                    {
                        continue;
                    }
                    let full_dir = apps.join("common").join(&installdir);
                    out.push(InstalledGameInfo {
                        id: format!("steam-{appid}"),
                        name: title,
                        platform: "Steam".to_string(),
                        install_path: full_dir.to_string_lossy().to_string(),
                        executable_path: String::new(),
                        executable_name: installdir,
                        preferred_mode: PowerMode::GameMode,
                        prefer_dedicated_gpu: true,
                        poster_path: None,
                        launch_uri: Some(format!("steam://rungameid/{appid}")),
                    });
                }
            }
        }
        out
    }

    #[cfg(windows)]
    fn scan_epic_windows() -> Vec<InstalledGameInfo> {
        let mut out = Vec::new();
        let manifests = Path::new(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
        let Ok(entries) = fs::read_dir(manifests) else {
            return out;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("item") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let name = v["DisplayName"].as_str().unwrap_or_default().to_string();
                    let app_name = v["AppName"].as_str().unwrap_or_default().to_string();
                    let loc = v["InstallLocation"].as_str().unwrap_or_default().to_string();
                    let exe = v["LaunchExecutable"].as_str().unwrap_or_default().to_string();
                    if !name.is_empty() && !app_name.is_empty() {
                        out.push(InstalledGameInfo {
                            id: format!("epic-{app_name}"),
                            name,
                            platform: "Epic Games".to_string(),
                            install_path: loc.clone(),
                            executable_path: Path::new(&loc).join(&exe).to_string_lossy().to_string(),
                            executable_name: exe,
                            preferred_mode: PowerMode::GameMode,
                            prefer_dedicated_gpu: true,
                            poster_path: None,
                            launch_uri: Some(format!(
                                "com.epicgames.launcher://apps/{app_name}?action=launch&silent=true"
                            )),
                        });
                    }
                }
            }
        }
        out
    }

    #[cfg(target_os = "linux")]
    fn scan_heroic_linux() -> Vec<InstalledGameInfo> {
        let mut out = Vec::new();
        let Some(home) = dirs::home_dir() else {
            return out;
        };
        let installed = home.join(".config/heroic/legendaryConfig/legendary/installed.json");
        if let Ok(raw) = fs::read_to_string(installed) {
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&raw) {
                for (id, v) in map {
                    let title = v["title"].as_str().unwrap_or(&id).to_string();
                    let loc = v["install_path"].as_str().unwrap_or_default().to_string();
                    let exe = v["executable"].as_str().unwrap_or_default().to_string();
                    out.push(InstalledGameInfo {
                        id: format!("heroic-{id}"),
                        name: title,
                        platform: "Heroic / Epic".to_string(),
                        install_path: loc.clone(),
                        executable_path: Path::new(&loc).join(&exe).to_string_lossy().to_string(),
                        executable_name: exe,
                        preferred_mode: PowerMode::GameMode,
                        prefer_dedicated_gpu: true,
                        poster_path: None,
                        launch_uri: None,
                    });
                }
            }
        }
        out
    }

    pub fn launch_game(game: &InstalledGameInfo) -> Result<(), String> {
        if let Some(ref uri) = game.launch_uri {
            if !uri.is_empty() {
                return open_url_safe(uri);
            }
        }
        if !game.executable_path.is_empty() && Path::new(&game.executable_path).is_file() {
            std::process::Command::new(&game.executable_path)
                .spawn()
                .map_err(|e| format!("Failed to launch {}: {e}", game.name))?;
            return Ok(());
        }
        Err(format!("No launch target configured for {}", game.name))
    }
}

fn parse_steam_acf(content: &str) -> Option<(String, String, String)> {
    let mut appid = None;
    let mut name = None;
    let mut dir = None;
    for line in content.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        if parts.len() >= 4 {
            match parts[1] {
                "appid" => appid = Some(parts[3].to_string()),
                "name" => name = Some(parts[3].to_string()),
                "installdir" => dir = Some(parts[3].to_string()),
                _ => {}
            }
        }
    }
    Some((appid?, name?, dir?))
}

/// Manages Game Mode activation state, background app lists, services, and RAM purge.
#[derive(Clone)]
pub struct GameModeService {
    log: LogService,
    active: Arc<Mutex<bool>>,
    previous_mode: Arc<Mutex<Option<PowerMode>>>,
}

impl GameModeService {
    pub fn new(log: LogService) -> Self {
        Self {
            log,
            active: Arc::new(Mutex::new(false)),
            previous_mode: Arc::new(Mutex::new(None)),
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.lock().map(|g| *g).unwrap_or(false)
    }

    pub fn set_active(&self, active: bool, prev_mode: Option<PowerMode>) {
        if let Ok(mut g) = self.active.lock() {
            *g = active;
        }
        if active {
            if let Ok(mut p) = self.previous_mode.lock() {
                *p = prev_mode;
            }
            self.log.info("GameMode", "Game Mode activated.");
        } else {
            self.log.info("GameMode", "Game Mode deactivated.");
        }
    }

    pub fn previous_mode(&self) -> Option<PowerMode> {
        self.previous_mode.lock().ok().and_then(|g| *g)
    }

    pub fn discover_background_apps(preferred_list: &[String]) -> Vec<BackgroundAppInfo> {
        let mut sys = System::new();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let protected = [
            "systemd", "init", "csrss", "wininit", "lsass", "services", "explorer", "axepower",
            "dwm", "smss", "svchost", "gnome-shell", "xorg", "wayland",
        ];
        let mut apps = Vec::new();
        for (pid, p) in sys.processes() {
            let name = p.name().to_string_lossy().to_string();
            let low = name.to_ascii_lowercase();
            let base = low.trim_end_matches(".exe");
            if protected.iter().any(|x| base == *x) {
                continue;
            }
            let mem_mb = p.memory() as f64 / (1024.0 * 1024.0);
            if mem_mb < 25.0 && !preferred_list.iter().any(|x| x.eq_ignore_ascii_case(base)) {
                continue;
            }
            let selected = preferred_list.iter().any(|x| x.eq_ignore_ascii_case(base));
            apps.push(BackgroundAppInfo {
                pid: pid.as_u32(),
                name,
                memory_mb: mem_mb,
                cpu_percent: p.cpu_usage(),
                selected,
                status: "Running".to_string(),
            });
        }
        apps.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
        apps.truncate(40);
        apps
    }

    pub fn default_optimizable_services() -> Vec<SystemServiceInfo> {
        #[cfg(windows)]
        {
            vec![
                SystemServiceInfo { name: "SysMain".into(), display_name: "SysMain (Superfetch)".into(), description: "Preloads apps into RAM".into(), status: "Running".into(), selected: false },
                SystemServiceInfo { name: "WSearch".into(), display_name: "Windows Search".into(), description: "Background file indexer".into(), status: "Running".into(), selected: false },
                SystemServiceInfo { name: "Spooler".into(), display_name: "Print Spooler".into(), description: "Printer queue daemon".into(), status: "Running".into(), selected: false },
                SystemServiceInfo { name: "DiagTrack".into(), display_name: "Connected User Experiences".into(), description: "Telemetry service".into(), status: "Running".into(), selected: false },
            ]
        }
        #[cfg(not(windows))]
        {
            vec![
                SystemServiceInfo { name: "tracker-miner-fs-3".into(), display_name: "GNOME File Indexer".into(), description: "Background desktop file indexing".into(), status: "Idle".into(), selected: false },
                SystemServiceInfo { name: "cups".into(), display_name: "CUPS Print Service".into(), description: "Background print spooler".into(), status: "Idle".into(), selected: false },
                SystemServiceInfo { name: "bluetooth".into(), display_name: "Bluetooth Daemon".into(), description: "Wireless peripheral service".into(), status: "Idle".into(), selected: false },
                SystemServiceInfo { name: "packagekit".into(), display_name: "PackageKit Updater".into(), description: "Background package metadata refreshes".into(), status: "Idle".into(), selected: false },
            ]
        }
    }

    pub fn close_selected_apps(&self, pids: &[u32]) -> (usize, usize) {
        let mut sys = System::new();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut closed = 0;
        let mut failed = 0;
        for &pid in pids {
            if let Some(p) = sys.process(sysinfo::Pid::from_u32(pid)) {
                if p.kill() {
                    closed += 1;
                } else {
                    failed += 1;
                }
            }
        }
        self.log
            .info("GameMode", format!("Closed {closed} background apps ({failed} failed)."));
        (closed, failed)
    }
}
