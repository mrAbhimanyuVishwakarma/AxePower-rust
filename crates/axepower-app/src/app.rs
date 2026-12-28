use crate::theme::{accent_button, badge_pill, c32, AssetTextures, SkinPalette};
use crate::views;
use axepower_core::models::{
    AppSettings, BackgroundAppInfo, InstalledApplication, InstalledGameInfo, LeftoverItem,
    LyricLine, PlaybackStatus, PowerMode, PowerStatusInfo, PowerTimerAction,
    RoutineConditionKind, SystemTweakItem, TelemetrySnapshot, Track,
};
use axepower_core::services::{
    auto_switch::AutoSwitchService,
    battery::BatteryService,
    display::DisplayService,
    game_mode::{GameModeService, GameScannerService},
    lan_drop::LanDropService,
    music::{library::LibraryDatabase, MusicPlayerService},
    operations::{ActionConfirmation, OperationJournal},
    phone_hub::{PhoneHubService, PhoneHubStatus, ScrcpyOptions},
    power_plan::PowerPlanService,
    power_timer::PowerTimerService,
    processes::open_url_safe,
    routines::{RoutineEngine, RoutineEvent, RoutineWorldSnapshot},
    skins::SkinCatalog,
    software_hub::SoftwareCatalog,
    system_care::{default_tweaks, CacheScanBucket},
    telemetry::{HardwareMonitorService, TelemetryHistory},
    terminal::TerminalService,
    uninstaller::{ApplicationDiscoveryService, UninstallHistoryService},
    updater::{
        check_latest_github_release, current_version_string, download_update_with_progress,
        launch_installer_and_restart, UpdateCheckResult, UpdateDownloadState,
    },
    windows_update::{UpdateShieldState, WindowsUpdateShieldService},
    LogService, SettingsService,
};
use axepower_core::{AppPaths, HELP_URL};
use chrono::{Local, Utc};
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui, Vec2};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavPage {
    Dashboard,
    AutoSwitch,
    GameMode,
    Overlay,
    Battery,
    Music,
    PhoneHub,
    Updates,
    SystemCare,
    Uninstaller,
    Debloat,
    Terminal,
    Tools,
    Trust,
    Settings,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneTab {
    PhoneControl,
    SecondMonitor,
    LanDrop,
    PhoneLink,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdatesTab {
    SoftwareHub,
    Upgrades,
    UpdateShield,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CareTab {
    Cleanup,
    Tweaks,
    Dns,
    Doctor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UninstallerTab {
    Apps,
    Leftovers,
    Treemap,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolsTab {
    Utilities,
    Timer,
    Routines,
}

pub struct AxePowerApp {
    pub rt: tokio::runtime::Runtime,
    pub paths: AppPaths,
    pub log: LogService,
    pub settings_service: SettingsService,
    pub settings: AppSettings,
    pub journal: OperationJournal,

    pub skin_catalog: SkinCatalog,
    pub palette: SkinPalette,
    pub textures: AssetTextures,

    pub power_service: PowerPlanService,
    pub battery_service: BatteryService,
    pub monitor_service: HardwareMonitorService,
    pub game_mode_service: GameModeService,
    pub auto_switch: AutoSwitchService,
    pub routine_engine: RoutineEngine,
    pub power_timer: PowerTimerService,
    pub music_service: MusicPlayerService,
    pub music_db: LibraryDatabase,
    pub lan_drop_service: LanDropService,
    pub software_catalog: SoftwareCatalog,
    pub terminal_service: TerminalService,
    pub uninstall_history: UninstallHistoryService,

    pub page: NavPage,
    pub phone_tab: PhoneTab,
    pub updates_tab: UpdatesTab,
    pub care_tab: CareTab,
    pub uninstaller_tab: UninstallerTab,
    pub tools_tab: ToolsTab,

    pub active_mode: PowerMode,
    pub selected_mode: PowerMode,
    pub power_status: PowerStatusInfo,
    pub telemetry: TelemetrySnapshot,
    pub telemetry_history: TelemetryHistory,
    pub last_poll: Instant,
    pub last_frame_at: Instant,
    pub last_frame_ms: f32,
    pub gpu_overlays: Vec<axepower_core::services::gpu_overlay::GpuOverlayCompanion>,

    // View states
    pub new_rule_exe: String,
    pub new_rule_mode: PowerMode,
    pub games: Vec<InstalledGameInfo>,
    pub new_game_name: String,
    pub new_game_path: String,
    pub bg_apps: Vec<BackgroundAppInfo>,

    pub music_tracks: Vec<Track>,
    pub music_folder_input: String,
    pub music_search: String,
    pub music_lyrics: Vec<LyricLine>,
    pub ambient_mode_open: bool,

    pub phone_status: PhoneHubStatus,
    pub scrcpy_opts: ScrcpyOptions,
    pub apk_path_input: String,
    pub lan_note_input: String,

    pub software_search: String,
    pub available_upgrades: Vec<(String, String, String, String)>,
    pub update_shield: UpdateShieldState,

    pub cache_buckets: Vec<CacheScanBucket>,
    pub tweaks: Vec<SystemTweakItem>,
    pub doctor_output: String,

    pub installed_apps: Vec<InstalledApplication>,
    pub uninstaller_search: String,
    pub leftovers: Vec<LeftoverItem>,
    pub leftover_target_name: String,

    pub terminal_input: String,
    pub timer_action: PowerTimerAction,
    pub timer_minutes: u32,
    pub new_routine_name: String,
    pub new_routine_cond: RoutineConditionKind,
    pub new_routine_mode: PowerMode,

    pub profile_username_input: String,
    pub profile_display: String,
    pub profile_initials: String,

    pub pending_confirmation: Option<(ActionConfirmation, String)>,
    pub confirmed_action: Option<String>,
    pub update_check_slot: Arc<Mutex<Option<Result<UpdateCheckResult, String>>>>,
    pub update_download: Arc<Mutex<UpdateDownloadState>>,
    pub update_download_started_for: Option<String>,
    pub update_restart_deadline: Option<Instant>,
    pub update_restart_cancelled: bool,
    pub latest_update: Option<UpdateCheckResult>,
    pub patch_notes_open: bool,
    pub welcome_open: bool,
    pub toast_message: Option<(String, Instant)>,
}

impl AxePowerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("tokio runtime");

        let paths = AppPaths::default_paths();
        let _ = paths.ensure_data_dir();
        let log = LogService::with_directory(paths.diagnostics_dir.clone());
        let settings_service = SettingsService::new(&paths.data_dir, log.clone());
        let settings = settings_service.get();
        let journal = OperationJournal::with_file(paths.operation_journal_file.clone());

        let skin_catalog = SkinCatalog::load(&SkinCatalog::default_dirs());
        let compiled = skin_catalog.find(&settings.skin_id);
        let palette = SkinPalette::from_compiled(&compiled);
        palette.apply_to_egui(&cc.egui_ctx);
        let textures = AssetTextures::new(&cc.egui_ctx);

        let power_service = PowerPlanService::new(log.clone());
        let battery_service = BatteryService::with_history_file(paths.battery_history_file.clone());
        let monitor_service = HardwareMonitorService::new();
        let game_mode_service = GameModeService::new(log.clone());
        let music_service = MusicPlayerService::new(log.clone());
        let music_db = LibraryDatabase::new(paths.music_db_file.clone());
        let lan_drop_service =
            LanDropService::new(paths.lan_drop_dir.clone(), music_service.clone(), log.clone());
        let software_catalog = SoftwareCatalog::create_default(Some(&log));
        let terminal_service = TerminalService::new();
        let uninstall_history = UninstallHistoryService::with_file(paths.uninstall_history_file.clone());

        let active_mode = power_service.current_mode();
        let power_status = battery_service.refresh();
        let telemetry = monitor_service.sample();
        let telemetry_history = monitor_service.history();
        let games = GameScannerService::scan_all(&settings.custom_games);
        let bg_apps = GameModeService::discover_background_apps(&settings.apps_to_close);
        let phone_status = PhoneHubService::probe();
        let update_shield = WindowsUpdateShieldService::probe_status();
        let music_folder_input = settings
            .music
            .library_folders
            .first()
            .cloned()
            .unwrap_or_default();

        let welcome_open = settings.first_run_completed == Some(false);
        let music_tracks = if music_db.exists() {
            music_db
                .open_and_migrate()
                .ok()
                .and_then(|c| LibraryDatabase::list_tracks(&c, "").ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let ver = current_version_string();
        log.info("App", format!("AxePower Rust v{ver} started ({} skins loaded).", skin_catalog.all().len()));

        let update_check_slot = Arc::new(Mutex::new(None));
        if settings.auto_check_updates {
            let slot_init = update_check_slot.clone();
            rt.spawn(async move {
                let res = check_latest_github_release().await;
                if let Ok(mut g) = slot_init.lock() {
                    *g = Some(res);
                }
            });
        }

        Self {
            rt,
            paths,
            log,
            settings_service,
            settings,
            journal,
            skin_catalog,
            palette,
            textures,
            power_service,
            battery_service,
            monitor_service,
            game_mode_service,
            auto_switch: AutoSwitchService::new(),
            routine_engine: RoutineEngine::new(),
            power_timer: PowerTimerService::new(),
            music_service,
            music_db,
            lan_drop_service,
            software_catalog,
            terminal_service,
            uninstall_history,
            page: NavPage::Dashboard,
            phone_tab: PhoneTab::LanDrop,
            updates_tab: UpdatesTab::SoftwareHub,
            care_tab: CareTab::Cleanup,
            uninstaller_tab: UninstallerTab::Apps,
            tools_tab: ToolsTab::Utilities,
            active_mode,
            selected_mode: active_mode,
            power_status,
            telemetry,
            telemetry_history,
            last_poll: Instant::now() - Duration::from_secs(2),
            last_frame_at: Instant::now(),
            last_frame_ms: 16.6,
            gpu_overlays: axepower_core::services::gpu_overlay::detect_overlay_companions(),
            new_rule_exe: String::new(),
            new_rule_mode: PowerMode::Beast,
            games,
            new_game_name: String::new(),
            new_game_path: String::new(),
            bg_apps,
            music_tracks,
            music_folder_input,
            music_search: String::new(),
            music_lyrics: Vec::new(),
            ambient_mode_open: false,
            phone_status,
            scrcpy_opts: ScrcpyOptions::default(),
            apk_path_input: String::new(),
            lan_note_input: String::new(),
            software_search: String::new(),
            available_upgrades: Vec::new(),
            update_shield,
            cache_buckets: Vec::new(),
            tweaks: default_tweaks(),
            doctor_output: String::new(),
            installed_apps: Vec::new(),
            uninstaller_search: String::new(),
            leftovers: Vec::new(),
            leftover_target_name: String::new(),
            terminal_input: String::new(),
            timer_action: PowerTimerAction::Sleep,
            timer_minutes: 30,
            new_routine_name: String::new(),
            new_routine_cond: RoutineConditionKind::OnBattery,
            new_routine_mode: PowerMode::Eco,
            profile_username_input: String::new(),
            profile_display: "Local User".to_string(),
            profile_initials: "AX".to_string(),
            pending_confirmation: None,
            confirmed_action: None,
            update_check_slot,
            update_download: Arc::new(Mutex::new(UpdateDownloadState::default())),
            update_download_started_for: None,
            update_restart_deadline: None,
            update_restart_cancelled: false,
            latest_update: None,
            patch_notes_open: false,
            welcome_open,
            toast_message: None,
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        let s = msg.into();
        self.log.info("UI", &s);
        self.toast_message = Some((s, Instant::now() + Duration::from_secs(5)));
    }

    pub fn save_settings(&mut self) {
        if let Err(e) = self.settings_service.save(self.settings.clone()) {
            self.log.error("Settings", format!("Failed saving settings: {e}"));
        }
    }

    pub fn set_skin(&mut self, id: &str) {
        let compiled = self.skin_catalog.find(id);
        self.settings.skin_id = compiled.id.clone();
        self.palette = SkinPalette::from_compiled(&compiled);
    }

    pub fn apply_power_mode(&mut self, mode: PowerMode, reason: &str) {
        match self.power_service.apply_mode(mode) {
            Ok(msg) => {
                self.active_mode = mode;
                self.selected_mode = mode;
                self.settings.last_selected_power_mode = mode;
                self.save_settings();
                self.journal.record("Power", format!("Apply {}", mode.display_name()), true, format!("{reason}: {msg}"), None);
                self.toast(format!("Switched to {} ({reason})", mode.display_name()));
            }
            Err(e) => {
                self.toast(format!("Power switch error: {e}"));
            }
        }
    }

    pub fn toggle_game_mode(&mut self) {
        if self.game_mode_service.is_active() {
            let prev = self.game_mode_service.previous_mode().unwrap_or(PowerMode::Smart);
            self.game_mode_service.set_active(false, None);
            self.apply_power_mode(prev, "Game Mode Exit");
        } else {
            let prev = self.active_mode;
            self.game_mode_service.set_active(true, Some(prev));
            self.apply_power_mode(PowerMode::GameMode, "Game Mode Master");
        }
    }

    pub fn scan_music_library(&mut self) {
        match self.music_db.scan_folders(&self.settings.music.library_folders) {
            Ok(n) => {
                self.reload_music_tracks();
                self.toast(format!("Indexed {n} audio files into SQLite library."));
            }
            Err(e) => self.toast(format!("Scan failed: {e}")),
        }
    }

    pub fn reload_music_tracks(&mut self) {
        if let Ok(conn) = self.music_db.open_and_migrate() {
            if let Ok(list) = LibraryDatabase::list_tracks(&conn, "") {
                self.music_tracks = list;
            }
        }
    }

    pub fn check_updates_async(&mut self) {
        let slot = self.update_check_slot.clone();
        self.toast("Checking GitHub Releases for updates...");
        self.rt.spawn(async move {
            let res = check_latest_github_release().await;
            if let Ok(mut g) = slot.lock() {
                *g = Some(res);
            }
        });
    }

    pub fn start_update_download(&mut self, info: UpdateCheckResult) {
        if self.update_download_started_for.as_deref() == Some(info.latest_version.as_str()) {
            return;
        }
        self.update_download_started_for = Some(info.latest_version.clone());
        self.update_restart_cancelled = false;
        self.update_restart_deadline = None;
        let updates_dir = self.paths.cache_dir.join("updates");
        let prog = self.update_download.clone();
        let log = self.log.clone();
        self.rt.spawn(async move {
            match download_update_with_progress(&info, updates_dir, prog.clone()).await {
                Ok(path) => {
                    log.info("Updater", format!("Verified update installer ready: {}", path.display()));
                }
                Err(e) => {
                    log.error("Updater", format!("Update download failed: {e}"));
                    if let Ok(mut g) = prog.lock() {
                        g.active = false;
                        g.error = Some(e);
                    }
                }
            }
        });
    }

    fn background_tick(&mut self, ctx: &egui::Context) {
        // Consume async update check result.
        let update_res = self.update_check_slot.lock().ok().and_then(|mut g| g.take());
        if let Some(res) = update_res {
            match res {
                Ok(info) => {
                    let should_download = info.update_available && self.settings.auto_download_updates;
                    let msg = if info.update_available {
                        format!("Update available: {}", info.latest_version)
                    } else {
                        format!("You're up to date ({}).", info.current_version)
                    };
                    let clone_for_dl = info.clone();
                    self.latest_update = Some(info);
                    self.toast_message = Some((msg, Instant::now() + Duration::from_secs(6)));
                    if should_download {
                        self.start_update_download(clone_for_dl);
                    }
                }
                Err(e) => {
                    self.log.warn("Updater", format!("Update check skipped: {e}"));
                }
            }
        }

        // If a verified update finished downloading and auto-install is on, start a 5s restart countdown.
        let ready_path = self
            .update_download
            .lock()
            .ok()
            .and_then(|g| if !g.active && g.error.is_none() { g.verified_path.clone() } else { None });
        if let Some(path) = ready_path {
            if self.settings.auto_install_updates && !self.update_restart_cancelled {
                match self.update_restart_deadline {
                    None => {
                        self.update_restart_deadline = Some(Instant::now() + Duration::from_secs(5));
                    }
                    Some(deadline) if Instant::now() >= deadline => {
                        self.update_restart_deadline = None;
                        self.update_restart_cancelled = true;
                        match launch_installer_and_restart(&path) {
                            Ok(()) => {
                                self.log.info("Updater", "Installer launched — restarting AxePower.");
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(e) => {
                                self.toast(format!("Auto-install failed: {e}"));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        if let Some((_, expires)) = self.toast_message {
            if Instant::now() >= expires {
                self.toast_message = None;
            }
        }

        if self.last_poll.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.last_poll = Instant::now();

        self.telemetry = self.monitor_service.sample();
        self.telemetry_history = self.monitor_service.history();
        self.power_status = self.battery_service.refresh();

        // Timer tick
        let (_, warn, fire) = self.power_timer.tick();
        if warn {
            self.toast("Power timer: less than 60 seconds remaining!");
        }
        if let Some(action) = fire {
            let _ = PowerTimerService::execute_system_power_action(action);
        }

        // Auto-switch and routines evaluation
        let running: Vec<String> = self
            .monitor_service
            .running_processes()
            .into_iter()
            .map(|(_, n, _, _)| n)
            .collect();

        if let Some(decision) = self.auto_switch.tick(
            &self.settings,
            &self.power_status,
            self.active_mode,
            &running,
            Utc::now(),
        ) {
            if let Some(hz) = decision.target_refresh_hz {
                let _ = DisplayService::set_refresh_rate(hz);
            }
            self.apply_power_mode(decision.target_mode, &decision.reason);
        }

        let world = RoutineWorldSnapshot {
            power: &self.power_status,
            now_time: Local::now().time(),
            running_apps: &running,
            current_mode: self.active_mode,
        };
        let events = self.routine_engine.tick(&self.settings.routines, &world);
        for ev in events {
            match ev {
                RoutineEvent::SetPowerMode { mode, reason, .. } => {
                    self.apply_power_mode(mode, &reason);
                }
                RoutineEvent::RestorePowerMode { mode, .. } => {
                    self.apply_power_mode(mode, "Routine ended — restore");
                }
                RoutineEvent::Notify { title, message, .. } => {
                    self.toast(format!("{title}: {message}"));
                }
                _ => {}
            }
        }
    }

    fn sidebar_item(&mut self, ui: &mut Ui, target: NavPage, icon: &str, label: &str, p: &SkinPalette) {
        let active = self.page == target;
        let fill = if active { p.hover } else { Color32::TRANSPARENT };
        let fg = if active { p.text_primary } else { p.text_secondary };
        let stroke = if active {
            Stroke::new(1.0, p.border)
        } else {
            Stroke::NONE
        };
        let resp = egui::Button::new(
            RichText::new(format!("{icon}  {label}"))
                .size(13.0)
                .color(fg)
                .strong(),
        )
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(ui.available_width(), 28.0))
        .ui_align_left();
        let clicked = ui.add(resp).clicked();
        if clicked {
            if target == NavPage::Uninstaller && self.installed_apps.is_empty() {
                self.installed_apps = ApplicationDiscoveryService::discover_installed();
            }
            if target == NavPage::PhoneHub {
                self.phone_status = PhoneHubService::probe();
            }
            self.page = target;
        }
    }
}

trait AlignLeftBtn {
    fn ui_align_left(self) -> Self;
}

impl AlignLeftBtn for egui::Button<'_> {
    fn ui_align_left(self) -> Self {
        self
    }
}

impl eframe::App for AxePowerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now_frame = Instant::now();
        let dt_ms = now_frame.duration_since(self.last_frame_at).as_secs_f32() * 1000.0;
        self.last_frame_at = now_frame;
        if dt_ms > 0.5 && dt_ms < 500.0 {
            self.last_frame_ms = self.last_frame_ms * 0.85 + dt_ms * 0.15;
        }
        if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::O)) {
            self.settings.overlay.enabled = !self.settings.overlay.enabled;
            self.settings.overlay.active_provider = if self.settings.overlay.enabled {
                axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn
            } else {
                axepower_core::models::OverlayProviderChoice::Off
            };
            self.save_settings();
            self.toast(if self.settings.overlay.enabled {
                "Performance Overlay enabled (Ctrl+Shift+O)."
            } else {
                "Performance Overlay hidden."
            });
        }

        self.background_tick(ctx);
        ctx.request_repaint_after(Duration::from_millis(500));

        let p = self.palette.clone();
        p.apply_to_egui(ctx);

        // Left Sidebar matching AxePower v2.1.6 grouped chrome.
        egui::SidePanel::left("axepower_sidebar")
            .exact_width(214.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.divider))
                    .inner_margin(Margin::symmetric(12, 14)),
            )
            .show(ctx, |ui| {
                // Brand header
                ui.horizontal(|ui| {
                    if let Some(tex) = self.textures.get("logo") {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(30.0)));
                    }
                    ui.label(
                        RichText::new("AxePower")
                            .size(19.0)
                            .strong()
                            .color(p.text_primary),
                    );
                });
                ui.add_space(14.0);

                egui::ScrollArea::vertical()
                    .id_salt("sidebar_scroll")
                    .max_height((ui.available_height() - 105.0).max(200.0))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(RichText::new("CONTROL").size(10.0).strong().color(p.text_muted));
                        self.sidebar_item(ui, NavPage::Dashboard, "▣", "Dashboard", &p);
                        self.sidebar_item(ui, NavPage::AutoSwitch, "↻", "Auto Switch", &p);
                        self.sidebar_item(ui, NavPage::GameMode, "🎮", "Game Mode", &p);
                        self.sidebar_item(ui, NavPage::Overlay, "📊", "Overlay HUD", &p);
                        self.sidebar_item(ui, NavPage::Battery, "🔋", "Battery", &p);
                        self.sidebar_item(ui, NavPage::Music, "🎵", "Music", &p);

                        ui.add_space(10.0);
                        ui.label(RichText::new("CONNECTION").size(10.0).strong().color(p.text_muted));
                        self.sidebar_item(ui, NavPage::PhoneHub, "📱", "Phone Hub", &p);

                        ui.add_space(10.0);
                        ui.label(RichText::new("MAINTENANCE").size(10.0).strong().color(p.text_muted));
                        self.sidebar_item(ui, NavPage::Updates, "🛡", "Updates & Hub", &p);
                        self.sidebar_item(ui, NavPage::SystemCare, "🧰", "System Care", &p);
                        self.sidebar_item(ui, NavPage::Uninstaller, "🗑", "Uninstaller", &p);
                        self.sidebar_item(ui, NavPage::Debloat, "🧹", "Debloat", &p);

                        ui.add_space(10.0);
                        ui.label(RichText::new("UTILITIES").size(10.0).strong().color(p.text_muted));
                        self.sidebar_item(ui, NavPage::Terminal, "❯_", "Terminal", &p);
                        self.sidebar_item(ui, NavPage::Tools, "🛠", "Tools & Timer", &p);
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    self.sidebar_item(
                        ui,
                        NavPage::Profile,
                        "👤",
                        &self.profile_display.clone(),
                        &p,
                    );
                    self.sidebar_item(ui, NavPage::Settings, "⚙", "Settings", &p);
                    self.sidebar_item(ui, NavPage::Trust, "🔒", "Trust & Privacy", &p);
                    ui.separator();
                });
            });

        // Bottom Status Bar (Steam-style footer with auto-switch status, Help, Check for Updates).
        egui::TopBottomPanel::bottom("axepower_footer")
            .exact_height(42.0)
            .frame(
                Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0, p.divider))
                    .inner_margin(Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let dot_col = if self.settings.auto_switch_enabled {
                        p.success
                    } else {
                        p.text_muted
                    };
                    let hz_part = if self.telemetry.display_refresh_hz > 0 {
                        format!(" {} Hz", self.telemetry.display_refresh_hz)
                    } else {
                        String::new()
                    };
                    let status_text = if self.settings.auto_switch_enabled {
                        format!(
                            "Auto switch enabled  •  Active: {}  •  Display: {}{hz_part}",
                            self.active_mode.display_name(),
                            self.telemetry.display_resolution
                        )
                    } else {
                        format!(
                            "Manual mode: {}  •  Display: {}{hz_part}",
                            self.active_mode.display_name(),
                            self.telemetry.display_resolution
                        )
                    };
                    ui.label(RichText::new("●").color(dot_col).size(11.0));
                    ui.label(RichText::new(status_text).size(12.0).color(p.text_secondary));

                    if let Some((ref msg, _)) = self.toast_message {
                        ui.add_space(14.0);
                        badge_pill(ui, msg, p.accent, 34);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("↻ Updates").clicked() {
                            self.check_updates_async();
                        }
                        if ui.button("? Help").clicked() {
                            let _ = open_url_safe(HELP_URL);
                        }
                        if self
                            .latest_update
                            .as_ref()
                            .map(|u| u.update_available)
                            .unwrap_or(false)
                        {
                            if accent_button(ui, &p, "View Release Notes").clicked() {
                                self.patch_notes_open = true;
                            }
                        }
                    });
                });
            });

        // Live Auto-Update Banner (Steam-style cyan/blue banner with progress bar & restart countdown).
        let dl_state = self
            .update_download
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        if dl_state.active || dl_state.verified_path.is_some() || dl_state.error.is_some() {
            egui::TopBottomPanel::bottom("axepower_update_banner")
                .exact_height(44.0)
                .frame(
                    Frame::new()
                        .fill(Color32::from_rgb(18, 45, 72))
                        .stroke(Stroke::new(1.0, p.accent))
                        .inner_margin(Margin::symmetric(16, 6)),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        if let Some(ref err) = dl_state.error {
                            ui.label(RichText::new(format!("⚠ Update error: {err}")).color(p.error).size(12.5));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("Dismiss").clicked() {
                                    if let Ok(mut g) = self.update_download.lock() {
                                        g.error = None;
                                    }
                                }
                            });
                        } else if dl_state.active {
                            ui.label(
                                RichText::new(format!("⬇ {}", dl_state.phase))
                                    .strong()
                                    .color(Color32::WHITE)
                                    .size(12.5),
                            );
                            ui.add(
                                egui::ProgressBar::new(dl_state.percent())
                                    .desired_width(220.0)
                                    .show_percentage(),
                            );
                        } else if let Some(ref path) = dl_state.verified_path {
                            let ver = dl_state.target_version.as_deref().unwrap_or("update");
                            let rem = self
                                .update_restart_deadline
                                .map(|d| d.saturating_duration_since(Instant::now()).as_secs())
                                .unwrap_or(0);
                            let txt = if self.settings.auto_install_updates && !self.update_restart_cancelled {
                                format!("✓ {ver} verified — installing & restarting in {rem}s...")
                            } else {
                                format!("✓ {ver} downloaded & SHA-256 verified.")
                            };
                            ui.label(RichText::new(txt).strong().color(Color32::WHITE).size(12.5));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("Later").clicked() {
                                    self.update_restart_cancelled = true;
                                    self.update_restart_deadline = None;
                                }
                                if accent_button(ui, &p, "Install & Restart Now").clicked() {
                                    if let Ok(()) = launch_installer_and_restart(path) {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                }
                            });
                        }
                    });
                });
        }

        // Top Header Bar (battery pill on Dashboard + compact header music player!).
        egui::TopBottomPanel::top("axepower_header")
            .exact_height(46.0)
            .frame(
                Frame::new()
                    .fill(p.window)
                    .stroke(Stroke::new(1.0, p.divider))
                    .inner_margin(Margin::symmetric(20, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let bat_col = if self.power_status.is_plugged_in {
                        p.success
                    } else if self.power_status.battery_percentage <= 25 {
                        p.error
                    } else {
                        p.accent
                    };
                    let power_lbl = if self.power_status.is_plugged_in {
                        "AC POWER"
                    } else {
                        "ON BATTERY"
                    };
                    badge_pill(
                        ui,
                        &format!("🔋 {}%  |  {}", self.power_status.battery_percentage, power_lbl),
                        bat_col,
                        36,
                    );

                    // Compact header player when not already on Music page.
                    let msnap = self.music_service.snapshot();
                    if self.page != NavPage::Music && msnap.current_track.is_some() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("⏭").clicked() {
                                self.music_service.next();
                            }
                            if ui
                                .button(if msnap.status == PlaybackStatus::Playing { "⏸" } else { "▶" })
                                .clicked()
                            {
                                self.music_service.toggle_play_pause();
                            }
                            if let Some(ref tr) = msnap.current_track {
                                if ui
                                    .button(RichText::new(format!("♫ {}", tr.title)).size(12.0))
                                    .clicked()
                                {
                                    self.page = NavPage::Music;
                                }
                            }
                        });
                    } else {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("v{} • Rust", current_version_string()))
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        });
                    }
                });
            });

        // Main content viewport
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.window).inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("main_view_scroll")
                    .show(ui, |ui| match self.page {
                        NavPage::Dashboard => views::dashboard::render(self, ui, &p),
                        NavPage::AutoSwitch => views::auto_switch::render(self, ui, &p),
                        NavPage::GameMode => views::game_mode::render(self, ui, &p),
                        NavPage::Overlay => views::overlay::render(self, ui, &p),
                        NavPage::Battery => views::battery::render(self, ui, &p),
                        NavPage::Music => views::music::render(self, ui, &p),
                        NavPage::PhoneHub => views::phone_hub::render(self, ui, &p),
                        NavPage::Updates => views::updates::render(self, ui, &p),
                        NavPage::SystemCare => views::system_care::render(self, ui, &p),
                        NavPage::Uninstaller => views::uninstaller::render(self, ui, &p),
                        NavPage::Debloat => views::debloat::render(self, ui, &p),
                        NavPage::Terminal => views::terminal::render(self, ui, &p),
                        NavPage::Tools => views::tools::render(self, ui, &p),
                        NavPage::Trust => views::trust::render(self, ui, &p),
                        NavPage::Settings => views::settings::render(self, ui, &p),
                        NavPage::Profile => views::profile::render(self, ui, &p),
                    });
            });

        // First-run Welcome Modal (privacy-first defaults matching Prompt 31).
        if self.welcome_open {
            egui::Window::new("Welcome to AxePower")
                .collapsible(false)
                .resizable(false)
                .frame(
                    Frame::new()
                        .fill(p.card_elevated)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::same(18)),
                )
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(430.0);
                    ui.label(
                        RichText::new("Pure Rust Power Optimizer & Control Center")
                            .size(16.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new("Fresh installs keep auto-switch off until you enable it, with zero ads and zero hidden telemetry. Automatic release updates keep your build current.")
                            .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.checkbox(&mut self.settings.auto_switch_enabled, "Enable Smart Auto Switch (Smart on AC / Eco on Battery)");
                    ui.checkbox(&mut self.settings.auto_check_updates, "Auto-check GitHub Releases for new builds");
                    ui.checkbox(&mut self.settings.auto_install_updates, "Auto-download, verify SHA-256, install & restart");
                    ui.add_space(10.0);
                    if accent_button(ui, &p, "Continue to Dashboard").clicked() {
                        self.settings.first_run_completed = Some(true);
                        self.welcome_open = false;
                        self.save_settings();
                    }
                });
        }

        // Guarded Action Confirmation Modal.
        if let Some((confirm, action_id)) = self.pending_confirmation.clone() {
            egui::Window::new(&confirm.title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(440.0);
                    ui.label(&confirm.summary);
                    ui.add_space(6.0);
                    for d in &confirm.details {
                        ui.label(RichText::new(format!("• {d}")).size(12.0).color(p.warning));
                    }
                    if let Some(ref preview) = confirm.command_preview {
                        ui.add_space(6.0);
                        ui.label(RichText::new(preview).monospace().size(11.0).color(p.text_secondary));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if accent_button(ui, &p, "Confirm & Proceed").clicked() {
                            self.confirmed_action = Some(action_id);
                            self.pending_confirmation = None;
                        }
                        if ui.button("Cancel").clicked() {
                            self.pending_confirmation = None;
                        }
                    });
                });
        }

        // Patch Notes Modal.
        if self.patch_notes_open {
            if let Some(ref info) = self.latest_update.clone() {
                egui::Window::new(format!("Release Notes — {}", info.latest_version))
                    .collapsible(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.set_width(500.0);
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            ui.label(&info.release_notes);
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if accent_button(ui, &p, "Open Release Page").clicked() {
                                let _ = open_url_safe(&info.html_url);
                            }
                            if ui.button("Close").clicked() {
                                self.patch_notes_open = false;
                            }
                        });
                    });
            }
        }

        // Music Ambient Mode Overlay.
        if self.ambient_mode_open {
            let snap = self.music_service.snapshot();
            egui::Window::new("Ambient Mode")
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .frame(Frame::new().fill(c32("#E6090A0D")).stroke(Stroke::new(1.0, p.accent)).corner_radius(CornerRadius::same(18)).inner_margin(Margin::same(28)))
                .show(ctx, |ui| {
                    ui.set_width(420.0);
                    ui.vertical_centered(|ui| {
                        let title = snap.current_track.as_ref().map(|t| t.title.as_str()).unwrap_or("AxePower Music");
                        let artist = snap.current_track.as_ref().map(|t| t.artist.as_str()).unwrap_or("Ambient Visualizer");
                        ui.label(RichText::new("♫").size(48.0).color(p.accent));
                        ui.label(RichText::new(title).size(24.0).strong().color(Color32::WHITE));
                        ui.label(RichText::new(artist).size(14.0).color(Color32::LIGHT_GRAY));
                        ui.add_space(14.0);
                        if ui.button("Close Ambient Mode").clicked() {
                            self.ambient_mode_open = false;
                        }
                    });
                });
        }

        // Built-in Borderless Floating Performance Overlay (Pure Rust, optional, single-active, fullscreen-aware).
        let show_builtin_hud = self.settings.overlay.enabled
            && self.settings.overlay.active_provider
                == axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn
            && (!self.settings.overlay.fullscreen_only
                || axepower_core::services::gpu_overlay::is_fullscreen_app_active());
        if show_builtin_hud {
            let cfg = self.settings.overlay.clone();
            let scale = cfg.scale.clamp(0.8, 1.5);
            let win_size = match cfg.layout {
                axepower_core::models::OverlayLayout::CompactBar => [680.0 * scale, 48.0 * scale],
                axepower_core::models::OverlayLayout::Minimal => [210.0 * scale, 68.0 * scale],
                axepower_core::models::OverlayLayout::DetailedCard => [285.0 * scale, 220.0 * scale],
            };
            let pos = match cfg.position {
                axepower_core::models::OverlayPosition::TopLeft => [24.0, 24.0],
                axepower_core::models::OverlayPosition::TopRight => [1020.0, 24.0],
                axepower_core::models::OverlayPosition::BottomLeft => [24.0, 680.0],
                axepower_core::models::OverlayPosition::BottomRight => [1020.0, 680.0],
            };
            let mut vb = egui::ViewportBuilder::default()
                .with_title("AxePower HUD")
                .with_decorations(false)
                .with_transparent(true)
                .with_inner_size(win_size)
                .with_position(pos);
            if cfg.always_on_top {
                vb = vb.with_always_on_top();
            }

            let snap = self.telemetry.clone();
            let hist = self.telemetry_history.clone();
            let bat = self.power_status.clone();
            let mode = self.active_mode;
            let unit = self.settings.temperature_unit;
            let fms = self.last_frame_ms;

            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("axepower_hud_overlay"),
                vb,
                |ov_ctx, _| {
                    egui::CentralPanel::default()
                        .frame(Frame::NONE)
                        .show(ov_ctx, |ui| {
                            if ui
                                .interact(
                                    ui.max_rect(),
                                    egui::Id::new("hud_drag"),
                                    egui::Sense::drag(),
                                )
                                .drag_started()
                            {
                                ov_ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }
                            views::overlay::render_hud_contents(
                                ui, &cfg, &snap, &hist, &bat, mode, unit, fms, &p,
                            );
                        });
                    if ov_ctx.input(|i| i.viewport().close_requested()) {
                        self.settings.overlay.enabled = false;
                    }
                },
            );
        }
    }
}
