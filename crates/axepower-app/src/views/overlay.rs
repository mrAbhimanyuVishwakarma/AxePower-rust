use crate::app::AxePowerApp;
use crate::theme::{
    accent_button, badge_pill, card_frame, draw_sparkline, section_heading, toggle_switch,
    SkinPalette,
};
use axepower_core::models::{OverlayLayout, OverlayPosition, OverlaySettings, PowerMode, PowerStatusInfo, TelemetrySnapshot};
use axepower_core::services::telemetry::{format_bps, format_bytes, TelemetryHistory};
use chrono::Local;
use egui::{Color32, CornerRadius, Frame, Margin, RichText, Stroke, Ui};

/// Renders the dedicated Overlay configuration page inside AxePower.
pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Performance Overlay (Optional — One Active at a Time)",
        "All overlays are optional and designed for full-screen apps/games. Pick a single provider (or keep Off) so you never stack background overlay apps.",
    );

    let mut changed = false;
    let is_builtin = app.settings.overlay.active_provider == axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn;

    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Active overlay:").strong().size(13.5));
            for choice in axepower_core::models::OverlayProviderChoice::ALL {
                let selected = app.settings.overlay.active_provider == choice;
                if ui.radio(selected, choice.display_name()).clicked() && !selected {
                    app.settings.overlay.active_provider = choice;
                    app.settings.overlay.enabled =
                        choice == axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn;
                    // When switching to a vendor overlay, open its settings/launcher if needed;
                    // stop redundant background vendor overlays automatically only when explicitly requested.
                    if let Some(comp) = app.gpu_overlays.iter().find(|c| {
                        matches!(
                            (choice, c.kind),
                            (axepower_core::models::OverlayProviderChoice::Steam, axepower_core::services::gpu_overlay::OverlayProviderKind::Steam)
                            | (axepower_core::models::OverlayProviderChoice::Nvidia, axepower_core::services::gpu_overlay::OverlayProviderKind::Nvidia)
                            | (axepower_core::models::OverlayProviderChoice::AmdRadeon, axepower_core::services::gpu_overlay::OverlayProviderKind::AmdRadeon)
                            | (axepower_core::models::OverlayProviderChoice::IntelGraphics, axepower_core::services::gpu_overlay::OverlayProviderKind::IntelGraphics)
                        )
                    }) {
                        app.toast(format!("Selected {} (hotkey: {}). Use Open Settings below if needed.", comp.name, comp.hotkey));
                    } else if choice == axepower_core::models::OverlayProviderChoice::Off {
                        app.toast("Performance overlay turned off (zero overhead).");
                    }
                    changed = true;
                }
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            badge_pill(
                ui,
                app.settings.overlay.active_provider.display_name(),
                if app.settings.overlay.active_provider == axepower_core::models::OverlayProviderChoice::Off {
                    p.text_muted
                } else {
                    p.success
                },
                38,
            );
            ui.add_space(12.0);
            ui.label("Full-screen apps only:");
            if toggle_switch(ui, &mut app.settings.overlay.fullscreen_only, p.accent).changed() {
                changed = true;
            }
            ui.label(
                RichText::new("Shortcut: Ctrl+Shift+O")
                    .size(12.0)
                    .color(p.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let lbl = if is_builtin && app.settings.overlay.enabled {
                    "Turn Off HUD"
                } else {
                    "Use Built-in HUD"
                };
                if accent_button(ui, p, lbl).clicked() {
                    if is_builtin && app.settings.overlay.enabled {
                        app.settings.overlay.enabled = false;
                        app.settings.overlay.active_provider = axepower_core::models::OverlayProviderChoice::Off;
                    } else {
                        app.settings.overlay.active_provider = axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn;
                        app.settings.overlay.enabled = true;
                    }
                    changed = true;
                }
            });
        });
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.label(RichText::new("Appearance & Placement").size(15.0).strong());
            egui::Grid::new("overlay_cfg_grid")
                .num_columns(2)
                .spacing([20.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Layout style:");
                    egui::ComboBox::from_id_salt("ov_layout")
                        .selected_text(app.settings.overlay.layout.display_name())
                        .show_ui(ui, |ui| {
                            for l in OverlayLayout::ALL {
                                changed |= ui
                                    .selectable_value(&mut app.settings.overlay.layout, l, l.display_name())
                                    .changed();
                            }
                        });
                    ui.end_row();

                    ui.label("Screen corner:");
                    egui::ComboBox::from_id_salt("ov_pos")
                        .selected_text(app.settings.overlay.position.display_name())
                        .show_ui(ui, |ui| {
                            for pos in OverlayPosition::ALL {
                                changed |= ui
                                    .selectable_value(&mut app.settings.overlay.position, pos, pos.display_name())
                                    .changed();
                            }
                        });
                    ui.end_row();

                    ui.label("Opacity:");
                    changed |= ui
                        .add(egui::Slider::new(&mut app.settings.overlay.opacity, 0.35..=0.98))
                        .changed();
                    ui.end_row();

                    ui.label("HUD scale:");
                    changed |= ui
                        .add(egui::Slider::new(&mut app.settings.overlay.scale, 0.8..=1.5).suffix("x"))
                        .changed();
                    ui.end_row();
                });

            ui.horizontal(|ui| {
                ui.label("Always on top");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut app.settings.overlay.always_on_top, p.accent).changed();
                });
            });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new("Visible Metrics").size(15.0).strong());
            ui.columns(2, |c| {
                changed |= c[0].checkbox(&mut app.settings.overlay.show_cpu, "CPU usage & clock").changed();
                changed |= c[0].checkbox(&mut app.settings.overlay.show_gpu, "GPU usage & clock").changed();
                changed |= c[0].checkbox(&mut app.settings.overlay.show_ram, "RAM used / total").changed();
                changed |= c[0].checkbox(&mut app.settings.overlay.show_net, "Network down / up").changed();
                changed |= c[0].checkbox(&mut app.settings.overlay.show_battery, "Battery & watts").changed();
                changed |= c[1].checkbox(&mut app.settings.overlay.show_temps, "Temperatures").changed();
                changed |= c[1].checkbox(&mut app.settings.overlay.show_sparkline, "Live CPU/GPU graph").changed();
                changed |= c[1].checkbox(&mut app.settings.overlay.show_frametime, "HUD FPS / frametime").changed();
                changed |= c[1].checkbox(&mut app.settings.overlay.show_power_mode, "Active power mode").changed();
                changed |= c[1].checkbox(&mut app.settings.overlay.show_clock, "System clock").changed();
            });
        });
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Live Preview").size(14.5).strong());
        ui.label(
            RichText::new("Matches the exact floating always-on-top HUD window.")
                .size(12.0)
                .color(p.text_muted),
        );
        ui.add_space(8.0);
        render_hud_contents(
            ui,
            &app.settings.overlay,
            &app.telemetry,
            &app.telemetry_history,
            &app.power_status,
            app.active_mode,
            app.settings.temperature_unit,
            app.last_frame_ms,
            p,
        );
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Zero-Bloat Vendor Overlay Switcher (Steam / NVIDIA / AMD / Intel)")
                    .size(15.0)
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh Detection").clicked() {
                    app.gpu_overlays = axepower_core::services::gpu_overlay::detect_overlay_companions();
                }
            });
        });
        ui.label(
            RichText::new("Avoid stacking multiple background overlay apps. Use AxePower's built-in HUD OR toggle your GPU/Steam vendor's built-in overlay and stop redundant processes.")
                .size(12.0)
                .color(p.text_secondary),
        );
        ui.add_space(6.0);
        let mut toast_msg: Option<String> = None;
        let mut refresh_needed = false;
        let companions = app.gpu_overlays.clone();
        for c in &companions {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&c.name).strong().size(13.5));
                        badge_pill(ui, &format!("Hotkey: {}", c.hotkey), p.accent, 28);
                        if c.detected {
                            badge_pill(ui, "Detected", p.success, 30);
                        } else {
                            badge_pill(ui, "Not Detected", p.text_muted, 24);
                        }
                        if c.running {
                            badge_pill(ui, "Running", p.warning, 34);
                        }
                    });
                    ui.label(RichText::new(&c.description).size(11.5).color(p.text_muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !matches!(c.kind, axepower_core::services::gpu_overlay::OverlayProviderKind::AxePowerBuiltIn) {
                        if c.running && ui.button("Stop Background").clicked() {
                            let (_, msg) = axepower_core::services::gpu_overlay::stop_companion_overlay(c);
                            toast_msg = Some(msg);
                            refresh_needed = true;
                        }
                        if ui.button(if c.detected { "Open Settings" } else { "Download" }).clicked() {
                            match axepower_core::services::gpu_overlay::open_companion_settings(c) {
                                Ok(m) | Err(m) => toast_msg = Some(m),
                            }
                        }
                    } else if ui.button(if is_builtin && app.settings.overlay.enabled { "Turn Off" } else { "Enable" }).clicked() {
                        if is_builtin && app.settings.overlay.enabled {
                            app.settings.overlay.enabled = false;
                            app.settings.overlay.active_provider = axepower_core::models::OverlayProviderChoice::Off;
                        } else {
                            app.settings.overlay.enabled = true;
                            app.settings.overlay.active_provider = axepower_core::models::OverlayProviderChoice::AxePowerBuiltIn;
                        }
                        changed = true;
                    }
                });
            });
            ui.separator();
        }
        if refresh_needed {
            app.gpu_overlays = axepower_core::services::gpu_overlay::detect_overlay_companions();
        }
        if let Some(m) = toast_msg {
            app.toast(m);
        }
    });

    ui.add_space(12.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Built-in Independence Roadmap").size(14.5).strong());
        for line in [
            "• Now: Pure Rust borderless always-on-top HUD + Steam/NVIDIA/AMD/Intel overlay switcher (stop redundant background apps).",
            "• Next (Windows): Native PresentMon / ETW DX11-DX12-Vulkan game FPS & 1% low capture without RTSS.",
            "• Next (Linux): Optional Vulkan implicit layer frame hook so zero MangoHud dependency is needed.",
            "• Goal: Replace every external helper tool over time with AxePower's own native Rust code.",
        ] {
            ui.label(RichText::new(line).size(12.0).color(p.text_secondary));
        }
    });

    if changed {
        app.save_settings();
    }
}

