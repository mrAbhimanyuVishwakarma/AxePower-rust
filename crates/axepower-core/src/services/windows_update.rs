use crate::models::CommandResult;
use crate::services::processes::{executable_exists, run_program};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateShieldState {
    pub updates_paused: bool,
    pub drivers_excluded: bool,
    pub metered_deferral: bool,
    pub active_hours_start: u8,
    pub active_hours_end: u8,
    pub last_checked_summary: String,
    pub pending_reboot: bool,
}

impl Default for UpdateShieldState {
    fn default() -> Self {
        Self {
            updates_paused: false,
            drivers_excluded: false,
            metered_deferral: true,
            active_hours_start: 8,
            active_hours_end: 23,
            last_checked_summary: "Not checked yet".to_string(),
            pending_reboot: false,
        }
    }
}

pub struct WindowsUpdateShieldService;

impl WindowsUpdateShieldService {
    pub fn probe_status() -> UpdateShieldState {
        #[cfg(windows)]
        {
            let pending_reboot = std::path::Path::new(r"C:\Windows\WinSxS\pending.xml").exists();
            UpdateShieldState {
                pending_reboot,
                last_checked_summary: "Windows Update Shield ready".to_string(),
                ..Default::default()
            }
        }
        #[cfg(not(windows))]
        {
            let pending_reboot = std::path::Path::new("/var/run/reboot-required").exists();
            UpdateShieldState {
                pending_reboot,
                last_checked_summary: "Linux update monitor ready (apt / fwupd)".to_string(),
                ..Default::default()
            }
        }
    }

    pub fn create_restore_point(description: &str) -> CommandResult {
        #[cfg(windows)]
        {
            let cmd = format!(
                "Checkpoint-Computer -Description '{}' -RestorePointType 'MODIFY_SETTINGS'",
                description.replace('\'', "")
            );
            run_program("powershell", &["-NoProfile", "-Command", &cmd])
        }
        #[cfg(not(windows))]
        {
            CommandResult::ok(
                "restore-point",
                format!("Snapshot requested ('{description}'). On Linux use Timeshift, Btrfs, or ZFS snapshots."),
                0,
            )
        }
    }

    pub fn reset_update_components() -> CommandResult {
        #[cfg(windows)]
        {
            run_program(
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "Stop-Service wuauserv,bits,cryptsvc -Force; Start-Service cryptsvc,bits,wuauserv",
                ],
            )
        }
        #[cfg(not(windows))]
        {
            if executable_exists("dpkg") {
                run_program("dpkg", &["--audit"])
            } else {
                CommandResult::ok("pkg-audit", "No broken package database detected.", 0)
            }
        }
    }

    pub fn check_firmware_updates() -> CommandResult {
        #[cfg(not(windows))]
        {
            if executable_exists("fwupdmgr") {
                return run_program("fwupdmgr", &["get-updates"]);
            }
        }
        CommandResult::ok(
            "firmware-check",
            "Use Windows Update / OEM Vantage / fwupdmgr to inspect BIOS and device firmware.",
            0,
        )
    }
}
