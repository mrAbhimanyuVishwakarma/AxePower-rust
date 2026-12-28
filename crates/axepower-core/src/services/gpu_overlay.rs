use crate::services::processes::{executable_exists, open_url_safe, run_program};
use serde::{Deserialize, Serialize};
use sysinfo::System;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverlayProviderKind {
    AxePowerBuiltIn,
    Steam,
    Nvidia,
    AmdRadeon,
    IntelGraphics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuOverlayCompanion {
    pub kind: OverlayProviderKind,
    pub name: String,
    pub hotkey: String,
    pub description: String,
    pub detected: bool,
    pub running: bool,
    pub process_names: Vec<String>,
    pub download_url: String,
    pub launch_target: String,
}

/// Detects GPU vendor & available built-in overlays (Steam, NVIDIA, AMD Radeon, Intel)
/// so users can toggle one overlay without running redundant background apps.
pub fn detect_overlay_companions() -> Vec<GpuOverlayCompanion> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let running_names: Vec<String> = sys
        .processes()
        .values()
        .map(|p| p.name().to_string_lossy().to_ascii_lowercase())
        .collect();

    let is_running = |patterns: &[&str]| -> bool {
        running_names
            .iter()
            .any(|n| patterns.iter().any(|pat| n.contains(pat)))
    };

    let has_nvidia_hw = executable_exists("nvidia-smi")
        || is_running(&["nvcontainer", "nvidia overlay", "nvidia share"]);
    let has_amd_hw = is_running(&["radeonsoftware", "amdrsserv", "amdow"])
        || std::path::Path::new("/sys/module/amdgpu").exists();
    let has_intel_hw = is_running(&["arccontrol", "intelgraphicssoftware", "igcctray"])
        || std::path::Path::new("/sys/module/i915").exists()
        || std::path::Path::new("/sys/module/xe").exists();
    let has_steam = is_running(&["steam"])
        || executable_exists("steam")
        || std::path::Path::new(r"C:\Program Files (x86)\Steam\steam.exe").exists();

    vec![
        GpuOverlayCompanion {
            kind: OverlayProviderKind::AxePowerBuiltIn,
            name: "AxePower Built-in HUD".into(),
            hotkey: "Ctrl+Shift+O".into(),
            description: "100% pure Rust native overlay — zero extra background app needed.".into(),
            detected: true,
            running: true,
            process_names: vec![],
            download_url: crate::RUST_REPO_URL.into(),
            launch_target: String::new(),
        },
        GpuOverlayCompanion {
            kind: OverlayProviderKind::Steam,
            name: "Steam In-Game Overlay".into(),
            hotkey: "Shift+Tab".into(),
            description: "Built-in FPS counter, CPU/GPU monitor, and chat inside Steam games.".into(),
            detected: has_steam,
            running: is_running(&["steam"]),
            process_names: vec!["steamwebhelper".into()],
            download_url: "https://store.steampowered.com/about/".into(),
            launch_target: "steam://open/settings/ingame".into(),
        },
        GpuOverlayCompanion {
            kind: OverlayProviderKind::Nvidia,
            name: "NVIDIA App / GeForce Overlay".into(),
            hotkey: "Alt+R (stats) / Alt+Z".into(),
            description: "Native NVIDIA GPU metrics, FPS, 1% low, and latency stats with zero extra drivers.".into(),
            detected: has_nvidia_hw,
            running: is_running(&["nvidia overlay", "nvidia share", "nvcontainer"]),
            process_names: vec!["NVIDIA Overlay.exe".into(), "NVIDIA Share.exe".into()],
            download_url: "https://www.nvidia.com/en-us/software/nvidia-app/".into(),
            launch_target: "nvidia-app://".into(),
        },
        GpuOverlayCompanion {
            kind: OverlayProviderKind::AmdRadeon,
            name: "AMD Software: Adrenalin Overlay".into(),
            hotkey: "Ctrl+Shift+O / Alt+R".into(),
            description: "Native AMD Radeon metrics overlay for FPS, GPU/CPU temps, VRAM, and frametimes.".into(),
            detected: has_amd_hw,
            running: is_running(&["radeonsoftware", "amdrsserv", "amdow"]),
            process_names: vec!["AMDRSServ.exe".into(), "amdow.exe".into()],
            download_url: "https://www.amd.com/en/products/software/adrenalin.html".into(),
            launch_target: String::new(),
        },
        GpuOverlayCompanion {
            kind: OverlayProviderKind::IntelGraphics,
            name: "Intel Graphics Software / Arc Control".into(),
            hotkey: "Alt+O / Alt+I".into(),
            description: "Native Intel Arc & Iris Xe telemetry overlay and driver control panel.".into(),
            detected: has_intel_hw,
            running: is_running(&["arccontrol", "intelgraphicssoftware", "igcctray"]),
            process_names: vec!["ArcControl.exe".into(), "IntelGraphicsSoftware.exe".into()],
            download_url: "https://www.intel.com/content/www/us/en/download/785597/intel-arc-iris-xe-graphics-windows.html".into(),
            launch_target: String::new(),
        },
    ]
}

