use crate::app::{AxePowerApp, CareTab};
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::system_care::{
    dns_presets, CacheCleanerService, DnsOptimizerService, MemoryOptimizerService,
    SystemDoctorService,
};
use axepower_core::services::telemetry::format_bytes;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "System Care & Optimizer",
        "Safe junk cleanup, reversible tweaks, memory optimization, DNS tools, and SFC/DISM system health repair.",
    );

    ui.horizontal(|ui| {
        for (tab, lbl) in [
            (CareTab::Cleanup, "🧹 Junk Cleanup"),
            (CareTab::Tweaks, "⚙ Tweaks"),
            (CareTab::Dns, "🌐 DNS Optimizer"),
            (CareTab::Doctor, "🩺 System Doctor"),
        ] {
            if ui.selectable_label(app.care_tab == tab, lbl).clicked() {
                app.care_tab = tab;
            }
        }
    });
    ui.add_space(10.0);

    match app.care_tab {
        CareTab::Cleanup => {
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Temporary & Cache Buckets").size(15.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, p, "Scan Now").clicked() {
                            app.cache_buckets = CacheCleanerService::scan_buckets();
                            let total: u64 = app.cache_buckets.iter().map(|b| b.size_bytes).sum();
                            app.toast(format!("Scanned {} reclaimable across {} buckets.", format_bytes(total), app.cache_buckets.len()));
                        }
                        if ui.button("Preview Dry-Run").clicked() {
                            let (mut f, mut b) = (0usize, 0u64);
                            for bucket in app.cache_buckets.iter().filter(|x| x.selected) {
                                let (rf, rb, _) = CacheCleanerService::clean_bucket(bucket, true);
                                f += rf;
                                b += rb;
                            }
                            app.toast(format!("Dry-run: would remove {f} files ({})", format_bytes(b)));
                        }
                        if ui.button("Clean Selected").clicked() {
                            let (mut f, mut b, mut s) = (0usize, 0u64, 0usize);
                            for bucket in app.cache_buckets.iter().filter(|x| x.selected) {
                                let (rf, rb, sk) = CacheCleanerService::clean_bucket(bucket, false);
                                f += rf;
                                b += rb;
                                s += sk;
                            }
                            app.journal.record("SystemCare", "CleanCache", true, format!("Removed {f} files ({}), skipped {s}", format_bytes(b)), None);
                            app.toast(format!("Cleaned {f} files ({}), skipped {s} locked.", format_bytes(b)));
                            app.cache_buckets = CacheCleanerService::scan_buckets();
                        }
                    });
                });
                ui.separator();
                if app.cache_buckets.is_empty() {
                    ui.label(RichText::new("Click Scan Now to inspect temporary files safely.").color(p.text_muted));
                } else {
                    for b in &mut app.cache_buckets {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut b.selected, RichText::new(&b.label).strong());
                            ui.label(RichText::new(format!("{} ({} files)", b.path, b.file_count)).size(11.5).color(p.text_muted));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                badge_pill(ui, &b.size_label, p.accent, 34);
                            });
                        });
                    }
                }
            });
            ui.add_space(10.0);
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Memory Optimizer").size(15.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, p, "Optimize RAM").clicked() {
                            let r = MemoryOptimizerService::optimize_memory();
                            app.toast(if r.succeeded { r.stdout } else { r.stderr });
                        }
                    });
                });
            });
        }
        CareTab::Tweaks => {
            for t in &mut app.tweaks {
                card_frame(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut t.enabled, RichText::new(&t.name).strong().size(14.0));
                        badge_pill(ui, &t.category, p.accent, 28);
                        badge_pill(ui, &format!("Risk: {}", t.risk_level), if t.risk_level == "Low" { p.success } else { p.warning }, 28);
                        if t.recommended {
                            badge_pill(ui, "Recommended", p.success, 32);
                        }
                    });
                    ui.label(RichText::new(&t.description).size(12.0).color(p.text_secondary));
                });
                ui.add_space(6.0);
            }
        }
        CareTab::Dns => {
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("DNS Presets").size(15.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, p, "Flush DNS Cache").clicked() {
                            let r = DnsOptimizerService::flush_dns();
                            app.toast(if r.succeeded { format!("Flushed: {}", r.stdout.trim()) } else { r.stderr });
                        }
                    });
                });
                ui.separator();
                for preset in dns_presets() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&preset.name).strong());
                        badge_pill(ui, &format!("{} / {}", preset.primary, preset.secondary), p.accent, 28);
                        ui.label(RichText::new(&preset.description).size(12.0).color(p.text_muted));
                    });
                }
            });
        }
        CareTab::Doctor => {
            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new("System Integrity & Health Repair").size(15.0).strong());
                ui.horizontal(|ui| {
                    if accent_button(ui, p, "Run Health Check").clicked() {
                        let results = SystemDoctorService::run_health_check();
                        app.doctor_output = results
                            .into_iter()
                            .map(|r| format!("$ {}\n{}\n{}", r.command, r.stdout, r.stderr))
                            .collect::<Vec<_>>()
                            .join("\n---\n");
                    }
                    if ui.button("SFC /scannow").clicked() {
                        let r = SystemDoctorService::run_sfc_scan();
                        app.doctor_output = format!("$ {}\n{}\n{}", r.command, r.stdout, r.stderr);
                    }
                    if ui.button("DISM RestoreHealth").clicked() {
                        let r = SystemDoctorService::run_dism_repair();
                        app.doctor_output = format!("$ {}\n{}\n{}", r.command, r.stdout, r.stderr);
                    }
                });
                if !app.doctor_output.is_empty() {
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        ui.label(RichText::new(&app.doctor_output).monospace().size(11.5));
                    });
                }
            });
        }
    }
}
