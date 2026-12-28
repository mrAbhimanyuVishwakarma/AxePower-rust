use crate::app::AxePowerApp;
use crate::theme::{
    badge_pill, card_frame, draw_battery_chart, elevated_card_frame, section_heading,
    toggle_switch, SkinPalette,
};
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Battery Diagnostics",
        "Real-time power draw, wear level, cycle counts, temperature, and 24-hour discharge history.",
    );

    let bat = app.power_status.clone();
    let status_color = if bat.is_charging {
        p.success
    } else if !bat.is_plugged_in && bat.battery_percentage <= 25 {
        p.error
    } else {
        p.accent
    };

    elevated_card_frame(p, Some(status_color)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{}%", bat.battery_percentage))
                    .size(44.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(16.0);
            ui.vertical(|ui| {
                let state_text = if !bat.has_battery {
                    "AC Power (Desktop / Virtual Machine)"
                } else if bat.is_charging {
                    "Charging"
                } else if bat.is_plugged_in {
                    "Plugged in — Idle"
                } else {
                    "Discharging on Battery"
                };
                badge_pill(ui, state_text, status_color, 42);
                ui.label(
                    RichText::new(&bat.estimated_time_remaining)
                        .size(13.5)
                        .color(p.text_secondary),
                );
                ui.label(
                    RichText::new(format!("Power draw: {}", bat.current_power_usage))
                        .size(12.5)
                        .color(p.text_muted),
                );
            });
        });
        ui.add_space(8.0);
        ui.add(
            egui::ProgressBar::new((bat.battery_percentage.clamp(0, 100) as f32) / 100.0)
                .fill(status_color)
                .desired_height(10.0),
        );
    });

    ui.add_space(12.0);
    let temp_str = bat
        .temperature_c
        .map(|t| app.settings.temperature_unit.format_c(t))
        .unwrap_or_else(|| "Not reported".to_string());

    ui.columns(4, |cols| {
        for (i, (label, val, col)) in [
            ("Health", bat.health_percentage.as_str(), p.success),
            ("Cycle Count", bat.cycle_count.as_str(), p.accent),
            ("Temperature", temp_str.as_str(), p.warning),
            ("Voltage", bat.voltage.as_str(), p.smart),
        ]
        .into_iter()
        .enumerate()
        {
            card_frame(p).show(&mut cols[i], |ui| {
                ui.label(RichText::new(label).size(11.5).color(p.text_muted));
                ui.label(RichText::new(val).size(20.0).strong().color(col));
            });
        }
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("24-Hour Battery History").size(15.0).strong());
        let history = app.battery_service.history_since_hours(24);
        draw_battery_chart(
            ui,
            150.0,
            &history,
            bat.battery_percentage,
            p,
            ("24h ago", "12h ago", "Now"),
        );
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.label(RichText::new("Hardware Details").size(15.0).strong());
            egui::Grid::new("bat_hw_grid").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                ui.label("Health status:"); ui.label(&bat.health_status); ui.end_row();
                ui.label("Design capacity:"); ui.label(&bat.design_capacity); ui.end_row();
                ui.label("Full charge capacity:"); ui.label(&bat.full_charge_capacity); ui.end_row();
                ui.label("Chemistry:"); ui.label(&bat.chemistry); ui.end_row();
                ui.label("Manufacturer:"); ui.label(&bat.manufacturer); ui.end_row();
                ui.label("Serial:"); ui.label(&bat.serial_number); ui.end_row();
            });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new("Battery Care & Charge Modes").size(15.0).strong());
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label("Conservation Mode (cap ~80%)");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.conservation_mode_enabled, p.success).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Rapid Charge");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.rapid_charge_enabled, p.warning).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label("Overnight Smart Charging");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.overnight_battery_charging_enabled, p.accent).changed();
                });
            });
            ui.label(
                RichText::new("Hardware charge thresholds are applied on supported OEM laptops (Lenovo Legion/Ideapad WMI & ACPI charge_control_end_threshold).")
                    .size(11.5)
                    .color(p.text_muted),
            );
            if changed {
                app.save_settings();
            }
        });
    });
}
