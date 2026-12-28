use crate::app::AxePowerApp;
use crate::theme::{accent_button, card_frame, section_heading, toggle_switch, SkinPalette};
use axepower_core::models::{AppRule, PowerMode};
use axepower_core::services::display::DisplayService;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Auto Switch",
        "Automatically switch power modes and display refresh rates on AC/battery changes and app launches.",
    );

    let mut changed = false;
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Enable Smart Auto Switch").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toggle_switch(ui, &mut app.settings.auto_switch_enabled, p.accent).changed() {
                    changed = true;
                }
            });
        });
        ui.separator();
        egui::Grid::new("auto_switch_grid")
            .num_columns(2)
            .spacing([24.0, 12.0])
            .show(ui, |ui| {
                ui.label("When plugged in (AC):");
                egui::ComboBox::from_id_salt("as_ac")
                    .selected_text(app.settings.plugged_in_mode.display_name())
                    .show_ui(ui, |ui| {
                        for m in PowerMode::ALL {
                            if ui
                                .selectable_value(&mut app.settings.plugged_in_mode, m, m.display_name())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("When on battery (DC):");
                egui::ComboBox::from_id_salt("as_dc")
                    .selected_text(app.settings.unplugged_mode.display_name())
                    .show_ui(ui, |ui| {
                        for m in PowerMode::ALL {
                            if ui
                                .selectable_value(&mut app.settings.unplugged_mode, m, m.display_name())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("Low battery rule:");
                ui.horizontal(|ui| {
                    if toggle_switch(ui, &mut app.settings.low_battery_rule_enabled, p.warning).changed() {
                        changed = true;
                    }
                    if ui
                        .add(egui::Slider::new(&mut app.settings.low_battery_threshold_percent, 5..=80).suffix("%"))
                        .changed()
                    {
                        changed = true;
                    }
                });
                ui.end_row();

                ui.label("Switch hysteresis delay:");
                if ui
                    .add(egui::Slider::new(&mut app.settings.switch_delay_seconds, 0..=60).suffix("s"))
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                let rates = DisplayService::supported_refresh_rates();
                ui.label("AC display refresh rate:");
                let ac_label = app
                    .settings
                    .ac_refresh_rate
                    .map(|r| format!("{r} Hz"))
                    .unwrap_or_else(|| "Keep current".to_string());
                egui::ComboBox::from_id_salt("as_ac_hz")
                    .selected_text(ac_label)
                    .show_ui(ui, |ui| {
                        if ui.selectable_value(&mut app.settings.ac_refresh_rate, None, "Keep current").changed() {
                            changed = true;
                        }
                        for r in &rates {
                            if ui
                                .selectable_value(&mut app.settings.ac_refresh_rate, Some(*r), format!("{r} Hz"))
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("Battery display refresh rate:");
                let dc_label = app
                    .settings
                    .dc_refresh_rate
                    .map(|r| format!("{r} Hz"))
                    .unwrap_or_else(|| "Keep current".to_string());
                egui::ComboBox::from_id_salt("as_dc_hz")
                    .selected_text(dc_label)
                    .show_ui(ui, |ui| {
                        if ui.selectable_value(&mut app.settings.dc_refresh_rate, None, "Keep current").changed() {
                            changed = true;
                        }
                        for r in &rates {
                            if ui
                                .selectable_value(&mut app.settings.dc_refresh_rate, Some(*r), format!("{r} Hz"))
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();
            });
    });

    ui.add_space(14.0);
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Per-App Rules").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toggle_switch(ui, &mut app.settings.app_rules_enabled, p.accent).changed() {
                    changed = true;
                }
            });
        });
        ui.label(
            RichText::new("Override power mode whenever a matching executable is running.")
                .size(12.0)
                .color(p.text_secondary),
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.new_rule_exe)
                    .hint_text("e.g. blender or cyberpunk2077.exe")
                    .desired_width(260.0),
            );
            egui::ComboBox::from_id_salt("new_rule_mode")
                .selected_text(app.new_rule_mode.display_name())
                .show_ui(ui, |ui| {
                    for m in PowerMode::ALL {
                        ui.selectable_value(&mut app.new_rule_mode, m, m.display_name());
                    }
                });
            if accent_button(ui, p, "+ Add Rule").clicked() && !app.new_rule_exe.trim().is_empty() {
                app.settings.app_rules.push(AppRule {
                    executable_name: app.new_rule_exe.trim().to_string(),
                    target_mode: app.new_rule_mode,
                });
                app.new_rule_exe.clear();
                changed = true;
            }
        });

        ui.add_space(8.0);
        let mut remove_idx = None;
        for (i, rule) in app.settings.app_rules.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&rule.executable_name).strong());
                ui.label(RichText::new("→").color(p.text_muted));
                ui.label(RichText::new(rule.target_mode.display_name()).color(p.accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Remove").clicked() {
                        remove_idx = Some(i);
                    }
                });
            });
        }
        if let Some(i) = remove_idx {
            app.settings.app_rules.remove(i);
            changed = true;
        }
        if app.settings.app_rules.is_empty() {
            ui.label(RichText::new("No per-app rules yet.").size(12.0).color(p.text_muted));
        }
    });

    if changed {
        app.save_settings();
    }
}
