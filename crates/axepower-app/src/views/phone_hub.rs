use crate::app::{AxePowerApp, PhoneTab};
use crate::theme::{
    accent_button, badge_pill, card_frame, draw_qr_code, elevated_card_frame, section_heading,
    SkinPalette,
};
use axepower_core::services::phone_hub::{
    PhoneHubService, PHONE_LINK_ANDROID_URL, PHONE_LINK_IOS_URL, SPACEDISK_ANDROID_URL,
    SPACEDISK_DOWNLOAD_URL, SPACEDISK_IOS_URL,
};
use axepower_core::services::processes::open_url_safe;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Phone Hub",
        "Android mirroring (scrcpy), second monitor (spacedesk), offline Wi-Fi LAN Drop, and Phone Link.",
    );

    ui.horizontal(|ui| {
        for (tab, lbl) in [
            (PhoneTab::PhoneControl, "📱 Phone Control"),
            (PhoneTab::SecondMonitor, "🖥 Second Monitor"),
            (PhoneTab::LanDrop, "📂 LAN Drop"),
            (PhoneTab::PhoneLink, "🔗 Phone Link"),
        ] {
            if ui.selectable_label(app.phone_tab == tab, lbl).clicked() {
                app.phone_tab = tab;
            }
        }
    });
    ui.add_space(10.0);

    match app.phone_tab {
        PhoneTab::PhoneControl => render_scrcpy(app, ui, p),
        PhoneTab::SecondMonitor => render_spacedesk(ui, p),
        PhoneTab::LanDrop => render_lan_drop(app, ui, p),
        PhoneTab::PhoneLink => render_phone_link(app, ui, p),
    }
}

fn render_scrcpy(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    let st = app.phone_status.clone();
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            badge_pill(
                ui,
                if st.adb_installed { "ADB: Found" } else { "ADB: Missing" },
                if st.adb_installed { p.success } else { p.warning },
                38,
            );
            badge_pill(
                ui,
                if st.scrcpy_installed { "scrcpy: Found" } else { "scrcpy: Missing" },
                if st.scrcpy_installed { p.success } else { p.warning },
                38,
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh Devices").clicked() {
                    app.phone_status = PhoneHubService::probe();
                }
            });
        });
        ui.add_space(8.0);
        egui::Grid::new("scrcpy_opts").num_columns(2).spacing([20.0, 8.0]).show(ui, |ui| {
            ui.label("Max resolution (px):");
            ui.add(egui::Slider::new(&mut app.scrcpy_opts.max_size, 720..=2560));
            ui.end_row();
            ui.label("Max FPS:");
            ui.add(egui::Slider::new(&mut app.scrcpy_opts.max_fps, 30..=120));
            ui.end_row();
            ui.label("Bitrate (Mbps):");
            ui.add(egui::Slider::new(&mut app.scrcpy_opts.bit_rate_mbps, 2..=32));
            ui.end_row();
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut app.scrcpy_opts.stay_awake, "Stay awake");
            ui.checkbox(&mut app.scrcpy_opts.turn_screen_off, "Turn phone screen off");
            ui.checkbox(&mut app.scrcpy_opts.always_on_top, "Always on top");
            ui.checkbox(&mut app.scrcpy_opts.audio_enabled, "Forward audio");
        });
        ui.add_space(6.0);
        if accent_button(ui, p, "▶ Start Screen Mirroring (scrcpy)").clicked() {
            match PhoneHubService::launch_scrcpy(&app.scrcpy_opts) {
                Ok(m) | Err(m) => app.toast(m),
            }
        }
        ui.separator();
        ui.label(RichText::new("Sideload APK via ADB").strong());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.apk_path_input)
                    .hint_text("Path to .apk file")
                    .desired_width(320.0),
            );
            if ui.button("Install APK").clicked() {
                match PhoneHubService::sideload_apk(app.apk_path_input.trim()) {
                    Ok(m) | Err(m) => app.toast(m),
                }
            }
        });
        ui.label(
            RichText::new(format!("Connected ADB devices: {}", st.connected_devices.join(", ")))
                .size(12.0)
                .color(p.text_muted),
        );
    });
}

