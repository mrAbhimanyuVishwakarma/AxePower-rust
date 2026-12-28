use crate::models::{CommandResult, SoftwarePackageItem};
use crate::services::processes::{executable_exists, run_program, validate_launch_uri, DEFAULT_ALLOWED_SCHEMES};
use crate::services::LogService;
use std::collections::HashSet;

pub fn is_valid_catalog_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn is_valid_winget_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id.len() <= 128
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+'))
}

pub fn validate_package(item: &SoftwarePackageItem) -> Option<String> {
    if !is_valid_catalog_id(&item.id) {
        return Some("id must use lower-case letters, digits and dashes".to_string());
    }
    if item.name.trim().is_empty() {
        return Some("missing name".to_string());
    }
    if !item.winget_id.is_empty() && !is_valid_winget_id(&item.winget_id) {
        return Some("invalid WinGet identifier".to_string());
    }
    if !item.web_url.is_empty() && validate_launch_uri(&item.web_url, &["https", "http"]).is_err() {
        return Some("web_url must be plain https/http".to_string());
    }
    if !item.launch_protocol_or_exe.is_empty()
        && item.launch_protocol_or_exe.contains("://")
        && validate_launch_uri(&item.launch_protocol_or_exe, DEFAULT_ALLOWED_SCHEMES).is_err()
    {
        return Some("launch protocol not in allow-list".to_string());
    }
    None
}

pub struct SoftwareCatalog {
    items: Vec<SoftwarePackageItem>,
    rejected: Vec<(String, String)>,
}

impl SoftwareCatalog {
    pub fn create_default(log: Option<&LogService>) -> Self {
        let mut items = Vec::new();
        let mut rejected = Vec::new();
        let mut seen = HashSet::new();

        for item in default_catalog_items() {
            let err = validate_package(&item).or_else(|| {
                if seen.insert(item.id.clone()) {
                    None
                } else {
                    Some("duplicate id".to_string())
                }
            });
            if let Some(problem) = err {
                if let Some(l) = log {
                    l.warn("SoftwareHub", format!("Rejected '{}': {problem}", item.id));
                }
                rejected.push((item.id, problem));
            } else {
                items.push(item);
            }
        }
        Self { items, rejected }
    }

    pub fn items(&self) -> &[SoftwarePackageItem] {
        &self.items
    }

    pub fn rejected(&self) -> &[(String, String)] {
        &self.rejected
    }

    pub fn install_package(item: &SoftwarePackageItem) -> CommandResult {
        #[cfg(windows)]
        {
            if !item.winget_id.is_empty() && is_valid_winget_id(&item.winget_id) {
                return run_program(
                    "winget",
                    &[
                        "install",
                        "--id",
                        &item.winget_id,
                        "--exact",
                        "--accept-package-agreements",
                        "--accept-source-agreements",
                    ],
                );
            }
            CommandResult::err(&item.id, -1, "No WinGet ID available; use Official Download link.", 0)
        }
        #[cfg(not(windows))]
        {
            if !item.linux_pkg.is_empty() && executable_exists("flatpak") && item.linux_pkg.contains('.') {
                return run_program("flatpak", &["install", "-y", &item.linux_pkg]);
            }
            CommandResult::err(
                &item.id,
                -1,
                "Automated install uses WinGet on Windows (or flatpak for Linux packages).",
                0,
            )
        }
    }

    pub fn list_available_upgrades() -> Vec<(String, String, String, String)> {
        #[cfg(windows)]
        {
            if !executable_exists("winget") {
                return Vec::new();
            }
            let res = run_program("winget", &["upgrade", "--accept-source-agreements"]);
            if !res.succeeded {
                return Vec::new();
            }
            res.stdout
                .lines()
                .filter_map(|l| {
                    let cols: Vec<&str> = l.split_whitespace().collect();
                    if cols.len() >= 4 && cols[1].contains('.') {
                        Some((
                            cols[0].to_string(),
                            cols[1].to_string(),
                            cols[2].to_string(),
                            cols[3].to_string(),
                        ))
                    } else {
                        None
                    }
                })
                .collect()
        }
        #[cfg(not(windows))]
        {
            if executable_exists("apt") {
                let res = run_program("apt", &["list", "--upgradable"]);
                if res.succeeded {
                    return res
                        .stdout
                        .lines()
                        .skip(1)
                        .filter_map(|l| {
                            let name = l.split('/').next()?.trim().to_string();
                            let avail = l.split_whitespace().nth(1).unwrap_or("update").to_string();
                            if name.is_empty() {
                                None
                            } else {
                                Some((name.clone(), name, "installed".to_string(), avail))
                            }
                        })
                        .collect();
                }
            }
            Vec::new()
        }
    }
}

fn pkg(
    id: &str,
    winget_id: &str,
    linux_pkg: &str,
    name: &str,
    category: &str,
    description: &str,
    web_url: &str,
) -> SoftwarePackageItem {
    SoftwarePackageItem {
        id: id.to_string(),
        winget_id: winget_id.to_string(),
        linux_pkg: linux_pkg.to_string(),
        name: name.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        web_url: web_url.to_string(),
        custom_web_url: String::new(),
        local_installer_path: String::new(),
        launch_protocol_or_exe: String::new(),
        is_installed: false,
        installed_version: None,
        available_version: None,
    }
}

