use crate::app::AxePowerApp;
use crate::theme::{accent_button, c32, card_frame, section_heading, toggle_switch, SkinPalette};
use axepower_core::models::{CloseBehaviour, TemperatureUnit};
use egui::{Color32, CornerRadius, RichText, Stroke, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Settings",
        "Themes & skins (all 43 AxePower JSON skins supported), startup preferences, diagnostics logs, and updates.",
    );

    let mut changed = false;

    card_frame(p).show(ui, |ui| {
        ui.label(
            RichText::new(format!("Theme & Skins ({} loaded)", app.skin_catalog.all().len()))
                .size(15.5)
                .strong(),
        );
        ui.label(
            RichText::new("Drop any skin.json folder into ./skins/ and it appears automatically.")
                .size(12.0)
                .color(p.text_muted),
        );
        ui.add_space(6.0);
        let skins: Vec<_> = app.skin_catalog.all().to_vec();
        let mut chosen_skin = None;
        egui::ScrollArea::vertical().id_salt("skins_scroll").max_height(210.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for skin in &skins {
                    let selected = app.settings.skin_id.eq_ignore_ascii_case(&skin.id);
                    let border = if selected {
                        Stroke::new(2.0_f32, c32(&skin.accent))
                    } else {
                        Stroke::new(1.0_f32, p.border)
                    };
                    let btn = egui::Frame::new()
                        .fill(c32(&skin.card))
                        .stroke(border)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(156.0);
                            ui.horizontal(|ui| {
                                let (dot, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                                ui.painter().circle_filled(dot.center(), 7.0, c32(&skin.accent));
                                ui.label(
                                    RichText::new(&skin.name)
                                        .size(12.5)
                                        .strong()
                                        .color(c32(&skin.text_primary)),
                                );
                            });
                            ui.label(
                                RichText::new(if skin.uses_acrylic { "Glass / Translucent" } else if skin.is_light { "Light" } else { "Dark" })
                                    .size(10.5)
                                    .color(c32(&skin.text_muted)),
                            );
                        })
                        .response
                        .interact(egui::Sense::click());
                    if btn.clicked() {
                        chosen_skin = Some(skin.id.clone());
                    }
                }
            });
        });
        if let Some(id) = chosen_skin {
            app.set_skin(&id);
            changed = true;
        }
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.label(RichText::new("General & Startup").size(15.0).strong());
            ui.horizontal(|ui| {
                ui.label("Show notifications");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.show_notifications, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Notify on mode switch");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.notify_on_mode_switch, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Low battery alert sound");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.low_battery_alert_sound, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Reduce motion");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.reduce_motion, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Temperature unit:");
                changed |= ui.selectable_value(&mut app.settings.temperature_unit, TemperatureUnit::Celsius, "°C").changed();
                changed |= ui.selectable_value(&mut app.settings.temperature_unit, TemperatureUnit::Fahrenheit, "°F").changed();
            });
            ui.horizontal(|ui| {
                ui.label("Close behaviour:");
                changed |= ui.selectable_value(&mut app.settings.close_behaviour, CloseBehaviour::MinimizeToTray, "Tray").changed();
                changed |= ui.selectable_value(&mut app.settings.close_behaviour, CloseBehaviour::Exit, "Exit").changed();
            });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new("Updates & Integrations").size(15.0).strong());
            ui.horizontal(|ui| {
                ui.label("Auto-check updates");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.auto_check_updates, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Auto-download installers");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.auto_download_updates, p.accent).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Auto-install & restart");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.auto_install_updates, p.success).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("LAN Drop port:");
                let mut port = app.settings.lan_drop_port as i32;
                if ui.add(egui::DragValue::new(&mut port).range(1024..=65535)).changed() {
                    app.settings.lan_drop_port = port as u16;
                    changed = true;
                }
            });
            ui.label(RichText::new("SteamGridDB API key (optional, for game posters):").size(12.0).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut app.settings.steam_grid_db_api_key).password(true)).changed() {
                changed = true;
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if accent_button(ui, p, "Check for Updates").clicked() {
                    app.check_updates_async();
                }
                if ui.button("Reset Defaults").clicked() {
                    if let Ok(def) = app.settings_service.reset_to_defaults() {
                        app.settings = def;
                        app.set_skin(&app.settings.skin_id.clone());
                        app.toast("Settings reset to defaults.");
                    }
                }
            });
        });
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Redacted Diagnostics Logs").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Clear Logs").clicked() {
                    app.log.clear();
                }
                if ui.button("Copy Redacted").clicked() {
                    ui.ctx().copy_text(app.log.export_redacted_text());
                    app.toast("Copied redacted diagnostics log to clipboard.");
                }
            });
        });
        egui::Frame::new()
            .fill(p.sidebar)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("logs_scroll").max_height(150.0).show(ui, |ui| {
                    let entries = app.log.entries();
                    for e in entries.iter().rev().take(60) {
                        let col = match e.level {
                            axepower_core::models::LogLevel::Error => p.error,
                            axepower_core::models::LogLevel::Warning => p.warning,
                            _ => Color32::from_gray(190),
                        };
                        ui.label(
                            RichText::new(format!("[{}] [{}] {}", e.timestamp.format("%H:%M:%S"), e.category, e.message))
                                .monospace()
                                .size(11.0)
                                .color(col),
                        );
                    }
                });
            });
    });

    if changed {
        app.save_settings();
    }
}