fn render_spacedesk(ui: &mut Ui, p: &SkinPalette) {
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("spacedesk Second Monitor").size(16.0).strong());
        ui.label(
            RichText::new("Extend your PC desktop wirelessly onto Android, iPhone, or iPad. Install the Windows driver on PC and scan a QR code for the viewer app.")
                .color(p.text_secondary),
        );
        ui.add_space(8.0);
        if accent_button(ui, p, "Open spacedesk Driver Download").clicked() {
            let _ = open_url_safe(SPACEDISK_DOWNLOAD_URL);
        }
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            cols[0].vertical_centered(|ui| {
                ui.label(RichText::new("Android Viewer").strong());
                draw_qr_code(ui, SPACEDISK_ANDROID_URL, 160.0);
            });
            cols[1].vertical_centered(|ui| {
                ui.label(RichText::new("iOS / iPadOS Viewer").strong());
                draw_qr_code(ui, SPACEDISK_IOS_URL, 160.0);
            });
        });
    });
}

fn render_lan_drop(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    let status = app.lan_drop_service.status();
    elevated_card_frame(p, if status.running { Some(p.success) } else { None }).show(ui, |ui| {
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| {
                ui.horizontal(|ui| {
                    badge_pill(
                        ui,
                        if status.running { "SERVER LIVE" } else { "STOPPED" },
                        if status.running { p.success } else { p.text_muted },
                        40,
                    );
                    if status.running {
                        if ui.button("Stop Server").clicked() {
                            app.lan_drop_service.stop();
                            app.toast("LAN Drop server stopped.");
                        }
                    } else if accent_button(ui, p, "Start LAN Drop Server").clicked() {
                        match app.lan_drop_service.start(app.rt.handle(), app.settings.lan_drop_port) {
                            Ok(st) => app.toast(format!("LAN Drop listening on {}", st.bind_addr)),
                            Err(e) => app.toast(e),
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(RichText::new(format!("Shared folder: {}", status.shared_dir)).size(12.0).color(p.text_secondary));
                if status.running {
                    ui.label(RichText::new("Portal URL (with session token):").size(12.0).color(p.text_muted));
                    ui.label(RichText::new(&status.url).monospace().size(11.5).color(p.accent));
                    if ui.button("Open Portal in Browser").clicked() {
                        let _ = open_url_safe(&status.url);
                    }
                } else {
                    ui.label(
                        RichText::new("Off by default. Starting creates a fresh 192-bit bearer token embedded in the QR code so devices on your local Wi-Fi can upload files, sync notes, and control Music without installing an app.")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                }
            });
            cols[1].vertical_centered(|ui| {
                if status.running {
                    ui.label(RichText::new("Scan with Phone Camera").strong());
                    draw_qr_code(ui, &status.url, 175.0);
                } else {
                    ui.label(RichText::new("QR code appears once started").color(p.text_muted));
                }
            });
        });
    });

    ui.add_space(12.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.label(RichText::new("Notes & Clipboard Sync").size(14.5).strong());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.lan_note_input).hint_text("Send note to phone..."));
                if ui.button("Send").clicked() {
                    app.lan_drop_service.add_local_note(app.lan_note_input.clone());
                    app.lan_note_input.clear();
                }
            });
            for n in status.notes.iter().rev().take(10) {
                ui.label(RichText::new(format!("[{}] {}", n.sender, n.text)).size(12.5));
            }
        });
        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new(format!("Shared Files ({})", status.files.len())).size(14.5).strong());
            for f in &status.files {
                ui.horizontal(|ui| {
                    ui.label(&f.name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&f.size_label).color(p.text_muted).size(11.5));
                    });
                });
            }
            if status.files.is_empty() {
                ui.label(RichText::new("No files received yet.").color(p.text_muted).size(12.0));
            }
        });
    });
}

fn render_phone_link(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Microsoft Phone Link").size(16.0).strong());
        ui.label(
            RichText::new("Sync SMS, calls, photos, and notifications on Windows 10/11 via Link to Windows.")
                .color(p.text_secondary),
        );
        ui.add_space(6.0);
        if accent_button(ui, p, "Launch Phone Link").clicked() {
            if let Err(e) = PhoneHubService::launch_phone_link() {
                app.toast(e);
            }
        }
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            cols[0].vertical_centered(|ui| {
                ui.label(RichText::new("Link to Windows (Android)").strong());
                draw_qr_code(ui, PHONE_LINK_ANDROID_URL, 160.0);
            });
            cols[1].vertical_centered(|ui| {
                ui.label(RichText::new("Link to Windows (iOS)").strong());
                draw_qr_code(ui, PHONE_LINK_IOS_URL, 160.0);
            });
        });
    });
}
