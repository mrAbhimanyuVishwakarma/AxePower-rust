use crate::models::{PowerMode, PowerTimerAction};
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoutineMatch {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoutineConditionKind {
    #[default]
    OnBattery,
    PluggedIn,
    BatteryAtOrBelow,
    TimeBetween,
    AppRunning,
}

impl RoutineConditionKind {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::OnBattery => "On battery",
            Self::PluggedIn => "Plugged in",
            Self::BatteryAtOrBelow => "Battery at or below %",
            Self::TimeBetween => "Time between",
            Self::AppRunning => "App is running",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineCondition {
    pub kind: RoutineConditionKind,
    #[serde(default = "default_battery_percent")]
    pub percent: i32,
    #[serde(default = "default_from_time")]
    pub from: String,
    #[serde(default = "default_to_time")]
    pub to: String,
    #[serde(default)]
    pub app: String,
}

fn default_battery_percent() -> i32 {
    30
}
fn default_from_time() -> String {
    "23:00".to_string()
}
fn default_to_time() -> String {
    "07:00".to_string()
}

impl Default for RoutineCondition {
    fn default() -> Self {
        Self {
            kind: RoutineConditionKind::OnBattery,
            percent: 30,
            from: default_from_time(),
            to: default_to_time(),
            app: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoutineActionKind {
    #[default]
    SetPowerMode,
    CloseApps,
    OpenApp,
    StartPowerTimer,
    ShowNotification,
}

impl RoutineActionKind {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::SetPowerMode => "Set power mode",
            Self::CloseApps => "Close apps",
            Self::OpenApp => "Open app or URL",
            Self::StartPowerTimer => "Start power timer",
            Self::ShowNotification => "Show notification",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutineAction {
    pub kind: RoutineActionKind,
    #[serde(default)]
    pub mode: PowerMode,
    #[serde(default)]
    pub apps: Vec<String>,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub timer_action: PowerTimerAction,
    #[serde(default = "default_minutes")]
    pub minutes: i32,
    #[serde(default)]
    pub message: String,
}

fn default_minutes() -> i32 {
    10
}

impl Default for RoutineAction {
    fn default() -> Self {
        Self {
            kind: RoutineActionKind::SetPowerMode,
            mode: PowerMode::Eco,
            apps: Vec::new(),
            target: String::new(),
            timer_action: PowerTimerAction::Sleep,
            minutes: 10,
            message: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Routine {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_icon")]
    pub icon: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub match_mode: RoutineMatch,
    #[serde(default)]
    pub conditions: Vec<RoutineCondition>,
    #[serde(default)]
    pub actions: Vec<RoutineAction>,
    #[serde(default = "default_true")]
    pub undo_when_it_ends: bool,
}

fn default_icon() -> String {
    "⚡".to_string()
}
fn default_true() -> bool {
    true
}

impl Default for Routine {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            icon: default_icon(),
            enabled: true,
            match_mode: RoutineMatch::All,
            conditions: Vec::new(),
            actions: Vec::new(),
            undo_when_it_ends: true,
        }
    }
}

impl Routine {
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.name.trim().is_empty() {
            out.push("Give the routine a name.".to_string());
        }
        if self.conditions.is_empty() {
            out.push("Add at least one \"If\".".to_string());
        }
        if self.actions.is_empty() {
            out.push("Add at least one \"Then\".".to_string());
        }
        for c in &self.conditions {
            match c.kind {
                RoutineConditionKind::TimeBetween => {
                    if parse_routine_time(&c.from).is_none() || parse_routine_time(&c.to).is_none()
                    {
                        out.push("Write times as hours and minutes, like 23:00.".to_string());
                    }
                }
                RoutineConditionKind::AppRunning => {
                    if c.app.trim().is_empty() {
                        out.push("Pick the app to watch for.".to_string());
                    }
                }
                RoutineConditionKind::BatteryAtOrBelow => {
                    if !(1..=100).contains(&c.percent) {
                        out.push("Battery level must be between 1 and 100 %.".to_string());
                    }
                }
                _ => {}
            }
        }
        for a in &self.actions {
            match a.kind {
                RoutineActionKind::CloseApps => {
                    if !a.apps.iter().any(|n| !n.trim().is_empty()) {
                        out.push("List the apps to close.".to_string());
                    }
                }
                RoutineActionKind::OpenApp => {
                    if a.target.trim().is_empty() {
                        out.push("Pick the app, file or website to open.".to_string());
                    }
                }
                RoutineActionKind::StartPowerTimer => {
                    if !(1..=24 * 60).contains(&a.minutes) {
                        out.push("The timer must be 1 minute to 24 hours.".to_string());
                    }
                }
                RoutineActionKind::ShowNotification => {
                    if a.message.trim().is_empty() {
                        out.push("Write the notification's text.".to_string());
                    }
                }
                _ => {}
            }
        }
        out.sort();
        out.dedup();
        out
    }

    pub fn summary(&self) -> String {
        let ifs: Vec<String> = self
            .conditions
            .iter()
            .map(|c| match c.kind {
                RoutineConditionKind::OnBattery => "on battery".to_string(),
                RoutineConditionKind::PluggedIn => "plugged in".to_string(),
                RoutineConditionKind::BatteryAtOrBelow => format!("battery ≤ {}%", c.percent),
                RoutineConditionKind::TimeBetween => format!("{}–{}", c.from, c.to),
                RoutineConditionKind::AppRunning => format!("{} running", c.app),
            })
            .collect();
        let thens: Vec<String> = self
            .actions
            .iter()
            .map(|a| match a.kind {
                RoutineActionKind::SetPowerMode => format!("set {}", a.mode.display_name()),
                RoutineActionKind::CloseApps => format!("close {}", a.apps.join(", ")),
                RoutineActionKind::OpenApp => format!("open {}", a.target),
                RoutineActionKind::StartPowerTimer => {
                    format!("{} in {}m", a.timer_action.display_name(), a.minutes)
                }
                RoutineActionKind::ShowNotification => format!("notify \"{}\"", a.message),
            })
            .collect();
        let joiner = match self.match_mode {
            RoutineMatch::All => " and ",
            RoutineMatch::Any => " or ",
        };
        format!("If {} -> {}", ifs.join(joiner), thens.join(", "))
    }
}

pub fn parse_routine_time(text: &str) -> Option<NaiveTime> {
    let trimmed = text.trim();
    NaiveTime::parse_from_str(trimmed, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(trimmed, "%-H:%M"))
        .ok()
}
