use crate::models::PowerTimerAction;
use crate::services::processes::run_program;
use chrono::{DateTime, Duration, Utc};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct PowerTimerState {
    pub active: bool,
    pub paused: bool,
    pub action: PowerTimerAction,
    pub target_time: Option<DateTime<Utc>>,
    pub remaining_seconds: i64,
    pub warning_shown: bool,
}

impl Default for PowerTimerState {
    fn default() -> Self {
        Self {
            active: false,
            paused: false,
            action: PowerTimerAction::Sleep,
            target_time: None,
            remaining_seconds: 0,
            warning_shown: false,
        }
    }
}

#[derive(Clone)]
pub struct PowerTimerService {
    state: Arc<Mutex<PowerTimerState>>,
}

impl PowerTimerService {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(PowerTimerState::default())),
        }
    }

    pub fn start(&self, action: PowerTimerAction, minutes: u32) {
        let secs = (minutes.max(1) as i64) * 60;
        if let Ok(mut g) = self.state.lock() {
            g.active = true;
            g.paused = false;
            g.action = action;
            g.remaining_seconds = secs;
            g.target_time = Some(Utc::now() + Duration::seconds(secs));
            g.warning_shown = false;
        }
    }

    pub fn pause_toggle(&self) {
        if let Ok(mut g) = self.state.lock() {
            if !g.active {
                return;
            }
            if g.paused {
                g.paused = false;
                g.target_time = Some(Utc::now() + Duration::seconds(g.remaining_seconds.max(1)));
            } else {
                if let Some(t) = g.target_time {
                    g.remaining_seconds = (t - Utc::now()).num_seconds().max(0);
                }
                g.paused = true;
                g.target_time = None;
            }
        }
    }

    pub fn cancel(&self) {
        if let Ok(mut g) = self.state.lock() {
            *g = PowerTimerState::default();
        }
    }

    pub fn state(&self) -> PowerTimerState {
        self.state.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// Updates remaining seconds. Returns Some(action) when the timer reaches 0.
    pub fn tick(&self) -> (PowerTimerState, bool, Option<PowerTimerAction>) {
        let mut warn_now = false;
        let mut fire_action = None;
        let snapshot = if let Ok(mut g) = self.state.lock() {
            if g.active && !g.paused {
                if let Some(t) = g.target_time {
                    let rem = (t - Utc::now()).num_seconds().max(0);
                    g.remaining_seconds = rem;
                    if rem <= 60 && !g.warning_shown && rem > 0 {
                        g.warning_shown = true;
                        warn_now = true;
                    }
                    if rem == 0 {
                        let act = g.action;
                        *g = PowerTimerState::default();
                        fire_action = Some(act);
                    }
                }
            }
            g.clone()
        } else {
            PowerTimerState::default()
        };
        (snapshot, warn_now, fire_action)
    }

    pub fn execute_system_power_action(action: PowerTimerAction) -> Result<String, String> {
        #[cfg(windows)]
        let res = match action {
            PowerTimerAction::Sleep => run_program("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"]),
            PowerTimerAction::Hibernate => run_program("shutdown", &["/h"]),
            PowerTimerAction::Shutdown => run_program("shutdown", &["/s", "/t", "0"]),
            PowerTimerAction::Restart => run_program("shutdown", &["/r", "/t", "0"]),
            PowerTimerAction::Lock => run_program("rundll32.exe", &["user32.dll,LockWorkStation"]),
        };
        #[cfg(not(windows))]
        let res = match action {
            PowerTimerAction::Sleep => run_program("systemctl", &["suspend"]),
            PowerTimerAction::Hibernate => run_program("systemctl", &["hibernate"]),
            PowerTimerAction::Shutdown => run_program("systemctl", &["poweroff"]),
            PowerTimerAction::Restart => run_program("systemctl", &["reboot"]),
            PowerTimerAction::Lock => run_program("loginctl", &["lock-session"]),
        };
        if res.succeeded {
            Ok(format!("Executed {}", action.display_name()))
        } else {
            Err(format!("{} failed: {}", action.display_name(), res.stderr.trim()))
        }
    }
}

impl Default for PowerTimerService {
    fn default() -> Self {
        Self::new()
    }
}
