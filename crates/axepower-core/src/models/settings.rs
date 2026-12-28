use crate::models::{
    AppRule, AppTheme, CloseBehaviour, MusicSettings, PowerMode, Routine, TemperatureUnit,
    UninstallerSettings,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub fn default_hidden_tray_menu_items() -> Vec<String> {
    vec![
        "PhoneControl",
        "SecondMonitor",
        "LanDrop",
        "PhoneLink",
        "SystemCare",
        "Debloat",
        "Terminal",
        "Trust",
        "Profile",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn default_true() -> bool {
    true
}
fn default_schema_version() -> u32 {
    2
}
fn default_plugged_in() -> PowerMode {
    PowerMode::Smart
}
fn default_unplugged() -> PowerMode {
    PowerMode::Eco
}
fn default_low_battery_threshold() -> i32 {
    30
}
fn default_switch_delay() -> u32 {
    5
}
fn default_skin_id() -> String {
    "dark".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemoteAccessSettings {
    pub enabled: bool,
    pub allow_telemetry: bool,
    pub allow_battery_sync: bool,
    pub allow_power_mode_control: bool,
    pub allow_battery_tuning: bool,
    pub allow_system_power: bool,
}

impl Default for RemoteAccessSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_telemetry: true,
            allow_battery_sync: true,
            allow_power_mode_control: true,
            allow_battery_tuning: true,
            allow_system_power: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlayPosition {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl OverlayPosition {
    pub const ALL: [Self; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];
    pub fn display_name(self) -> &'static str {
        match self {
            Self::TopLeft => "Top Left",
            Self::TopRight => "Top Right",
            Self::BottomLeft => "Bottom Left",
            Self::BottomRight => "Bottom Right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlayLayout {
    #[default]
    DetailedCard,
    CompactBar,
    Minimal,
}

impl OverlayLayout {
    pub const ALL: [Self; 3] = [Self::DetailedCard, Self::CompactBar, Self::Minimal];
    pub fn display_name(self) -> &'static str {
        match self {
            Self::DetailedCard => "Detailed HUD (RTSS-style)",
            Self::CompactBar => "Compact Top Bar",
            Self::Minimal => "Minimal Corner",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OverlayProviderChoice {
    #[default]
    Off,
    AxePowerBuiltIn,
    Steam,
    Nvidia,
    AmdRadeon,
    IntelGraphics,
}

impl OverlayProviderChoice {
    pub const ALL: [Self; 6] = [
        Self::Off,
        Self::AxePowerBuiltIn,
        Self::Steam,
        Self::Nvidia,
        Self::AmdRadeon,
        Self::IntelGraphics,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Off => "Off (None)",
            Self::AxePowerBuiltIn => "AxePower Built-in HUD",
            Self::Steam => "Steam In-Game Overlay",
            Self::Nvidia => "NVIDIA App Overlay",
            Self::AmdRadeon => "AMD Radeon Overlay",
            Self::IntelGraphics => "Intel Graphics Overlay",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlaySettings {
    pub enabled: bool,
    pub active_provider: OverlayProviderChoice,
    pub fullscreen_only: bool,
    pub position: OverlayPosition,
    pub layout: OverlayLayout,
    pub opacity: f32,
    pub scale: f32,
    pub always_on_top: bool,
    pub show_cpu: bool,
    pub show_gpu: bool,
    pub show_ram: bool,
    pub show_net: bool,
    pub show_battery: bool,
    pub show_temps: bool,
    pub show_sparkline: bool,
    pub show_power_mode: bool,
    pub show_frametime: bool,
    pub show_clock: bool,
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            active_provider: OverlayProviderChoice::Off,
            fullscreen_only: true,
            position: OverlayPosition::TopLeft,
            layout: OverlayLayout::DetailedCard,
            opacity: 0.88,
            scale: 1.0,
            always_on_top: true,
            show_cpu: true,
            show_gpu: true,
            show_ram: true,
            show_net: true,
            show_battery: true,
            show_temps: true,
            show_sparkline: true,
            show_power_mode: true,
            show_frametime: true,
            show_clock: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub first_run_completed: Option<bool>,
    #[serde(default = "default_true")]
    pub auto_switch_enabled: bool,
    #[serde(default = "default_true")]
    pub apply_expected_mode_on_startup: bool,
    #[serde(default = "default_plugged_in")]
    pub plugged_in_mode: PowerMode,
    #[serde(default = "default_unplugged")]
    pub unplugged_mode: PowerMode,
    pub start_with_last_selected_mode: bool,
    pub last_selected_power_mode: PowerMode,
    pub power_plans_initialized: bool,
    pub game_mode_use_dedicated_gpu: bool,
    pub gpu_preference_backups: HashMap<String, Option<String>>,
    #[serde(default = "default_true")]
    pub low_battery_rule_enabled: bool,
    #[serde(default = "default_low_battery_threshold")]
    pub low_battery_threshold_percent: i32,
    pub low_battery_mode: PowerMode,
    #[serde(default = "default_switch_delay")]
    pub switch_delay_seconds: u32,
    #[serde(default = "default_true")]
    pub show_notifications: bool,
    #[serde(default = "default_true")]
    pub notify_on_mode_switch: bool,
    #[serde(default = "default_true")]
    pub low_battery_alert_sound: bool,
    pub start_with_windows: bool,
    pub start_minimised: bool,
    pub run_as_administrator: bool,
    pub close_behaviour: CloseBehaviour,
    pub theme: AppTheme,
    #[serde(default = "default_skin_id")]
    pub skin_id: String,
    pub reduce_motion: bool,
    pub suspend_background_apps_on_battery: bool,
    pub app_rules_enabled: bool,
    pub app_rules: Vec<AppRule>,
    pub game_booster_enabled: bool,
    pub auto_pause_heavy_services: bool,
    pub auto_flush_ram_cache: bool,
    pub auto_restore_on_exit: bool,
    pub gamepad_navigation_enabled: bool,
    pub display_refresh_rate: Option<u32>,
    pub ac_refresh_rate: Option<u32>,
    pub dc_refresh_rate: Option<u32>,
    pub temperature_unit: TemperatureUnit,
    pub apps_to_close: Vec<String>,
    pub services_to_optimize: Vec<String>,
    pub conservation_mode_enabled: bool,
    pub rapid_charge_enabled: bool,
    pub overnight_battery_charging_enabled: bool,
    pub fn_lock_enabled: bool,
    pub touchpad_enabled: bool,
    pub settings_categories_collapsed: bool,
    pub hidden_tray_menu_items: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub auto_download_updates: bool,
    #[serde(default = "default_true")]
    pub auto_install_updates: bool,
    #[serde(default = "default_true")]
    pub notify_on_new_release: bool,
    #[serde(default = "default_true")]
    pub sidebar_connection_expanded: bool,
    #[serde(default = "default_true")]
    pub sidebar_maintenance_expanded: bool,
    #[serde(default = "default_true")]
    pub sidebar_utilities_expanded: bool,
    pub sidebar_collapsed: bool,
    pub music: MusicSettings,
    pub uninstaller: UninstallerSettings,
    pub routines: Vec<Routine>,
    pub remote_access: RemoteAccessSettings,
    pub lan_drop_port: u16,
    pub steam_grid_db_api_key: String,
    pub custom_games: Vec<crate::models::InstalledGameInfo>,
    pub overlay: OverlaySettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: 2,
            first_run_completed: None,
            auto_switch_enabled: true,
            apply_expected_mode_on_startup: true,
            plugged_in_mode: PowerMode::Smart,
            unplugged_mode: PowerMode::Eco,
            start_with_last_selected_mode: false,
            last_selected_power_mode: PowerMode::Smart,
            power_plans_initialized: false,
            game_mode_use_dedicated_gpu: true,
            gpu_preference_backups: HashMap::new(),
            low_battery_rule_enabled: true,
            low_battery_threshold_percent: 30,
            low_battery_mode: PowerMode::Eco,
            switch_delay_seconds: 5,
            show_notifications: true,
            notify_on_mode_switch: true,
            low_battery_alert_sound: true,
            start_with_windows: false,
            start_minimised: false,
            run_as_administrator: false,
            close_behaviour: CloseBehaviour::MinimizeToTray,
            theme: AppTheme::Dark,
            skin_id: "dark".to_string(),
            reduce_motion: false,
            suspend_background_apps_on_battery: false,
            app_rules_enabled: true,
            app_rules: Vec::new(),
            game_booster_enabled: false,
            auto_pause_heavy_services: true,
            auto_flush_ram_cache: true,
            auto_restore_on_exit: true,
            gamepad_navigation_enabled: false,
            display_refresh_rate: None,
            ac_refresh_rate: None,
            dc_refresh_rate: None,
            temperature_unit: TemperatureUnit::Celsius,
            apps_to_close: vec![
                "spotify".to_string(),
                "discord".to_string(),
                "onedrive".to_string(),
                "steamwebhelper".to_string(),
            ],
            services_to_optimize: vec![
                "SysMain".to_string(),
                "WSearch".to_string(),
                "Spooler".to_string(),
            ],
            conservation_mode_enabled: false,
            rapid_charge_enabled: false,
            overnight_battery_charging_enabled: false,
            fn_lock_enabled: false,
            touchpad_enabled: true,
            settings_categories_collapsed: false,
            hidden_tray_menu_items: default_hidden_tray_menu_items(),
            auto_check_updates: true,
            auto_download_updates: true,
            auto_install_updates: true,
            notify_on_new_release: true,
            sidebar_connection_expanded: true,
            sidebar_maintenance_expanded: true,
            sidebar_utilities_expanded: true,
            sidebar_collapsed: false,
            music: MusicSettings::default(),
            uninstaller: UninstallerSettings::default(),
            routines: Vec::new(),
            remote_access: RemoteAccessSettings::default(),
            lan_drop_port: 8765,
            steam_grid_db_api_key: String::new(),
            custom_games: Vec::new(),
            overlay: OverlaySettings::default(),
        }
    }
}

impl AppSettings {
    /// Fresh-install settings: nothing auto-starts, nothing elevates, nothing switches power,
    /// and nothing checks online until the user chooses on the Welcome screen.
    pub fn create_for_new_install() -> Self {
        Self {
            first_run_completed: Some(false),
            start_with_windows: false,
            run_as_administrator: false,
            auto_switch_enabled: false,
            apply_expected_mode_on_startup: false,
            auto_check_updates: true,
            auto_download_updates: true,
            auto_install_updates: true,
            ..Self::default()
        }
    }

    pub fn repair_invariants(&mut self) {
        self.low_battery_threshold_percent = self.low_battery_threshold_percent.clamp(5, 80);
        self.switch_delay_seconds = self.switch_delay_seconds.clamp(0, 120);
        if self.skin_id.trim().is_empty() {
            self.skin_id = "dark".to_string();
        }
        if self.lan_drop_port > 0 && self.lan_drop_port < 1024 {
            self.lan_drop_port = 8765;
        }
    }
}