fn default_catalog_items() -> Vec<SoftwarePackageItem> {
    vec![
        pkg("vcredist", "Microsoft.VCRedist.2015+.x64", "", "Visual C++ All-in-One (2015-2022)", "Runtimes", "Required runtime libraries for most Windows games and apps.", "https://aka.ms/vs/17/release/vc_redist.x64.exe"),
        pkg("directx", "Microsoft.DirectX", "", "DirectX End-User Runtime", "Runtimes", "Legacy DirectX 9/10/11 runtime dependencies for PC gaming.", "https://www.microsoft.com/en-us/download/details.aspx?id=35"),
        pkg("dotnet10", "Microsoft.DotNet.DesktopRuntime.10", "", ".NET 10 Desktop Runtime", "Runtimes", "Desktop runtime for modern .NET applications.", "https://dotnet.microsoft.com/download"),
        pkg("steam", "Valve.Steam", "com.valvesoftware.Steam", "Steam", "Gaming", "Valve's PC gaming storefront and launcher.", "https://store.steampowered.com/about/"),
        pkg("epic", "EpicGames.EpicGamesLauncher", "com.heroicgameslauncher.hgl", "Epic Games Launcher", "Gaming", "Epic Games Store launcher (Heroic on Linux).", "https://store.epicgames.com/"),
        pkg("gog", "GOG.Galaxy", "", "GOG Galaxy", "Gaming", "DRM-free game library client.", "https://www.gog.com/galaxy"),
        pkg("ubisoft", "Ubisoft.Connect", "", "Ubisoft Connect", "Gaming", "Ubisoft game launcher and overlay.", "https://www.ubisoft.com/en-us/ubisoft-connect"),
        pkg("battlenet", "Blizzard.BattleNet", "", "Battle.net", "Gaming", "Blizzard launcher.", "https://www.blizzard.com/apps/battle.net/desktop"),
        pkg("ea", "ElectronicArts.EADesktop", "", "EA App", "Gaming", "EA desktop game client.", "https://www.ea.com/ea-app"),
        pkg("afterburner", "Guru3D.Afterburner", "", "MSI Afterburner", "Hardware & Diagnostics", "GPU tuning, fan curves, and OSD telemetry.", "https://www.msi.com/Landing/afterburner/graphics-cards"),
        pkg("cpuz", "CPUID.CPU-Z", "", "CPU-Z", "Hardware & Diagnostics", "Detailed CPU, motherboard, and RAM identification.", "https://www.cpuid.com/softwares/cpu-z.html"),
        pkg("gpuz", "TechPowerUp.GPU-Z", "", "GPU-Z", "Hardware & Diagnostics", "Graphics subsystem information and live sensors.", "https://www.techpowerup.com/gpuz/"),
        pkg("hwinfo", "REALiX.HWiNFO", "", "HWiNFO", "Hardware & Diagnostics", "Comprehensive hardware analysis and monitoring.", "https://www.hwinfo.com/"),
        pkg("crystaldisk", "CrystalDewWorld.CrystalDiskInfo", "", "CrystalDiskInfo", "Hardware & Diagnostics", "SSD/HDD S.M.A.R.T. health and temperature monitor.", "https://crystalmark.info/en/software/crystaldiskinfo/"),
        pkg("7zip", "7zip.7zip", "", "7-Zip", "Utilities", "High-compression open-source file archiver.", "https://www.7-zip.org/"),
        pkg("powertoys", "Microsoft.PowerToys", "", "Microsoft PowerToys", "Utilities", "Power user utilities for Windows 10/11.", "https://learn.microsoft.com/en-us/windows/powertoys/"),
        pkg("sharex", "ShareX.ShareX", "org.flameshot.Flameshot", "ShareX", "Utilities", "Screen capture, annotation, and recording.", "https://getsharex.com/"),
        pkg("obs", "OBSProject.OBSStudio", "com.obsproject.Studio", "OBS Studio", "Creator", "Open-source live streaming and screen recording.", "https://obsproject.com/"),
        pkg("audacity", "Audacity.Audacity", "org.audacityteam.Audacity", "Audacity", "Creator", "Multi-track audio editor and recorder.", "https://www.audacityteam.org/"),
        pkg("gimp", "GIMP.GIMP", "org.gimp.GIMP", "GIMP", "Creator", "GNU Image Manipulation Program.", "https://www.gimp.org/"),
        pkg("blender", "BlenderFoundation.Blender", "org.blender.Blender", "Blender", "Creator", "3D modeling, sculpting, animation, and rendering.", "https://www.blender.org/"),
        pkg("handbrake", "HandBrake.HandBrake", "fr.handbrake.ghb", "HandBrake", "Creator", "Open-source video transcoder.", "https://handbrake.fr/"),
        pkg("davinci", "BlackmagicDesign.DaVinciResolve", "", "DaVinci Resolve", "Creator", "Professional editing, color grading, and audio post.", "https://www.blackmagicdesign.com/products/davinciresolve"),
        pkg("ninite", "", "", "Ninite Custom Bundle", "Utilities", "Zero-click multi-app installer builder.", "https://ninite.com/"),
        pkg("peace", "PeterVerbeek.PeaceEqualizer", "", "Peace Equalizer", "Audio", "System-wide parametric EQ UI for Equalizer APO.", "https://sourceforge.net/projects/peace-equalizer-apo-extension/"),
        pkg("vlc", "VideoLAN.VLC", "org.videolan.VLC", "VLC Media Player", "Media", "Universal cross-platform media player.", "https://www.videolan.org/vlc/"),
    ]
}
