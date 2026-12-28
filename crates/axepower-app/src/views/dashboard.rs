use crate::app::{AxePowerApp, NavPage};
use crate::theme::{
    badge_pill, card_frame, draw_battery_chart, draw_sparkline, draw_vec_icon,
    elevated_card_frame, primary_apply_button, SkinPalette, VecIcon,
};
use axepower_core::models::{OverlayProviderChoice, PowerMode};
use axepower_core::services::telemetry::{format_bps, format_bytes};
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    let avail_w = ui.available_width();
    let wide = avail_w >= 860.0;
    let gap = 16.0;
    let side_w = if wide { 296.0 } else { avail_w };
    let main_w = if wide { (avail_w - side_w - gap).max(460.0) } else { avail_w };

    let draw_main = |app: &mut AxePowerApp, ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(main_w);

            // Top row: Heading on left + purple glowing "Game Mode >" pill button on right (exact v2.1.8 match).
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Choose your power")
                            .size(29.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new("Balance performance, battery life, and fan noise.")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let purple = Color32::from_rgb(168, 85, 247);
                    let gm_frame = Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(40, 26, 56, 220))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(168, 85, 247, 175)))
                        .corner_radius(CornerRadius::same(22))
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            // Outer layout is right_to_left; emit right-most item first to keep the pill compact.
                            ui.spacing_mut().item_spacing.x = 8.0;
                            draw_vec_icon(ui, VecIcon::ChevronRight, 13.0, purple);
                            ui.label(
                                RichText::new("Game Mode")
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            if let Some(tex) = app.textures.get("gamemode") {
                                ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(24.0)));
                            }
                        })
                        .response
                        .interact(Sense::click());
                    if gm_frame.clicked() {
                        app.page = NavPage::GameMode;
                    }
                });
            });

            ui.add_space(18.0);

            // Three tall, sleek Eco / Smart / Beast mode cards with original PNG badges & mini-icons!
            let card_gap = 12.0;
            let card_w = ((main_w - card_gap * 2.0) / 3.0).max(140.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = card_gap;
                for (mode, tex_key, color, bullets) in [
                    (
                        PowerMode::Eco,
                        "eco",
                        p.eco,
                        [
                            ("mini_bat_eco", "Best battery life"),
                            ("mini_thermo_smart", "Lower temps"),
                            ("mini_vol_eco", "Whisper quiet"),
                        ],
                    ),
                    (
                        PowerMode::Smart,
                        "smart",
                        p.smart,
                        [
                            ("mini_perf_smart", "Balanced performance"),
                            ("mini_bat_smart", "Optimized battery"),
                            ("mini_thermo_smart", "Smart fan control"),
                        ],
                    ),
                    (
                        PowerMode::Beast,
                        "beast",
                        p.beast,
                        [
                            ("mini_perf_beast", "Top performance"),
                            ("mini_thermo_beast", "Aggressive cooling"),
                            ("mini_bolt_beast", "Higher power usage"),
                        ],
                    ),
                ] {
                    let selected = app.selected_mode == mode;
                    let active = app.active_mode == mode;
                    let highlight = if selected { Some(color) } else { None };
                    let resp = elevated_card_frame(p, highlight)
                        .show(ui, |ui| {
                            ui.set_width((card_w - 34.0).max(100.0));
                            ui.set_min_height(312.0);
                            ui.vertical(|ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(10.0);
                                    if let Some(tex) = app.textures.get(tex_key) {
                                        ui.add(
                                            egui::Image::new(tex)
                                                .fit_to_exact_size(Vec2::splat(106.0)),
                                        );
                                    }
                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(mode.display_name())
                                            .size(22.0)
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
                                        ui.label(RichText::new(" ").size(10.0));
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(mode.tagline())
                                            .size(11.5)
                                            .color(p.text_secondary),
                                    );
                                });
                                ui.add_space(18.0);
                                for (mini_key, text) in bullets {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        if let Some(tex) = app.textures.get(mini_key) {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .fit_to_exact_size(Vec2::splat(16.0)),
                                            );
                                        }
                                        ui.label(
                                            RichText::new(text)
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        );
                                    });
                                    ui.add_space(4.0);
                                }
                            });
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        app.selected_mode = mode;
                    }
                }
            });

            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                let is_applied = app.active_mode == app.selected_mode;
                let label = if is_applied { "Apply" } else { "Apply" };
                if primary_apply_button(ui, p, label, true, 168.0).clicked() {
                    app.apply_power_mode(app.selected_mode, "Dashboard Apply");
                }
            });
        });
    };

    let draw_side = |app: &mut AxePowerApp, ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_width(side_w);

            // 1. WHAT'S NEW / Corner Performance HUD quick card (matches v2.1.8 top-right card!)
            card_frame(p).show(ui, |ui| {
                ui.set_width((side_w - 30.0).max(180.0));
                ui.horizontal(|ui| {
                    draw_vec_icon(ui, VecIcon::Star, 12.0, p.text_secondary);
                    ui.label(
                        RichText::new("WHAT'S NEW")
                            .size(10.5)
                            .strong()
                            .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        badge_pill(ui, "NEW IN 2.1.6", p.accent, 34);
                    });
                });
                ui.add_space(4.0);
                let hud_btn = Frame::new()
                    .fill(p.sidebar)
                    .stroke(Stroke::new(1.0_f32, p.divider))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            draw_vec_icon(ui, VecIcon::OverlayHud, 14.0, p.text_secondary);
                            ui.label(
                                RichText::new("Corner Performance HUD")
                                    .size(12.0)
                                    .color(p.text_primary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                draw_vec_icon(
                                    ui,
                                    if app.whats_new_expanded {
                                        VecIcon::ChevronUp
                                    } else {
                                        VecIcon::ChevronDown
                                    },
                                    12.0,
                                    p.text_muted,
                                );
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if hud_btn.clicked() {
                    app.whats_new_expanded = !app.whats_new_expanded;
                }
                if app.whats_new_expanded {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "Active: {} ({})",
                            app.settings.overlay.active_provider.display_name(),
                            if app.settings.overlay.fullscreen_only {
                                "Fullscreen only"
                            } else {
                                "Always"
                            }
                        ))
                        .size(11.0)
                        .color(p.text_muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for choice in [
                            OverlayProviderChoice::Off,
                            OverlayProviderChoice::AxePowerBuiltIn,
                            OverlayProviderChoice::Steam,
                            OverlayProviderChoice::Nvidia,
                            OverlayProviderChoice::AmdRadeon,
                        ] {
                            let active = app.settings.overlay.active_provider == choice;
                            let lbl = match choice {
                                OverlayProviderChoice::Off => "Off",
                                OverlayProviderChoice::AxePowerBuiltIn => "HUD",
                                OverlayProviderChoice::Steam => "Steam",
                                OverlayProviderChoice::Nvidia => "NVIDIA",
                                OverlayProviderChoice::AmdRadeon => "AMD",
                                OverlayProviderChoice::IntelGraphics => "Intel",
                            };
                            if ui.selectable_label(active, lbl).clicked() {
                                app.settings.overlay.active_provider = choice;
                                app.settings.overlay.enabled =
                                    choice == OverlayProviderChoice::AxePowerBuiltIn;
                                app.save_settings();
                            }
                        }
                    });
                }
            });

            ui.add_space(10.0);

            // 2. Compact CPU & GPU TELEMETRY 2x2 grid + Storage bars right inside one sleek card!
            let snap = app.telemetry.clone();
            let hist = app.telemetry_history.clone();
            let cpu_vals: Vec<f32> = hist.cpu.iter().copied().collect();
            let gpu_vals: Vec<f32> = hist.gpu.iter().copied().collect();
            let ram_vals: Vec<f32> = hist.ram.iter().copied().collect();
            let net_vals: Vec<f32> = hist.net_kbps.iter().copied().collect();
            let net_max = net_vals.iter().copied().fold(32.0_f32, f32::max);
            let unit = app.settings.temperature_unit;
            let purple = Color32::from_rgb(168, 85, 247);
            let pink = Color32::from_rgb(236, 72, 153);

            card_frame(p).show(ui, |ui| {
                ui.set_width((side_w - 30.0).max(180.0));
                ui.horizontal(|ui| {
                    draw_vec_icon(ui, VecIcon::Cpu, 13.0, p.text_secondary);
                    ui.label(
                        RichText::new("CPU & GPU TELEMETRY")
                            .size(10.5)
                            .strong()
                            .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("LIVE").size(10.0).strong().color(p.success));
                        draw_vec_icon(ui, VecIcon::Dot, 8.0, p.success);
                    });
                });
                ui.add_space(6.0);

                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        ui.label(RichText::new("CPU").size(10.5).strong().color(p.smart));
                        ui.label(
                            RichText::new(format!(
                                "{:.2} GHz {:.0}%{}",
                                snap.cpu_freq_ghz,
                                snap.cpu_usage_percent,
                                snap.cpu_temp_c
                                    .map(|t| format!(" {}", unit.format_c(t as f64)))
                                    .unwrap_or_default()
                            ))
                            .size(9.5)
                            .color(p.text_secondary),
                        );
                        draw_sparkline(ui, 36.0, &cpu_vals, 100.0, p.smart, p.sidebar, p.divider);
                    });
                    cols[1].vertical(|ui| {
                        ui.label(RichText::new("GPU").size(10.5).strong().color(purple));
                        ui.label(
                            RichText::new(format!(
                                "{:.1} GHz {:.0}%{}",
                                snap.gpu_freq_ghz,
                                snap.gpu_usage_percent,
                                snap.gpu_temp_c
                                    .map(|t| format!(" {}", unit.format_c(t as f64)))
                                    .unwrap_or_default()
                            ))
                            .size(9.5)
                            .color(p.text_secondary),
                        );
                        draw_sparkline(ui, 36.0, &gpu_vals, 100.0, purple, p.sidebar, p.divider);
                    });
                });
                ui.add_space(6.0);
                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        ui.label(RichText::new("RAM").size(10.5).strong().color(p.accent));
                        ui.label(
                            RichText::new(format!(
                                "{}/{} ({:.0}%)",
                                format_bytes(snap.ram_used_bytes).replace(" GB", ""),
                                format_bytes(snap.ram_total_bytes),
                                snap.ram_usage_percent
                            ))
                            .size(9.5)
                            .color(p.text_secondary),
                        );
                        draw_sparkline(ui, 36.0, &ram_vals, 100.0, p.accent, p.sidebar, p.divider);
                    });
                    cols[1].vertical(|ui| {
                        ui.label(RichText::new("NET").size(10.5).strong().color(pink));
                        ui.label(
                            RichText::new(format!(
                                "D:{} U:{}",
                                format_bps(snap.net_rx_bps).replace(" B/s", "B"),
                                format_bps(snap.net_tx_bps).replace(" B/s", "B")
                            ))
                            .size(9.5)
                            .color(p.text_secondary),
                        );
                        draw_sparkline(ui, 36.0, &net_vals, net_max, pink, p.sidebar, p.divider);
                    });
                });

                // Storage bars right inside telemetry card (matching v2.1.8!)
                for d in snap.disks.iter().take(2) {
                    ui.add_space(6.0);
                    Frame::new()
                        .fill(p.sidebar)
                        .stroke(Stroke::new(1.0_f32, p.divider))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            let pct_col = if d.used_percent >= 88.0 {
                                p.error
                            } else if d.used_percent >= 72.0 {
                                p.warning
                            } else {
                                p.success
                            };
                            ui.horizontal(|ui| {
                                let label = if d.name.is_empty() {
                                    d.mount_point.clone()
                                } else {
                                    format!("{} ({})", d.name, d.mount_point.trim_end_matches('\\'))
                                };
                                ui.label(RichText::new(label).size(10.5).strong().color(p.text_primary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{:.0}%", d.used_percent))
                                            .size(10.5)
                                            .strong()
                                            .color(pct_col),
                                    );
                                });
                            });
                            ui.label(
                                RichText::new(format!(
                                    "{} free of {}",
                                    format_bytes(d.available_bytes),
                                    format_bytes(d.total_bytes)
                                ))
                                .size(9.5)
                                .color(p.text_muted),
                            );
                            ui.add(
                                egui::ProgressBar::new((d.used_percent / 100.0).clamp(0.0, 1.0))
                                    .fill(pct_col)
                                    .desired_height(4.0),
                            );
                        });
                }
            });

            ui.add_space(10.0);

            // 3. BATTERY area trend card (matching v2.1.8 bottom-right card!)
            card_frame(p).show(ui, |ui| {
                ui.set_width((side_w - 30.0).max(180.0));
                ui.horizontal(|ui| {
                    draw_vec_icon(ui, VecIcon::Battery, 13.0, p.text_secondary);
                    ui.label(
                        RichText::new("BATTERY")
                            .size(10.5)
                            .strong()
                            .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{}%", app.power_status.battery_percentage))
                                .size(12.5)
                                .strong()
                                .color(p.success),
                        );
                        ui.label(
                            RichText::new(format!("Mode: {}", app.active_mode.display_name()))
                                .size(10.5)
                                .color(p.accent),
                        );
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
}