/// Renders the borderless floating OS overlay contents (used in both Live Preview and the real floating viewport).
#[allow(clippy::too_many_arguments)]
pub fn render_hud_contents(
    ui: &mut Ui,
    cfg: &OverlaySettings,
    snap: &TelemetrySnapshot,
    hist: &TelemetryHistory,
    bat: &PowerStatusInfo,
    mode: PowerMode,
    temp_unit: axepower_core::models::TemperatureUnit,
    frame_ms: f32,
    p: &SkinPalette,
) {
    let alpha = (cfg.opacity.clamp(0.35, 0.98) * 255.0) as u8;
    let bg = Color32::from_rgba_unmultiplied(8, 10, 14, alpha);
    let accent = p.accent;
    let scale = cfg.scale.clamp(0.8, 1.5);
    let fs = 12.0_f32 * scale;
    let fps = if frame_ms > 0.1 { (1000.0 / frame_ms).min(999.0) } else { 0.0 };

    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 140)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| match cfg.layout {
            OverlayLayout::CompactBar => {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0 * scale;
                    if cfg.show_power_mode {
                        ui.label(RichText::new(mode.display_name().to_uppercase()).size(fs).strong().color(accent));
                    }
                    if cfg.show_frametime {
                        ui.label(RichText::new(format!("HUD {fps:.0} FPS")).size(fs).monospace().color(Color32::from_rgb(52, 211, 153)));
                    }
                    if cfg.show_cpu {
                        let t = if cfg.show_temps {
                            snap.cpu_temp_c.map(|v| format!(" {}", temp_unit.format_c(v as f64))).unwrap_or_default()
                        } else {
                            String::new()
                        };
                        ui.label(RichText::new(format!("CPU {:.0}%{t}", snap.cpu_usage_percent)).size(fs).monospace().color(p.smart));
                    }
                    if cfg.show_gpu {
                        let t = if cfg.show_temps {
                            snap.gpu_temp_c.map(|v| format!(" {}", temp_unit.format_c(v as f64))).unwrap_or_default()
                        } else {
                            String::new()
                        };
                        ui.label(RichText::new(format!("GPU {:.0}%{t}", snap.gpu_usage_percent)).size(fs).monospace().color(Color32::from_rgb(192, 132, 252)));
                    }
                    if cfg.show_ram {
                        ui.label(RichText::new(format!("RAM {:.0}%", snap.ram_usage_percent)).size(fs).monospace().color(Color32::WHITE));
                    }
                    if cfg.show_net {
                        ui.label(RichText::new(format!("D:{}", format_bps(snap.net_rx_bps))).size(fs).monospace().color(Color32::from_rgb(244, 114, 182)));
                    }
                    if cfg.show_battery && bat.has_battery {
                        ui.label(RichText::new(format!("BAT {}%", bat.battery_percentage)).size(fs).monospace().color(p.success));
                    }
                    if cfg.show_clock {
                        ui.label(RichText::new(Local::now().format("%H:%M").to_string()).size(fs).monospace().color(Color32::LIGHT_GRAY));
                    }
                });
            }
            OverlayLayout::Minimal => {
                ui.vertical(|ui| {
                    if cfg.show_frametime {
                        ui.label(RichText::new(format!("{fps:.0} FPS  ({frame_ms:.1} ms)")).size(fs + 2.0).strong().monospace().color(Color32::from_rgb(52, 211, 153)));
                    }
                    if cfg.show_cpu || cfg.show_gpu {
                        ui.label(RichText::new(format!("CPU {:.0}%  |  GPU {:.0}%", snap.cpu_usage_percent, snap.gpu_usage_percent)).size(fs).monospace().color(Color32::WHITE));
                    }
                });
            }
            OverlayLayout::DetailedCard => {
                ui.set_min_width(240.0 * scale);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("AXEPOWER HUD").size(10.5 * scale).strong().color(accent));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if cfg.show_clock {
                            ui.label(RichText::new(Local::now().format("%H:%M:%S").to_string()).size(10.5 * scale).monospace().color(Color32::GRAY));
                        }
                        if cfg.show_power_mode {
                            ui.label(RichText::new(mode.display_name()).size(10.5 * scale).strong().color(p.success));
                        }
                    });
                });
                ui.separator();

                egui::Grid::new("hud_detail_grid")
                    .num_columns(3)
                    .spacing([12.0 * scale, 3.0 * scale])
                    .show(ui, |ui| {
                        if cfg.show_cpu {
                            ui.label(RichText::new("CPU").size(fs).strong().color(p.smart));
                            ui.label(RichText::new(format!("{:.0}%  {:.2}GHz", snap.cpu_usage_percent, snap.cpu_freq_ghz)).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(if cfg.show_temps { snap.cpu_temp_c.map(|v| temp_unit.format_c(v as f64)).unwrap_or_default() } else { String::new() }).size(fs).monospace().color(p.warning));
                            ui.end_row();
                        }
                        if cfg.show_gpu {
                            ui.label(RichText::new("GPU").size(fs).strong().color(Color32::from_rgb(192, 132, 252)));
                            ui.label(RichText::new(format!("{:.0}%  {:.2}GHz", snap.gpu_usage_percent, snap.gpu_freq_ghz)).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(if cfg.show_temps { snap.gpu_temp_c.map(|v| temp_unit.format_c(v as f64)).unwrap_or_default() } else { String::new() }).size(fs).monospace().color(p.warning));
                            ui.end_row();
                        }
                        if cfg.show_ram {
                            ui.label(RichText::new("RAM").size(fs).strong().color(p.accent));
                            ui.label(RichText::new(format!("{} / {}", format_bytes(snap.ram_used_bytes), format_bytes(snap.ram_total_bytes))).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(format!("{:.0}%", snap.ram_usage_percent)).size(fs).monospace().color(Color32::LIGHT_GRAY));
                            ui.end_row();
                        }
                        if cfg.show_net {
                            ui.label(RichText::new("NET").size(fs).strong().color(Color32::from_rgb(244, 114, 182)));
                            ui.label(RichText::new(format!("D: {}", format_bps(snap.net_rx_bps))).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(format!("U: {}", format_bps(snap.net_tx_bps))).size(fs).monospace().color(Color32::LIGHT_GRAY));
                            ui.end_row();
                        }
                        if cfg.show_battery {
                            ui.label(RichText::new("BAT").size(fs).strong().color(p.success));
                            ui.label(RichText::new(if bat.has_battery { format!("{}%  {}", bat.battery_percentage, bat.current_power_usage) } else { "AC Power".to_string() }).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(if bat.is_charging { "CHG" } else if bat.is_plugged_in { "AC" } else { "DC" }).size(fs).monospace().color(p.success));
                            ui.end_row();
                        }
                        if cfg.show_frametime {
                            ui.label(RichText::new("HUD").size(fs).strong().color(Color32::from_rgb(52, 211, 153)));
                            ui.label(RichText::new(format!("{fps:.0} FPS")).size(fs).monospace().color(Color32::WHITE));
                            ui.label(RichText::new(format!("{frame_ms:.1} ms")).size(fs).monospace().color(Color32::LIGHT_GRAY));
                            ui.end_row();
                        }
                    });

                if cfg.show_sparkline {
                    ui.add_space(4.0);
                    let cpu_vals: Vec<f32> = hist.cpu.iter().copied().collect();
                    draw_sparkline(
                        ui,
                        34.0 * scale,
                        &cpu_vals,
                        100.0,
                        p.smart,
                        Color32::from_rgba_unmultiplied(15, 18, 24, 190),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                    );
                }
            }
        });
}
