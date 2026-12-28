use crate::app::AxePowerApp;
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::debloat::{debloat_tools, launch_debloat_tool};
use axepower_core::services::operations::confirmation_for;
use axepower_core::services::processes::open_url_safe;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Debloat Hub",
        "Guarded launchers for trusted third-party Windows cleanup scripts. AxePower always shows the exact command and asks for confirmation first.",
    );

    for tool in debloat_tools() {
        card_frame(p).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&tool.name).size(17.0).strong());
                badge_pill(ui, &format!("by {}", tool.author), p.accent, 30);
                if tool.windows_only {
                    badge_pill(ui, "Windows 10/11", p.warning, 30);
                }
            });
            ui.label(RichText::new(&tool.description).color(p.text_secondary));
            ui.add_space(4.0);
            ui.label(RichText::new(format!("! {}", tool.risk_note)).size(12.0).color(p.warning));
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(p.sidebar)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.label(RichText::new(&tool.command_preview).monospace().size(11.5));
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if accent_button(ui, p, &format!("Review & Launch {}", tool.name)).clicked() {
                    let confirm = confirmation_for(&tool.id);
                    app.pending_confirmation = Some((confirm, tool.id.clone()));
                }
                if ui.button("Open GitHub Repo").clicked() {
                    let _ = open_url_safe(&tool.homepage_url);
                }
            });
        });
        ui.add_space(10.0);
    }

    if let Some(id) = app.confirmed_action.take() {
        if let Some(tool) = debloat_tools().into_iter().find(|t| t.id == id) {
            let res = launch_debloat_tool(&tool);
            app.toast(if res.succeeded { res.stdout } else { res.stderr });
        }
    }
}
