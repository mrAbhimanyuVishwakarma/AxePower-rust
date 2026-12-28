use crate::app::AxePowerApp;
use crate::theme::{badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::trust::TrustInventory;
use egui::{RichText, Ui};

pub fn render(_app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Trust & Permissions",
        "Plain-English disclosure of every network connection, local port, stored file, and privacy guarantee.",
    );

    let inv = TrustInventory::canonical();
    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            badge_pill(ui, "No Ads", p.success, 36);
            badge_pill(ui, "No Telemetry", p.success, 36);
            badge_pill(ui, "MIT Open Source", p.accent, 36);
            badge_pill(ui, "Pure Rust Core", p.smart, 36);
        });
        ui.add_space(6.0);
        for g in &inv.guarantees {
            ui.horizontal(|ui| {
                crate::theme::draw_vec_icon(ui, crate::theme::VecIcon::Check, 12.0, p.success);
                ui.label(RichText::new(g).size(12.5));
            });
        }
    });

    ui.add_space(10.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Optional Network Connections").size(15.0).strong());
        for c in &inv.network_connections {
            ui.separator();
            ui.label(RichText::new(&c.endpoint).monospace().size(12.0).color(p.accent));
            ui.label(RichText::new(format!("Trigger: {}", c.trigger)).size(12.0).color(p.text_secondary));
            ui.label(RichText::new(format!("Data sent: {}", c.data_sent)).size(12.0).color(p.text_muted));
        }
    });

    ui.add_space(10.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Local Network Listeners").size(15.0).strong());
        for l in &inv.local_listeners {
            ui.label(RichText::new(&l.name).strong());
            ui.label(RichText::new(format!("Bind: {}  •  Auth: {}", l.default_bind, l.auth_model)).size(12.0).color(p.text_secondary));
            ui.label(RichText::new(&l.when_active).size(12.0).color(p.text_muted));
        }
    });

    ui.add_space(10.0);
    card_frame(p).show(ui, |ui| {
        ui.label(RichText::new("Files Kept on Disk").size(15.0).strong());
        for f in &inv.stored_files {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&f.file).monospace().size(12.0).strong());
                ui.label(RichText::new("—").color(p.text_muted));
                ui.label(RichText::new(&f.purpose).size(12.0).color(p.text_secondary));
            });
        }
    });
}
