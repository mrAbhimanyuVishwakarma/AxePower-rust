use crate::app::{AxePowerApp, UninstallerTab};
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::telemetry::format_bytes;
use axepower_core::services::uninstaller::{
    leftovers::scan_leftovers_in_roots, treemap::compute_treemap, ApplicationDiscoveryService,
};
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Uninstaller Pro",
        "Installed app inventory, protected-app safety guards, Sift4 leftover scanning, treemap size view, and uninstall history.",
    );

    ui.horizontal(|ui| {
        for (tab, lbl) in [
            (UninstallerTab::Apps, "📦 Applications"),
            (UninstallerTab::Leftovers, "🧹 Leftover Scanner"),
            (UninstallerTab::Treemap, "🗺 Size Treemap"),
            (UninstallerTab::History, "📜 History"),
        ] {
            if ui.selectable_label(app.uninstaller_tab == tab, lbl).clicked() {
                app.uninstaller_tab = tab;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if accent_button(ui, p, "Rescan Apps").clicked() {
                app.installed_apps = ApplicationDiscoveryService::discover_installed();
                app.toast(format!("Discovered {} installed applications.", app.installed_apps.len()));
            }
        });
    });
    ui.add_space(10.0);

    match app.uninstaller_tab {
        UninstallerTab::Apps => {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.uninstaller_search)
                        .hint_text("Filter installed apps...")
                        .desired_width(260.0),
                );
                ui.checkbox(&mut app.settings.uninstaller.show_system_components, "Show system/lib packages");
            });
            let q = app.uninstaller_search.to_ascii_lowercase();
            let filtered: Vec<_> = app
                .installed_apps
                .iter()
                .filter(|a| {
                    (app.settings.uninstaller.show_system_components || !a.is_system_component)
                        && (q.is_empty()
                            || a.display_name.to_ascii_lowercase().contains(&q)
                            || a.publisher.to_ascii_lowercase().contains(&q))
                })
                .take(200)
                .cloned()
                .collect();

            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new(format!("Showing {} apps", filtered.len())).size(12.0).color(p.text_muted));
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    for a in filtered {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&a.display_name).strong());
                                    if a.is_protected {
                                        badge_pill(ui, "Protected", p.warning, 34);
                                    }
                                    badge_pill(ui, a.app_type.display_name(), p.accent, 26);
                                });
                                ui.label(
                                    RichText::new(format!(
                                        "{} • v{} • {}",
                                        a.publisher,
                                        a.version,
                                        format_bytes(a.estimated_size_bytes)
                                    ))
                                    .size(11.5)
                                    .color(p.text_muted),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("Scan Leftovers").clicked() {
                                    let roots = ApplicationDiscoveryService::default_leftover_roots();
                                    app.leftovers = scan_leftovers_in_roots(&a, &roots);
                                    app.leftover_target_name = a.display_name.clone();
                                    app.uninstaller_tab = UninstallerTab::Leftovers;
                                }
                                if !a.is_protected && ui.button("Plan Uninstall").clicked() {
                                    let plan = ApplicationDiscoveryService::build_plan(&a, false, true, true);
                                    app.toast(format!("Command: {}", plan.command_preview));
                                }
                            });
                        });
                        ui.separator();
                    }
                });
            });
        }
        UninstallerTab::Leftovers => {
            card_frame(p).show(ui, |ui| {
                ui.label(
                    RichText::new(if app.leftover_target_name.is_empty() {
                        "Pick an app and click Scan Leftovers.".to_string()
                    } else {
                        format!("Leftovers matched for '{}': {}", app.leftover_target_name, app.leftovers.len())
                    })
                    .strong(),
                );
                for item in &mut app.leftovers {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut item.selected, "");
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.path).size(12.5));
                            ui.label(RichText::new(format!("{} • {:.0}% confidence • {}", item.reason, item.confidence_score * 100.0, format_bytes(item.size_bytes))).size(11.0).color(p.text_muted));
                        });
                    });
                }
            });
        }
        UninstallerTab::Treemap => {
            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new("Largest Installed Applications (Squarified Treemap)").strong());
                let mut pairs: Vec<(String, f64)> = app
                    .installed_apps
                    .iter()
                    .filter(|a| a.estimated_size_bytes > 0)
                    .map(|a| (a.display_name.clone(), a.estimated_size_bytes as f64))
                    .collect();
                pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                pairs.truncate(28);
                let w = ui.available_width().max(300.0);
                let h = 360.0;
                let rects = compute_treemap(&pairs, w, h);
                let (canvas, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                let painter = ui.painter_at(canvas);
                let palette = [
                    Color32::from_rgb(59, 130, 246),
                    Color32::from_rgb(16, 185, 129),
                    Color32::from_rgb(168, 85, 247),
                    Color32::from_rgb(249, 115, 22),
                    Color32::from_rgb(236, 72, 153),
                    Color32::from_rgb(14, 165, 233),
                ];
                for (i, r) in rects.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        Pos2::new(canvas.left() + r.x + 1.0, canvas.top() + r.y + 1.0),
                        Vec2::new((r.w - 2.0).max(1.0), (r.h - 2.0).max(1.0)),
                    );
                    let col = palette[i % palette.len()];
                    painter.rect_filled(rect, CornerRadius::same(4), col.gamma_multiply(0.75));
                    painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, p.window), egui::StrokeKind::Inside);
                    if rect.width() > 64.0 && rect.height() > 26.0 {
                        painter.text(
                            Pos2::new(rect.left() + 6.0, rect.top() + 8.0),
                            egui::Align2::LEFT_TOP,
                            format!("{}\n{}", r.label, format_bytes(r.value as u64)),
                            FontId::proportional(11.0),
                            Color32::WHITE,
                        );
                    }
                }
            });
        }
        UninstallerTab::History => {
            card_frame(p).show(ui, |ui| {
                let hist = app.uninstall_history.list();
                if hist.is_empty() {
                    ui.label(RichText::new("No uninstall actions recorded yet.").color(p.text_muted));
                } else {
                    for h in hist {
                        ui.label(format!("{} — {} ({:?})", h.timestamp.format("%Y-%m-%d %H:%M"), h.app_name, h.outcome));
                    }
                }
            });
        }
    }
}
