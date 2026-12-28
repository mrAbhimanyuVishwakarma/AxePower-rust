use crate::services::{
    battery::BatteryService,
    display::DisplayService,
    game_mode::GameScannerService,
    music::library::{LibraryDatabase, LIBRARY_SCHEMA_VERSION},
    phone_hub::PhoneHubService,
    power_plan::PowerPlanService,
    settings_service::SettingsService,
    skins::SkinCatalog,
    software_hub::SoftwareCatalog,
    telemetry::HardwareMonitorService,
    trust::BuildInfo,
    uninstaller::ApplicationDiscoveryService,
    LogService,
};
use crate::AppPaths;

/// Runs the read-only AxePower diagnostic self-test (matching `AxePower.exe --self-test`).
/// Never writes settings, logs, or creates the music database.
pub fn run_self_test() -> Vec<String> {
    let mut lines = Vec::new();
    let info = BuildInfo::current();
    let paths = AppPaths::default_paths();
    let log = LogService::in_memory();

    lines.push(format!(
        "AxePower Self-Test v{} ({} / {}) — {}",
        info.version, info.platform, info.arch, info.engine
    ));

    let settings = SettingsService::read_only(&paths.data_dir, log.clone()).get();
    lines.push(format!(
        "Settings: {} (skin='{}', autoSwitch={}, pluggedIn={}, onBattery={})",
        if paths.settings_file.exists() {
            "loaded"
        } else {
            "defaults (no file yet)"
        },
        settings.skin_id,
        settings.auto_switch_enabled,
        settings.plugged_in_mode.display_name(),
        settings.unplugged_mode.display_name()
    ));

    let skins = SkinCatalog::load(&SkinCatalog::default_dirs());
    lines.push(format!("Skins: {} loaded (active='{}')", skins.all().len(), settings.skin_id));

    let power = PowerPlanService::new(log.clone());
    lines.push(format!(
        "Power plans: active={} — backend: {}",
        power.current_mode().display_name(),
        power.backend_summary()
    ));

    let bat = BatteryService::read_os_status();
    lines.push(format!(
        "Battery: hasBattery={}, pluggedIn={}, percent={}%, health={}",
        bat.has_battery, bat.is_plugged_in, bat.battery_percentage, bat.health_percentage
    ));

    let (res, hz) = DisplayService::current_display_info();
    lines.push(format!("Display: {res} @ {hz}Hz"));

    let mon = HardwareMonitorService::new();
    let snap = mon.sample();
    lines.push(format!(
        "Telemetry: CPU='{}' ({} cores, {:.1}%), RAM={:.1}%, GPU='{}'",
        snap.cpu_name, snap.cpu_cores, snap.cpu_usage_percent, snap.ram_usage_percent, snap.gpu_name
    ));

    let games = GameScannerService::scan_all(&settings.custom_games);
    lines.push(format!("Game scanner: {} games detected", games.len()));

    let phone = PhoneHubService::probe();
    lines.push(format!(
        "Phone Hub: adb={}, scrcpy={}, devices={}, spacedesk={}, phoneLink={}",
        phone.adb_installed,
        phone.scrcpy_installed,
        phone.connected_devices.len(),
        phone.spacedesk_supported,
        phone.phone_link_supported
    ));

    let catalog = SoftwareCatalog::create_default(Some(&log));
    lines.push(format!(
        "Software Hub: {} valid packages ({} rejected)",
        catalog.items().len(),
        catalog.rejected().len()
    ));

    let apps_count = ApplicationDiscoveryService::discover_installed().len();
    lines.push(format!("Uninstaller: {apps_count} installed applications visible"));

    let db = LibraryDatabase::new(paths.music_db_file.clone());
    lines.push(format!(
        "Music library: schema v{LIBRARY_SCHEMA_VERSION}, {} at {}",
        if db.exists() { "present" } else { "not created yet" },
        db.file_path().display()
    ));

    lines.push("Self-test completed (read-only; zero user files modified).".to_string());
    lines
}
