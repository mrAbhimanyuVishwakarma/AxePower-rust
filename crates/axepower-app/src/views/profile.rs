use crate::app::AxePowerApp;
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::services::accounts::{initials_for, validate_username};
use axepower_core::services::processes::open_url_safe;
use axepower_core::services::trust::BuildInfo;
use egui::{RichText, Ui, Vec2};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    let info = BuildInfo::current();
    section_heading(
        ui,
        p,
        "Profile & About AxePower",
        "Optional local profile, version details, open-source credits, and release notes.",
    );

    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = app.textures.get("logo") {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(48.0)));
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{} v{}", info.app_name, info.version)).size(20.0).strong());
                    ui.label(RichText::new(&info.engine).size(12.0).color(p.accent));
                });
            });
            ui.separator();
            egui::Grid::new("about_grid").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                ui.label("Platform:"); ui.label(format!("{} ({})", info.platform, info.arch)); ui.end_row();
                ui.label("License:"); ui.label(&info.license); ui.end_row();
                ui.label("Settings path:"); ui.label(app.paths.settings_file.display().to_string()); ui.end_row();
                ui.label("Skins loaded:"); ui.label(format!("{}", app.skin_catalog.all().len())); ui.end_row();
            });
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if accent_button(ui, p, "Check for Updates").clicked() {
                    app.check_updates_async();
                }
                if ui.button("Rust Repo").clicked() {
                    let _ = open_url_safe(&info.source_repo);
                }
                if ui.button("Original AxePower").clicked() {
                    let _ = open_url_safe(&info.upstream_repo);
                }
                if ui.button("Help Center").clicked() {
                    let _ = open_url_safe(&info.help_url);
                }
            });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new("Optional Local Profile").size(16.0).strong());
            ui.label(
                RichText::new("Accounts are 100% optional. Without one, nothing about you ever leaves this device.")
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.add_space(8.0);
            ui.label("Display username:");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut app.profile_username_input).hint_text("e.g. abhi_dev"));
                if accent_button(ui, p, "Validate").clicked() {
                    match validate_username(&app.profile_username_input) {
                        Ok(valid) => {
                            app.profile_initials = initials_for(&valid);
                            app.profile_display = valid.clone();
                            app.toast(format!("Profile set to '{valid}'."));
                        }
                        Err(e) => app.toast(e),
                    }
                }
            });
            ui.add_space(8.0);
            badge_pill(ui, &format!("Avatar initials: {}", app.profile_initials), p.accent, 34);
        });
    });
}
