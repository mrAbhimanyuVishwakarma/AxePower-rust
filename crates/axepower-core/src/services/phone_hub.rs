use crate::services::processes::{executable_exists, open_url_safe, run_program};
use qrcode::{Color, QrCode};
use std::process::Command;

pub const SPACEDISK_DOWNLOAD_URL: &str = "https://www.spacedesk.net/download/";
pub const SPACEDISK_ANDROID_URL: &str =
    "https://play.google.com/store/apps/details?id=ph.spacedesk.beta";
pub const SPACEDISK_IOS_URL: &str =
    "https://apps.apple.com/app/spacedesk-multi-monitor-app/id1069217220";
pub const PHONE_LINK_ANDROID_URL: &str =
    "https://play.google.com/store/apps/details?id=com.microsoft.appmanager";
pub const PHONE_LINK_IOS_URL: &str =
    "https://apps.apple.com/app/link-to-windows/id6443686328";

#[derive(Debug, Clone)]
pub struct ScrcpyOptions {
    pub max_size: u32,
    pub max_fps: u32,
    pub bit_rate_mbps: u32,
    pub stay_awake: bool,
    pub turn_screen_off: bool,
    pub always_on_top: bool,
    pub audio_enabled: bool,
}

impl Default for ScrcpyOptions {
    fn default() -> Self {
        Self {
            max_size: 1280,
            max_fps: 60,
            bit_rate_mbps: 8,
            stay_awake: true,
            turn_screen_off: false,
            always_on_top: false,
            audio_enabled: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhoneHubStatus {
    pub adb_installed: bool,
    pub scrcpy_installed: bool,
    pub connected_devices: Vec<String>,
    pub spacedesk_supported: bool,
    pub phone_link_supported: bool,
}

pub struct PhoneHubService;

impl PhoneHubService {
    pub fn probe() -> PhoneHubStatus {
        let adb_installed = executable_exists("adb");
        let scrcpy_installed = executable_exists("scrcpy");
        let connected_devices = if adb_installed {
            Self::list_adb_devices()
        } else {
            Vec::new()
        };
        PhoneHubStatus {
            adb_installed,
            scrcpy_installed,
            connected_devices,
            spacedesk_supported: cfg!(windows),
            phone_link_supported: cfg!(windows),
        }
    }

    pub fn list_adb_devices() -> Vec<String> {
        let res = run_program("adb", &["devices"]);
        if !res.succeeded {
            return Vec::new();
        }
        res.stdout
            .lines()
            .skip(1)
            .filter_map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 && parts[1] == "device" {
                    Some(parts[0].to_string())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn launch_scrcpy(opts: &ScrcpyOptions) -> Result<String, String> {
        if !executable_exists("scrcpy") {
            return Err("scrcpy is not installed or not in PATH.".to_string());
        }
        let mut cmd = Command::new("scrcpy");
        cmd.arg(format!("--max-size={}", opts.max_size));
        cmd.arg(format!("--max-fps={}", opts.max_fps));
        cmd.arg(format!("--video-bit-rate={}M", opts.bit_rate_mbps));
        if opts.stay_awake {
            cmd.arg("--stay-awake");
        }
        if opts.turn_screen_off {
            cmd.arg("--turn-screen-off");
        }
        if opts.always_on_top {
            cmd.arg("--always-on-top");
        }
        if !opts.audio_enabled {
            cmd.arg("--no-audio");
        }
        cmd.spawn().map_err(|e| format!("Failed to start scrcpy: {e}"))?;
        Ok(format!(
            "Launched scrcpy ({}p @ {}fps, {} Mbps)",
            opts.max_size, opts.max_fps, opts.bit_rate_mbps
        ))
    }

    pub fn sideload_apk(apk_path: &str) -> Result<String, String> {
        if !executable_exists("adb") {
            return Err("adb is not installed or not in PATH.".to_string());
        }
        if !std::path::Path::new(apk_path).is_file() {
            return Err(format!("APK file not found: {apk_path}"));
        }
        let res = run_program("adb", &["install", "-r", apk_path]);
        if res.succeeded {
            Ok(format!("Installed APK: {apk_path}"))
        } else {
            Err(format!("adb install failed: {}", res.stderr.trim()))
        }
    }

    pub fn launch_phone_link() -> Result<(), String> {
        open_url_safe("ms-phone:")
    }

    /// Generates a boolean matrix (rows x cols, true = dark module) for rendering QR codes directly in egui.
    pub fn qr_matrix(payload: &str) -> Option<(usize, Vec<bool>)> {
        let code = QrCode::new(payload.as_bytes()).ok()?;
        let width = code.width();
        let data = code
            .to_colors()
            .into_iter()
            .map(|c| c == Color::Dark)
            .collect();
        Some((width, data))
    }
}
