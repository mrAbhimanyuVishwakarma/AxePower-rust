use crate::models::{
    parse_routine_time, PowerMode, PowerStatusInfo, Routine, RoutineActionKind,
    RoutineCondition, RoutineConditionKind, RoutineMatch,
};
use chrono::NaiveTime;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum RoutineEvent {
    SetPowerMode { routine_id: Uuid, mode: PowerMode, reason: String },
    CloseApps { routine_id: Uuid, apps: Vec<String> },
    OpenTarget { routine_id: Uuid, target: String },
    StartTimer { routine_id: Uuid, action: crate::models::PowerTimerAction, minutes: i32 },
    Notify { routine_id: Uuid, title: String, message: String },
    RestorePowerMode { routine_id: Uuid, mode: PowerMode },
}

pub struct RoutineWorldSnapshot<'a> {
    pub power: &'a PowerStatusInfo,
    pub now_time: NaiveTime,
    pub running_apps: &'a [String],
    pub current_mode: PowerMode,
}

/// Evaluates user if-then routines with midnight wrap-around and undo-on-end state tracking.
pub struct RoutineEngine {
    active_previous_modes: HashMap<Uuid, PowerMode>,
}

impl RoutineEngine {
    pub fn new() -> Self {
        Self {
            active_previous_modes: HashMap::new(),
        }
    }

    pub fn is_active(&self, id: &Uuid) -> bool {
        self.active_previous_modes.contains_key(id)
    }

    pub fn evaluate_condition(cond: &RoutineCondition, world: &RoutineWorldSnapshot<'_>) -> bool {
        match cond.kind {
            RoutineConditionKind::OnBattery => !world.power.is_plugged_in,
            RoutineConditionKind::PluggedIn => world.power.is_plugged_in,
            RoutineConditionKind::BatteryAtOrBelow => {
                world.power.has_battery && world.power.battery_percentage <= cond.percent
            }
            RoutineConditionKind::TimeBetween => {
                let (Some(from), Some(to)) =
                    (parse_routine_time(&cond.from), parse_routine_time(&cond.to))
                else {
                    return false;
                };
                if from <= to {
                    world.now_time >= from && world.now_time <= to
                } else {
                    // Midnight wrap-around (e.g., 23:00 -> 07:00).
                    world.now_time >= from || world.now_time <= to
                }
            }
            RoutineConditionKind::AppRunning => {
                let needle = cond.app.trim().trim_end_matches(".exe").to_ascii_lowercase();
                !needle.is_empty()
                    && world
                        .running_apps
                        .iter()
                        .any(|p| p.trim_end_matches(".exe").eq_ignore_ascii_case(&needle))
            }
        }
    }

    pub fn matches(routine: &Routine, world: &RoutineWorldSnapshot<'_>) -> bool {
        if !routine.enabled || routine.conditions.is_empty() {
            return false;
        }
        match routine.match_mode {
            RoutineMatch::All => routine
                .conditions
                .iter()
                .all(|c| Self::evaluate_condition(c, world)),
            RoutineMatch::Any => routine
                .conditions
                .iter()
                .any(|c| Self::evaluate_condition(c, world)),
        }
    }

    pub fn tick(&mut self, routines: &[Routine], world: &RoutineWorldSnapshot<'_>) -> Vec<RoutineEvent> {
        let mut events = Vec::new();
        for routine in routines {
            let now_matches = Self::matches(routine, world);
            let was_active = self.active_previous_modes.contains_key(&routine.id);

            if now_matches && !was_active {
                self.active_previous_modes
                    .insert(routine.id, world.current_mode);
                for action in &routine.actions {
                    match action.kind {
                        RoutineActionKind::SetPowerMode => events.push(RoutineEvent::SetPowerMode {
                            routine_id: routine.id,
                            mode: action.mode,
                            reason: format!("Routine '{}'", routine.name),
                        }),
                        RoutineActionKind::CloseApps => events.push(RoutineEvent::CloseApps {
                            routine_id: routine.id,
                            apps: action.apps.clone(),
                        }),
                        RoutineActionKind::OpenApp => events.push(RoutineEvent::OpenTarget {
                            routine_id: routine.id,
                            target: action.target.clone(),
                        }),
                        RoutineActionKind::StartPowerTimer => events.push(RoutineEvent::StartTimer {
                            routine_id: routine.id,
                            action: action.timer_action,
                            minutes: action.minutes,
                        }),
                        RoutineActionKind::ShowNotification => events.push(RoutineEvent::Notify {
                            routine_id: routine.id,
                            title: routine.name.clone(),
                            message: action.message.clone(),
                        }),
                    }
                }
            } else if !now_matches && was_active {
                let prev = self.active_previous_modes.remove(&routine.id);
                if routine.undo_when_it_ends {
                    if let Some(prev_mode) = prev {
                        if routine
                            .actions
                            .iter()
                            .any(|a| a.kind == RoutineActionKind::SetPowerMode)
                        {
                            events.push(RoutineEvent::RestorePowerMode {
                                routine_id: routine.id,
                                mode: prev_mode,
                            });
                        }
                    }
                }
            }
        }
        events
    }
}

impl Default for RoutineEngine {
    fn default() -> Self {
        Self::new()
    }
}
