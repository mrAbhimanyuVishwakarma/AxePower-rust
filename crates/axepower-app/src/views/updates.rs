use crate::app::{AxePowerApp, UpdatesTab};
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::processes::open_url_safe;
use axepower_core::services::software_hub::SoftwareCatalog;
use axepower_core::services::windows_update::WindowsUpdateShieldService;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Windows Update & Software Hub",
        "Install trusted apps, inspect available package upgrades, and manage Update Shield policies and restore points.",
    );

    ui.horizontal(|ui| {
        for (tab, lbl) in [
            (UpdatesTab::SoftwareHub, "🛍 Software Hub"),
            (UpdatesTab::Upgrades, "🔄 Upgrades"),
            (UpdatesTab::UpdateShield, "🛡 Update Shield"),
        ] {
            if ui.selectable_label(app.updates_tab == tab, lbl).clicked() {
                app.updates_tab = tab;
            }
        }
    });
    ui.add_space(10.0);

    match app.updates_tab {
        UpdatesTab::SoftwareHub => {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.software_search)
                        .hint_text("Search packages (e.g. Steam, OBS, Blender)...")
                        .desired_width(280.0),
                );
            });
            ui.add_space(8.0);
            let q = app.software_search.to_ascii_lowercase();
            let items: Vec<_> = app
                .software_catalog
                .items()
                .iter()
                .filter(|x| {
                    q.is_empty()
                        || x.name.to_ascii_lowercase().contains(&q)
                        || x.category.to_ascii_lowercase().contains(&q)
                        || x.description.to_ascii_lowercase().contains(&q)
                })
                .cloned()
                .collect();
            ui.horizontal_wrapped(|ui| {
                for pkg in items {
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(260.0);
                        ui.label(RichText::new(&pkg.name).strong().size(14.0));
                        badge_pill(ui, &pkg.category, p.accent, 30);
                        ui.label(RichText::new(&pkg.description).size(11.5).color(p.text_secondary));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if accent_button(ui, p, "Install").clicked() {
                                let res = SoftwareCatalog::install_package(&pkg);
                                app.terminal_service.append(format!("[SoftwareHub] {} -> {}", pkg.name, if res.succeeded { res.stdout.clone() } else { res.stderr.clone() }));
                                app.toast(if res.succeeded { format!("Installed {}", pkg.name) } else { res.stderr });
                            }
                            if !pkg.web_url.is_empty() && ui.button("Website").clicked() {
                                let _ = open_url_safe(&pkg.web_url);
                            }
                        });
                    });
                }
            });
        }
        UpdatesTab::Upgrades => {
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Available Package Upgrades").size(15.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, p, "Scan Upgrades").clicked() {
                            app.available_upgrades = SoftwareCatalog::list_available_upgrades();
                            app.toast(format!("Found {} upgradable packages.", app.available_upgrades.len()));
                        }
                    });
                });
                ui.separator();
                if app.available_upgrades.is_empty() {
                    ui.label(RichText::new("Click Scan Upgrades to check WinGet (Windows) or APT (Linux).").color(p.text_muted));
                } else {
                    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                        for (id, name, cur, avail) in &app.available_upgrades {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(name).strong());
                                ui.label(RichText::new(id).size(11.0).color(p.text_muted));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{cur} → {avail}")).color(p.success));
                                });
                            });
                            ui.separator();
                        }
                    });
                }
            });
        }
        UpdatesTab::UpdateShield => {
            let mut pending_toast: Option<String> = None;
            card_frame(p).show(ui, |ui| {
                let st = &mut app.update_shield;
                ui.label(RichText::new("Update Shield Status").size(15.0).strong());
                ui.label(RichText::new(&st.last_checked_summary).color(p.text_secondary));
                badge_pill(
                    ui,
                    if st.pending_reboot { "Reboot Required" } else { "No Pending Reboot" },
                    if st.pending_reboot { p.warning } else { p.success },
                    38,
                );
                ui.separator();
                ui.checkbox(&mut st.updates_paused, "Pause automatic feature updates");
                ui.checkbox(&mut st.drivers_excluded, "Exclude driver updates from Windows Update");
                ui.checkbox(&mut st.metered_deferral, "Defer updates on metered connections");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, p, "Create Restore Point").clicked() {
                        let res = WindowsUpdateShieldService::create_restore_point("AxePower Update Shield");
                        pending_toast = Some(if res.succeeded { res.stdout } else { res.stderr });
                    }
                    if ui.button("Repair / Audit Update DB").clicked() {
                        let res = WindowsUpdateShieldService::reset_update_components();
                        pending_toast = Some(if res.succeeded {
                            format!("OK: {}", res.stdout.lines().next().unwrap_or("Done"))
                        } else {
                            res.stderr
                        });
                    }
                    if ui.button("Check Firmware").clicked() {
                        let res = WindowsUpdateShieldService::check_firmware_updates();
                        pending_toast = Some(if res.succeeded { res.stdout } else { res.stderr });
                    }
                });
            });
            if let Some(msg) = pending_toast {
                app.toast(msg);
            }
        }
    }
}
