use crate::app::AxePowerApp;
use crate::theme::{
    card_frame, draw_battery_chart, draw_sparkline, elevated_card_frame, primary_cta_button,
    toggle_switch, SkinPalette,
};
use axepower_core::models::PowerMode;
use axepower_core::services::telemetry::{format_bps, format_bytes};
use egui::{Color32, RichText, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    let avail_w = ui.available_width();
    let wide = avail_w >= 860.0;
    let gap = 16.0;
    let side_w = if wide { 270.0 } else { avail_w };
    let main_w = if wide { (avail_w - side_w - gap).max(460.0) } else { avail_w };

    let draw_main = |app: &mut AxePowerApp, ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(main_w);
            ui.label(
                RichText::new("Choose your power")
                    .size(28.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new("Balance performance, battery life, and fan noise.")
                    .size(13.0)
                    .color(p.text_secondary),
            );
            ui.add_space(14.0);

            // Three mode cards (Eco, Smart, Beast) side-by-side.
            let card_gap = 12.0;
            let card_w = ((main_w - card_gap * 2.0) / 3.0).max(140.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = card_gap;
                for (mode, tex_key, color, bullets) in [
                    (
                        PowerMode::Eco,
                        "eco",
                        p.eco,
                        ["Best battery life", "Lower temps", "Whisper quiet"],
                    ),
                    (
                        PowerMode::Smart,
                        "smart",
                        p.smart,
                        ["Balanced perf.", "Optimized battery", "Smart fan control"],
                    ),
                    (
                        PowerMode::Beast,
                        "beast",
                        p.beast,
                        ["Top performance", "Aggressive cooling", "Higher power use"],
                    ),
                ] {
                    let selected = app.selected_mode == mode;
                    let active = app.active_mode == mode;
                    let highlight = if selected { Some(color) } else { None };
                    let resp = elevated_card_frame(p, highlight)
                        .show(ui, |ui| {
                            ui.set_width((card_w - 34.0).max(100.0));
                            ui.set_min_height(248.0);
                            ui.vertical(|ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(4.0);
                                    if let Some(tex) = app.textures.get(tex_key) {
                                        ui.add(
                                            egui::Image::new(tex)
                                                .fit_to_exact_size(Vec2::splat(78.0)),
                                        );
                                    }
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(mode.display_name())
                                            .size(19.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    if active {
                                        ui.label(
                                            RichText::new("ACTIVE")
                                                .size(10.0)
                                                .strong()
                                                .color(color),
                                        );
                                    } else {
                                        ui.add_space(13.0);
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(mode.tagline())
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(12.0);
                                for b in bullets {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(RichText::new("•").color(color).strong());
                                        ui.label(
                                            RichText::new(b)
                                                .size(11.5)
                                                .color(p.text_secondary),
                                        );
                                    });
                                }
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        app.selected_mode = mode;
                    }
                }
            });

            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                let label = if app.active_mode == app.selected_mode {
                    format!("✓ Applied ({})", app.active_mode.display_name())
                } else {
                    format!("Apply {}", app.selected_mode.display_name())
                };
                if primary_cta_button(ui, p, &label, 196.0).clicked() {
                    app.apply_power_mode(app.selected_mode, "Dashboard Apply");
                }
            });
        });
    };

    let draw_side = |app: &mut AxePowerApp, ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(side_w);
            card_frame(p).show(ui, |ui| {
                ui.set_width((side_w - 34.0).max(180.0));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✓").color(p.success).strong());
                    ui.label(
                        RichText::new("Smart Auto Switch")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );
                });
                ui.add_space(6.0);

                let mut changed = false;
                ui.label(RichText::new("When plugged in:").size(11.5).color(p.text_secondary));
                egui::ComboBox::from_id_salt("dash_ac_mode")
                    .width(ui.available_width())
                    .selected_text(app.settings.plugged_in_mode.display_name())
                    .show_ui(ui, |ui| {
                        for m in [PowerMode::Eco, PowerMode::Smart, PowerMode::Beast] {
                            if ui
                                .selectable_value(&mut app.settings.plugged_in_mode, m, m.display_name())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });

                ui.label(RichText::new("When unplugged:").size(11.5).color(p.text_secondary));
                egui::ComboBox::from_id_salt("dash_dc_mode")
                    .width(ui.available_width())
                    .selected_text(app.settings.unplugged_mode.display_name())
                    .show_ui(ui, |ui| {
                        for m in [PowerMode::Eco, PowerMode::Smart, PowerMode::Beast] {
                            if ui
                                .selectable_value(&mut app.settings.unplugged_mode, m, m.display_name())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });

                ui.label(
                    RichText::new(format!(
                        "When battery below {}%:",
                        app.settings.low_battery_threshold_percent
                    ))
                    .size(11.5)
                    .color(p.text_secondary),
                );
                egui::ComboBox::from_id_salt("dash_low_mode")
                    .width(ui.available_width())
                    .selected_text(app.settings.low_battery_mode.display_name())
                    .show_ui(ui, |ui| {
                        for m in [PowerMode::Eco, PowerMode::Smart] {
                            if ui
                                .selectable_value(&mut app.settings.low_battery_mode, m, m.display_name())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Show notifications").size(12.0).color(p.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle_switch(ui, &mut app.settings.show_notifications, p.accent).changed() {
                            changed = true;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Auto switch active").size(12.0).color(p.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle_switch(ui, &mut app.settings.auto_switch_enabled, p.accent).changed() {
                            changed = true;
                        }
                    });
                });
                if changed {
                    app.save_settings();
                }
            });

            ui.add_space(12.0);
            card_frame(p).show(ui, |ui| {
                ui.set_width((side_w - 34.0).max(180.0));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Battery trend").size(13.5).strong().color(p.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("Last 24h").size(11.0).color(p.text_muted));
                    });
                });
                let history = app.battery_service.history_since_hours(24);
                draw_battery_chart(
                    ui,
                    72.0,
                    &history,
                    app.power_status.battery_percentage,
                    p,
                    ("24h ago", "12h ago", "Now"),
                );
            });
        });
    };

    if wide {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            draw_main(app, ui);
            draw_side(app, ui);
        });
    } else {
        draw_main(app, ui);
        ui.add_space(12.0);
        draw_side(app, ui);
    }

    ui.add_space(18.0);
    // Live 2x2 Hardware Telemetry Grid matching AxePower's performance monitor.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("LIVE HARDWARE & PERFORMANCE MONITOR")
                .size(11.5)
                .strong()
                .color(p.text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("● LIVE").size(11.0).strong().color(p.success));
        });
    });
    ui.add_space(6.0);

    let snap = app.telemetry.clone();
    let hist = app.telemetry_history.clone();
    let cpu_vals: Vec<f32> = hist.cpu.iter().copied().collect();
    let gpu_vals: Vec<f32> = hist.gpu.iter().copied().collect();
    let ram_vals: Vec<f32> = hist.ram.iter().copied().collect();
    let net_vals: Vec<f32> = hist.net_kbps.iter().copied().collect();
    let net_max = net_vals.iter().copied().fold(64.0_f32, f32::max);

    let grid_bg = p.sidebar;
    let unit = app.settings.temperature_unit;
    let hz_label = if snap.display_refresh_hz > 0 {
        format!(" @ {} Hz", snap.display_refresh_hz)
    } else {
        String::new()
    };

    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("CPU").size(13.0).strong().color(p.smart));
                ui.label(
                    RichText::new(format!(
                        "{:.2} GHz  {:.0}%{}",
                        snap.cpu_freq_ghz,
                        snap.cpu_usage_percent,
                        snap.cpu_temp_c
                            .map(|t| format!("  {}", unit.format_c(t as f64)))
                            .unwrap_or_default()
                    ))
                    .size(12.5)
                    .color(p.text_primary),
                );
            });
            draw_sparkline(ui, 56.0, &cpu_vals, 100.0, p.smart, grid_bg, p.divider);
            ui.label(
                RichText::new(format!("{} • {} threads", snap.cpu_name, snap.cpu_cores))
                    .size(11.0)
                    .color(p.text_muted),
            );
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("GPU")
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(168, 85, 247)),
                );
                ui.label(
                    RichText::new(format!(
                        "{:.2} GHz  {:.0}%{}",
                        snap.gpu_freq_ghz,
                        snap.gpu_usage_percent,
                        snap.gpu_temp_c
                            .map(|t| format!("  {}", unit.format_c(t as f64)))
                            .unwrap_or_default()
                    ))
                    .size(12.5)
                    .color(p.text_primary),
                );
            });
            draw_sparkline(
                ui,
                56.0,
                &gpu_vals,
                100.0,
                Color32::from_rgb(168, 85, 247),
                grid_bg,
                p.divider,
            );
            ui.label(RichText::new(&snap.gpu_name).size(11.0).color(p.text_muted));
        });
    });

    ui.add_space(10.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("RAM").size(13.0).strong().color(p.accent));
                ui.label(
                    RichText::new(format!(
                        "{} / {} ({:.0}%)",
                        format_bytes(snap.ram_used_bytes),
                        format_bytes(snap.ram_total_bytes),
                        snap.ram_usage_percent
                    ))
                    .size(12.5)
                    .color(p.text_primary),
                );
            });
            draw_sparkline(ui, 56.0, &ram_vals, 100.0, p.accent, grid_bg, p.divider);
            ui.label(
                RichText::new(format!(
                    "Swap: {} / {} • {} processes",
                    format_bytes(snap.swap_used_bytes),
                    format_bytes(snap.swap_total_bytes),
                    snap.process_count
                ))
                .size(11.0)
                .color(p.text_muted),
            );
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("INTERNET")
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(236, 72, 153)),
                );
                ui.label(
                    RichText::new(format!(
                        "↓ {}   ↑ {}",
                        format_bps(snap.net_rx_bps),
                        format_bps(snap.net_tx_bps)
                    ))
                    .size(12.5)
                    .color(p.text_primary),
                );
            });
            draw_sparkline(
                ui,
                56.0,
                &net_vals,
                net_max,
                Color32::from_rgb(236, 72, 153),
                grid_bg,
                p.divider,
            );
            ui.label(
                RichText::new(format!(
                    "Display: {}{} • Uptime {}h {}m",
                    snap.display_resolution,
                    hz_label,
                    snap.uptime_seconds / 3600,
                    (snap.uptime_seconds % 3600) / 60
                ))
                .size(11.0)
                .color(p.text_muted),
            );
        });
    });

    if !snap.disks.is_empty() {
        ui.add_space(10.0);
        card_frame(p).show(ui, |ui| {
            ui.label(RichText::new("STORAGE").size(11.5).strong().color(p.text_muted));
            ui.add_space(4.0);
            for d in snap.disks.iter().take(4) {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} ({})", d.mount_point, d.file_system))
                            .size(12.5)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} free of {}  ({:.0}%)",
                                format_bytes(d.available_bytes),
                                format_bytes(d.total_bytes),
                                d.used_percent
                            ))
                            .size(11.5)
                            .color(p.text_secondary),
                        );
                    });
                });
                let bar_color = if d.used_percent > 85.0 {
                    p.error
                } else if d.used_percent > 70.0 {
                    p.warning
                } else {
                    p.success
                };
                ui.add(
                    egui::ProgressBar::new((d.used_percent / 100.0).clamp(0.0, 1.0))
                        .fill(bar_color)
                        .desired_height(6.0),
                );
            }
        });
    }
}