pub fn open_companion_settings(c: &GpuOverlayCompanion) -> Result<String, String> {
    if !c.launch_target.is_empty() && c.launch_target.starts_with("steam://") {
        open_url_safe(&c.launch_target)?;
        return Ok(format!("Opened {} settings.", c.name));
    }
    #[cfg(windows)]
    {
        match c.kind {
            OverlayProviderKind::Nvidia => {
                let res = run_program(
                    "powershell",
                    &["-NoProfile", "-Command", "Start-Process 'C:\\Program Files\\NVIDIA Corporation\\NVIDIA App\\CEF\\NVIDIA App.exe' -ErrorAction SilentlyContinue"],
                );
                if res.succeeded {
                    return Ok("Launched NVIDIA App.".into());
                }
            }
            OverlayProviderKind::AmdRadeon => {
                let res = run_program(
                    "powershell",
                    &["-NoProfile", "-Command", "Start-Process 'C:\\Program Files\\AMD\\CNext\\CNext\\RadeonSoftware.exe' -ErrorAction SilentlyContinue"],
                );
                if res.succeeded {
                    return Ok("Launched AMD Software: Adrenalin.".into());
                }
            }
            OverlayProviderKind::IntelGraphics => {
                let res = run_program(
                    "powershell",
                    &["-NoProfile", "-Command", "Start-Process 'C:\\Program Files\\Intel\\Intel Arc Control\\ArcControl.exe' -ErrorAction SilentlyContinue"],
                );
                if res.succeeded {
                    return Ok("Launched Intel Arc Control.".into());
                }
            }
            _ => {}
        }
    }
    let _ = run_program("xdg-open", &[&c.download_url]);
    if cfg!(windows) {
        let _ = open_url_safe(&c.download_url);
    }
    Ok(format!("Opened {} page (hotkey: {}).", c.name, c.hotkey))
}

pub fn stop_companion_overlay(c: &GpuOverlayCompanion) -> (usize, String) {
    if c.process_names.is_empty() {
        return (0, "Built-in HUD can be toggled directly above.".into());
    }
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut stopped = 0usize;
    for proc_ in sys.processes().values() {
        let name = proc_.name().to_string_lossy().to_ascii_lowercase();
        if c.process_names
            .iter()
            .any(|p| name == p.to_ascii_lowercase() || name.contains(&p.to_ascii_lowercase().replace(".exe", "")))
        {
            if proc_.kill() {
                stopped += 1;
            }
        }
    }
    (
        stopped,
        if stopped > 0 {
            format!("Stopped {stopped} background {} process(es).", c.name)
        } else {
            format!("No background {} overlay processes were running.", c.name)
        },
    )
}

/// Returns true when a fullscreen window is currently focused (Windows foreground rect
/// vs monitor bounds, or Linux X11 `_NET_WM_STATE_FULLSCREEN`).
pub fn is_fullscreen_app_active() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_null() {
                return false;
            }
            let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetWindowRect(hwnd, &mut wr) == 0 {
                return false;
            }
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if hmon.is_null() {
                return false;
            }
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut mi) == 0 {
                return false;
            }
            wr.left <= mi.rcMonitor.left
                && wr.top <= mi.rcMonitor.top
                && wr.right >= mi.rcMonitor.right
                && wr.bottom >= mi.rcMonitor.bottom
        }
    }
    #[cfg(target_os = "linux")]
    {
        if executable_exists("xprop") {
            let active = run_program("xprop", &["-root", "_NET_ACTIVE_WINDOW"]);
            if active.succeeded {
                if let Some(win_id) = active.stdout.split_whitespace().last() {
                    if win_id.starts_with("0x") && win_id != "0x0" {
                        let st = run_program("xprop", &["-id", win_id, "_NET_WM_STATE"]);
                        return st.succeeded && st.stdout.contains("_NET_WM_STATE_FULLSCREEN");
                    }
                }
            }
        }
        false
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}
