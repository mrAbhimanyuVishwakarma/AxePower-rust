use crate::app::AxePowerApp;
use crate::theme::{
    accent_button, badge_pill, card_frame, elevated_card_frame, section_heading, toggle_switch,
    SkinPalette,
};
use axepower_core::models::{InstalledGameInfo, PowerMode};
use axepower_core::services::game_mode::{GameModeService, GameScannerService};
use axepower_core::services::system_care::MemoryOptimizerService;
use egui::{Color32, RichText, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Game Mode & Boost",
        "Optimize your system for gaming by switching power plans, managing background apps, and boosting games.",
    );

    let purple = Color32::from_rgb(168, 85, 247);
    let gm_active = app.game_mode_service.is_active();
    let mut settings_changed = false;

    elevated_card_frame(p, if gm_active { Some(purple) } else { Some(p.accent) }).show(ui, |ui| {
        ui.columns(2, |cols| {
            cols[0].horizontal(|ui| {
                if let Some(tex) = app.textures.get("gamemode") {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(78.0)));
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Game Mode Master Activation")
                            .size(16.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    badge_pill(
                        ui,
                        if gm_active { "ACTIVE / ON" } else { "STANDBY / OFF" },
                        if gm_active { p.success } else { p.text_muted },
                        38,
                    );
                    ui.add_space(6.0);
                    let btn_label = if gm_active {
                        "Deactivate Game Mode"
                    } else {
                        "⚡ Activate Game Mode"
                    };
                    if accent_button(ui, p, btn_label).clicked() {
                        app.toggle_game_mode();
                    }
                });
            });

            cols[1].vertical(|ui| {
                ui.label(RichText::new("Dynamic Tuning").size(14.0).strong());
                ui.horizontal(|ui| {
                    ui.label("Auto-Pause Heavy Services");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        settings_changed |= toggle_switch(ui, &mut app.settings.auto_pause_heavy_services, p.accent).changed();
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Auto-Flush RAM Cache");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        settings_changed |= toggle_switch(ui, &mut app.settings.auto_flush_ram_cache, p.accent).changed();
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Auto-Restore on Exit");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        settings_changed |= toggle_switch(ui, &mut app.settings.auto_restore_on_exit, p.accent).changed();
                    });
                });
                ui.add_space(4.0);
                if ui.button("↻ Purge RAM / Optimize Memory").clicked() {
                    let res = MemoryOptimizerService::optimize_memory();
                    app.toast(if res.succeeded { res.stdout } else { res.stderr });
                }
            });
        });
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Game Library & Rules").size(15.5).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Scan Games").clicked() {
                    app.games = GameScannerService::scan_all(&app.settings.custom_games);
                    app.toast(format!("Scanned {} installed games.", app.games.len()));
                }
            });
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.new_game_name)
                    .hint_text("Custom game name")
                    .desired_width(180.0),
            );
            ui.add(
                egui::TextEdit::singleline(&mut app.new_game_path)
                    .hint_text("Path to executable")
                    .desired_width(280.0),
            );
            if accent_button(ui, p, "+ Add Custom").clicked() && !app.new_game_name.trim().is_empty() {
                let info = InstalledGameInfo {
                    id: format!("custom-{}", uuid::Uuid::new_v4()),
                    name: app.new_game_name.trim().to_string(),
                    platform: "Custom".to_string(),
                    install_path: String::new(),
                    executable_path: app.new_game_path.trim().to_string(),
                    executable_name: app.new_game_path.trim().to_string(),
                    preferred_mode: PowerMode::GameMode,
                    prefer_dedicated_gpu: true,
                    poster_path: None,
                    launch_uri: None,
                };
                app.settings.custom_games.push(info);
                app.games = GameScannerService::scan_all(&app.settings.custom_games);
                app.new_game_name.clear();
                app.new_game_path.clear();
                settings_changed = true;
            }
        });

        ui.add_space(6.0);
        if app.games.is_empty() {
            ui.label(
                RichText::new("No Steam / Heroic / Epic games detected yet. Click Scan Games or add a custom executable.")
                    .size(12.5)
                    .color(p.text_muted),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                for game in app.games.clone() {
                    elevated_card_frame(p, None).show(ui, |ui| {
                        ui.set_width(180.0);
                        ui.label(RichText::new(&game.name).strong().size(13.0));
                        ui.label(RichText::new(&game.platform).size(11.0).color(p.text_muted));
                        badge_pill(ui, game.preferred_mode.display_name(), p.beast, 32);
                        ui.add_space(4.0);
                        if ui.button("Launch").clicked() {
                            if let Err(e) = GameScannerService::launch_game(&game) {
                                app.toast(e);
                            }
                        }
                    });
                }
            });
        }
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Background Apps Booster").size(15.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() {
                        app.bg_apps = GameModeService::discover_background_apps(&app.settings.apps_to_close);
                    }
                    if ui.button("Close Selected").clicked() {
                        let pids: Vec<u32> = app
                            .bg_apps
                            .iter()
                            .filter(|a| a.selected)
                            .map(|a| a.pid)
                            .collect();
                        let (ok, fail) = app.game_mode_service.close_selected_apps(&pids);
                        app.toast(format!("Closed {ok} apps ({fail} failed)."));
                        app.bg_apps = GameModeService::discover_background_apps(&app.settings.apps_to_close);
                    }
                });
            });
            egui::ScrollArea::vertical()
                .id_salt("bg_apps_scroll")
                .max_height(210.0)
                .show(ui, |ui| {
                    for a in &mut app.bg_apps {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut a.selected, "");
                            ui.label(RichText::new(&a.name).size(12.5));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{:.0} MB", a.memory_mb))
                                        .size(11.5)
                                        .color(p.text_muted),
                                );
                            });
                        });
                    }
                });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Controller Navigation").size(15.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    settings_changed |= toggle_switch(ui, &mut app.settings.gamepad_navigation_enabled, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                if let Some(tex) = app.textures.get("xbox") {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::new(150.0, 96.0)));
                }
                if let Some(tex) = app.textures.get("ps5") {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::new(150.0, 96.0)));
                }
            });
            ui.label(RichText::new("Left Stick = Cursor  •  A / Cross = Select").size(12.0).color(p.text_secondary));
            ui.label(RichText::new("X / Square = Right Click  •  D-Pad = Navigation").size(12.0).color(p.text_secondary));
            ui.label(RichText::new("Back + Start = Toggle Gamepad Navigation").size(12.0).color(p.text_secondary));
        });
    });

    if settings_changed {
        app.save_settings();
    }
}
