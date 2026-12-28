pub mod music;
pub mod routines;
pub mod settings;
pub mod skins;
pub mod uninstaller;

pub use music::*;
pub use routines::*;
pub use settings::*;
pub use skins::*;
pub use uninstaller::*;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The four power modes matching AxePower.Core.Models.PowerMode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PowerMode {
    Eco,
    #[default]
    Smart,
    Beast,
    GameMode,
}

impl PowerMode {
    pub const ALL: [PowerMode; 4] = [
        PowerMode::Eco,
        PowerMode::Smart,
        PowerMode::Beast,
        PowerMode::GameMode,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            PowerMode::Eco => "Eco",
            PowerMode::Smart => "Smart",
            PowerMode::Beast => "Beast",
            PowerMode::GameMode => "Game Mode",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            PowerMode::Eco => "Maximum efficiency for everyday tasks.",
            PowerMode::Smart => "Intelligent balance for any situation.",
            PowerMode::Beast => "Maximum performance for demanding workloads.",
            PowerMode::GameMode => "Maximum performance while a game is running.",
        }
    }

    pub fn parse_loose(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "eco" | "saver" | "batterysaver" | "battery_saver" => Some(PowerMode::Eco),
            "smart" | "balanced" => Some(PowerMode::Smart),
            "beast" | "ultimate" | "ultimateperformance" | "highperformance" => {
                Some(PowerMode::Beast)
            }
            "gamemode" | "game_mode" | "game mode" | "game" => Some(PowerMode::GameMode),
            _ => None,
        }
    }
}

impl fmt::Display for PowerMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TemperatureUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

impl TemperatureUnit {
    pub fn format_c(self, temp_c: f64) -> String {
        match self {
            TemperatureUnit::Celsius => format!("{temp_c:.0}°C"),
            TemperatureUnit::Fahrenheit => format!("{:.0}°F", temp_c * 9.0 / 5.0 + 32.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloseBehaviour {
    #[default]
    MinimizeToTray,
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    System,
    #[default]
    Dark,
    Light,
    Glass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRule {
    pub executable_name: String,
    #[serde(default = "default_rule_mode")]
    pub target_mode: PowerMode,
}

fn default_rule_mode() -> PowerMode {
    PowerMode::Beast
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerStatusInfo {
    pub is_plugged_in: bool,
    pub battery_percentage: i32,
    pub has_battery: bool,
    pub is_charging: bool,
    pub health_status: String,
    pub health_percentage: String,
    pub cycle_count: String,
    pub chemistry: String,
    pub temperature_c: Option<f64>,
    pub current_power_usage: String,
    pub power_watts: f64,
    pub design_capacity: String,
    pub design_capacity_mwh: Option<u64>,
    pub full_charge_capacity: String,
    pub full_charge_capacity_mwh: Option<u64>,
    pub voltage: String,
    pub manufacturer: String,
    pub serial_number: String,
    pub manufacture_date: String,
    pub estimated_time_remaining: String,
}

impl Default for PowerStatusInfo {
    fn default() -> Self {
        Self {
            is_plugged_in: true,
            battery_percentage: 100,
            has_battery: false,
            is_charging: false,
            health_status: "AC Only".to_string(),
            health_percentage: "N/A".to_string(),
            cycle_count: "Not reported".to_string(),
            chemistry: "Not reported".to_string(),
            temperature_c: None,
            current_power_usage: "0.0 W".to_string(),
            power_watts: 0.0,
            design_capacity: "Not reported".to_string(),
            design_capacity_mwh: None,
            full_charge_capacity: "Not reported".to_string(),
            full_charge_capacity_mwh: None,
            voltage: "Not reported".to_string(),
            manufacturer: "Not reported".to_string(),
            serial_number: "Not reported".to_string(),
            manufacture_date: "Not reported".to_string(),
            estimated_time_remaining: "Plugged in".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryHistoryPoint {
    pub timestamp: DateTime<Utc>,
    pub percentage: i32,
    pub is_plugged_in: bool,
    pub is_charging: bool,
    pub power_watts: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryCapacitySample {
    pub timestamp: DateTime<Utc>,
    pub design_mwh: u64,
    pub full_charge_mwh: u64,
    pub cycle_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledGameInfo {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub install_path: String,
    pub executable_path: String,
    pub executable_name: String,
    pub preferred_mode: PowerMode,
    pub prefer_dedicated_gpu: bool,
    pub poster_path: Option<String>,
    pub launch_uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub command: String,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub succeeded: bool,
    pub duration_ms: u64,
}

impl CommandResult {
    pub fn ok(command: impl Into<String>, stdout: impl Into<String>, duration_ms: u64) -> Self {
        Self {
            command: command.into(),
            exit_code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
            succeeded: true,
            duration_ms,
        }
    }

    pub fn err(
        command: impl Into<String>,
        exit_code: i32,
        stderr: impl Into<String>,
        duration_ms: u64,
    ) -> Self {
        Self {
            command: command.into(),
            exit_code,
            stdout: String::new(),
            stderr: stderr.into(),
            succeeded: false,
            duration_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Debug => f.write_str("DEBUG"),
            LogLevel::Info => f.write_str("INFO"),
            LogLevel::Warning => f.write_str("WARN"),
            LogLevel::Error => f.write_str("ERROR"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTweakItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub risk_level: String,
    pub enabled: bool,
    pub recommended: bool,
    pub requires_admin: bool,
    pub reversible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareInfo {
    pub bios_vendor: String,
    pub bios_version: String,
    pub release_date: String,
    pub system_model: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwarePackageItem {
    pub id: String,
    pub winget_id: String,
    pub linux_pkg: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub web_url: String,
    pub custom_web_url: String,
    pub local_installer_path: String,
    pub launch_protocol_or_exe: String,
    pub is_installed: bool,
    pub installed_version: Option<String>,
    pub available_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageDiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub timestamp: DateTime<Utc>,
    pub cpu_name: String,
    pub cpu_usage_percent: f32,
    pub cpu_freq_ghz: f32,
    pub cpu_cores: usize,
    pub cpu_temp_c: Option<f32>,
    pub gpu_name: String,
    pub gpu_usage_percent: f32,
    pub gpu_freq_ghz: f32,
    pub gpu_temp_c: Option<f32>,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub ram_usage_percent: f32,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub net_rx_bps: u64,
    pub net_tx_bps: u64,
    pub net_latency_ms: Option<f32>,
    pub uptime_seconds: u64,
    pub process_count: usize,
    pub disks: Vec<StorageDiskInfo>,
    pub display_resolution: String,
    pub display_refresh_hz: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PowerTimerAction {
    #[default]
    Sleep,
    Shutdown,
    Restart,
    Hibernate,
    Lock,
}

impl PowerTimerAction {
    pub const ALL: [PowerTimerAction; 5] = [
        PowerTimerAction::Sleep,
        PowerTimerAction::Shutdown,
        PowerTimerAction::Restart,
        PowerTimerAction::Hibernate,
        PowerTimerAction::Lock,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            PowerTimerAction::Sleep => "Sleep",
            PowerTimerAction::Shutdown => "Shut down",
            PowerTimerAction::Restart => "Restart",
            PowerTimerAction::Hibernate => "Hibernate",
            PowerTimerAction::Lock => "Lock",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundAppInfo {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
    pub cpu_percent: f32,
    pub selected: bool,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemServiceInfo {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub status: String,
    pub selected: bool,
}
