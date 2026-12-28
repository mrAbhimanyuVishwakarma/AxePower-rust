use crate::app::{AxePowerApp, ToolsTab};
use crate::theme::{accent_button, badge_pill, card_frame, section_heading, SkinPalette};
use axepower_core::models::{
    PowerMode, PowerTimerAction, Routine, RoutineAction, RoutineActionKind, RoutineCondition,
    RoutineConditionKind, RoutineMatch,
};
use axepower_core::services::processes::open_url_safe;
use axepower_core::services::tools::default_tools;
use egui::{RichText, Ui};

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "Tools, Power Timer & Routines",
        "Trusted hardware utilities, countdown sleep/shutdown timer, and automated if-then routines.",
    );

    ui.horizontal(|ui| {
        for (tab, lbl) in [
            (ToolsTab::Utilities, "🛠 Utilities"),
            (ToolsTab::Timer, "⏱ Power Timer"),
            (ToolsTab::Routines, "⚡ Routines"),
        ] {
            if ui.selectable_label(app.tools_tab == tab, lbl).clicked() {
                app.tools_tab = tab;
            }
        }
    });
    ui.add_space(10.0);

    match app.tools_tab {
        ToolsTab::Utilities => {
            ui.horizontal_wrapped(|ui| {
                for tool in default_tools() {
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(270.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&tool.name).strong().size(14.5));
                            badge_pill(
                                ui,
                                if tool.installed { "Available" } else { "Not Installed" },
                                if tool.installed { p.success } else { p.text_muted },
                                32,
                            );
                        });
                        ui.label(RichText::new(&tool.category).size(11.0).color(p.accent));
                        ui.label(RichText::new(&tool.description).size(12.0).color(p.text_secondary));
                        ui.add_space(4.0);
                        if ui.button("Official Website").clicked() {
                            let _ = open_url_safe(&tool.download_url);
                        }
                    });
                }
            });
        }
        ToolsTab::Timer => {
            let st = app.power_timer.state();
            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new("Automated Power Timer").size(16.0).strong());
                if st.active {
                    let mins = st.remaining_seconds / 60;
                    let secs = st.remaining_seconds % 60;
                    ui.label(
                        RichText::new(format!("{mins:02}:{secs:02}"))
                            .size(46.0)
                            .strong()
                            .color(if st.remaining_seconds <= 60 { p.warning } else { p.accent }),
                    );
                    ui.label(format!(
                        "Action: {}{}",
                        st.action.display_name(),
                        if st.paused { " (PAUSED)" } else { "" }
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(if st.paused { "Resume" } else { "Pause" }).clicked() {
                            app.power_timer.pause_toggle();
                        }
                        if ui.button("Cancel Timer").clicked() {
                            app.power_timer.cancel();
                        }
                    });
                } else {
                    egui::Grid::new("timer_setup").num_columns(2).spacing([20.0, 10.0]).show(ui, |ui| {
                        ui.label("Action:");
                        egui::ComboBox::from_id_salt("timer_act")
                            .selected_text(app.timer_action.display_name())
                            .show_ui(ui, |ui| {
                                for a in PowerTimerAction::ALL {
                                    ui.selectable_value(&mut app.timer_action, a, a.display_name());
                                }
                            });
                        ui.end_row();
                        ui.label("Delay (minutes):");
                        ui.add(egui::Slider::new(&mut app.timer_minutes, 1..=240).suffix(" min"));
                        ui.end_row();
                    });
                    ui.add_space(8.0);
                    if accent_button(ui, p, "Start Power Timer").clicked() {
                        app.power_timer.start(app.timer_action, app.timer_minutes);
                        app.toast(format!("Timer started: {} in {} min.", app.timer_action.display_name(), app.timer_minutes));
                    }
                }
            });
        }
        ToolsTab::Routines => {
            let mut changed = false;
            card_frame(p).show(ui, |ui| {
                ui.label(RichText::new("Create Routine").size(15.0).strong());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_routine_name)
                            .hint_text("Routine name (e.g. Night Quiet)")
                            .desired_width(200.0),
                    );
                    egui::ComboBox::from_id_salt("rt_cond")
                        .selected_text(app.new_routine_cond.display_name())
                        .show_ui(ui, |ui| {
                            for k in [
                                RoutineConditionKind::OnBattery,
                                RoutineConditionKind::PluggedIn,
                                RoutineConditionKind::BatteryAtOrBelow,
                                RoutineConditionKind::TimeBetween,
                                RoutineConditionKind::AppRunning,
                            ] {
                                ui.selectable_value(&mut app.new_routine_cond, k, k.display_name());
                            }
                        });
                    egui::ComboBox::from_id_salt("rt_act_mode")
                        .selected_text(app.new_routine_mode.display_name())
                        .show_ui(ui, |ui| {
                            for m in PowerMode::ALL {
                                ui.selectable_value(&mut app.new_routine_mode, m, m.display_name());
                            }
                        });
                    if accent_button(ui, p, "+ Add").clicked() && !app.new_routine_name.trim().is_empty() {
                        let r = Routine {
                            name: app.new_routine_name.trim().to_string(),
                            enabled: true,
                            match_mode: RoutineMatch::All,
                            conditions: vec![RoutineCondition {
                                kind: app.new_routine_cond,
                                percent: 30,
                                from: "23:00".into(),
                                to: "07:00".into(),
                                app: "blender".into(),
                            }],
                            actions: vec![RoutineAction {
                                kind: RoutineActionKind::SetPowerMode,
                                mode: app.new_routine_mode,
                                ..Default::default()
                            }],
                            undo_when_it_ends: true,
                            ..Default::default()
                        };
                        app.settings.routines.push(r);
                        app.new_routine_name.clear();
                        changed = true;
                    }
                });
            });

            ui.add_space(10.0);
            let mut del_idx = None;
            for (i, r) in app.settings.routines.iter_mut().enumerate() {
                card_frame(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut r.enabled, RichText::new(&r.name).strong()).changed() {
                            changed = true;
                        }
                        if app.routine_engine.is_active(&r.id) {
                            badge_pill(ui, "ACTIVE", p.success, 34);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Delete").clicked() {
                                del_idx = Some(i);
                            }
                        });
                    });
                    ui.label(RichText::new(r.summary()).size(12.0).color(p.text_secondary));
                });
                ui.add_space(6.0);
            }
            if let Some(i) = del_idx {
                app.settings.routines.remove(i);
                changed = true;
            }
            if app.settings.routines.is_empty() {
                ui.label(RichText::new("No routines configured yet.").color(p.text_muted));
            }
            if changed {
                app.save_settings();
            }
        }
    }
}
