use crate::app::AxePowerApp;
use crate::theme::{accent_button, card_frame, section_heading, SkinPalette};
use egui::{CornerRadius, Margin, RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Terminal & Shared Console",
        "Interactive shell and live output log for commands run by AxePower.",
    );

    card_frame(p).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Shell: {}", app.terminal_service.shell()))
                    .size(12.5)
                    .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Clear Output").clicked() {
                    app.terminal_service.clear();
                }
                for (lbl, cmd) in if cfg!(windows) {
                    vec![("Power Plans", "powercfg /list"), ("System Info", "systeminfo | findstr /B /C:\"OS\"")]
                } else {
                    vec![("Uptime", "uptime"), ("Disk", "df -h /"), ("CPU", "nproc")]
                } {
                    if ui.button(lbl).clicked() {
                        app.terminal_service.execute(cmd);
                    }
                }
            });
        });

        ui.add_space(6.0);
        egui::Frame::new()
            .fill(p.sidebar)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                let lines = app.terminal_service.lines();
                egui::ScrollArea::vertical()
                    .id_salt("terminal_output")
                    .stick_to_bottom(true)
                    .max_height(380.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for l in &lines {
                            let color = if l.starts_with('>') {
                                p.accent
                            } else if l.starts_with("[stderr]") {
                                p.error
                            } else {
                                p.text_primary
                            };
                            ui.label(RichText::new(l).monospace().size(12.0).color(color));
                        }
                    });
            });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let te = ui.add(
                egui::TextEdit::singleline(&mut app.terminal_input)
                    .hint_text("Type a command and press Enter...")
                    .desired_width((ui.available_width() - 95.0).max(150.0))
                    .font(egui::TextStyle::Monospace),
            );
            let run = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if run || accent_button(ui, p, "Run").clicked() {
                let cmd = app.terminal_input.clone();
                app.terminal_input.clear();
                app.terminal_service.execute(&cmd);
                te.request_focus();
            }
        });
    });
}
