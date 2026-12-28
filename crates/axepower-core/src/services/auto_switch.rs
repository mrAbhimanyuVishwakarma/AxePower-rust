use crate::models::{AppSettings, PowerMode, PowerStatusInfo};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct SwitchDecision {
    pub target_mode: PowerMode,
    pub target_refresh_hz: Option<u32>,
    pub reason: String,
}

/// Evaluates Auto Switch rules with hysteresis delay matching AxePower's AutoSwitchService.
pub struct AutoSwitchService {
    pending_mode: Option<PowerMode>,
    pending_since: Option<DateTime<Utc>>,
}

impl AutoSwitchService {
    pub fn new() -> Self {
        Self {
            pending_mode: None,
            pending_since: None,
        }
    }

    pub fn evaluate_desired(
        settings: &AppSettings,
        power: &PowerStatusInfo,
        running_processes: &[String],
    ) -> SwitchDecision {
        // 1. Per-app rule override takes highest precedence when enabled.
        if settings.app_rules_enabled {
            for rule in &settings.app_rules {
                let needle = rule
                    .executable_name
                    .trim()
                    .trim_end_matches(".exe")
                    .to_ascii_lowercase();
                if !needle.is_empty()
                    && running_processes.iter().any(|p| {
                        p.trim_end_matches(".exe")
                            .eq_ignore_ascii_case(&needle)
                    })
                {
                    return SwitchDecision {
                        target_mode: rule.target_mode,
                        target_refresh_hz: if power.is_plugged_in {
                            settings.ac_refresh_rate
                        } else {
                            settings.dc_refresh_rate
                        },
                        reason: format!("App rule matched: {}", rule.executable_name),
                    };
                }
            }
        }

        // 2. Low battery rule on DC power.
        if !power.is_plugged_in
            && power.has_battery
            && settings.low_battery_rule_enabled
            && power.battery_percentage <= settings.low_battery_threshold_percent
        {
            return SwitchDecision {
                target_mode: settings.low_battery_mode,
                target_refresh_hz: settings.dc_refresh_rate,
                reason: format!(
                    "Battery at {}% (≤ {}% threshold)",
                    power.battery_percentage, settings.low_battery_threshold_percent
                ),
            };
        }

        // 3. AC vs DC power rule.
        if power.is_plugged_in {
            SwitchDecision {
                target_mode: settings.plugged_in_mode,
                target_refresh_hz: settings.ac_refresh_rate,
                reason: "Plugged in (AC power)".to_string(),
            }
        } else {
            SwitchDecision {
                target_mode: settings.unplugged_mode,
                target_refresh_hz: settings.dc_refresh_rate,
                reason: "On battery (DC power)".to_string(),
            }
        }
    }

    /// Returns Some(SwitchDecision) once the desired mode has remained stable past switch_delay_seconds.
    pub fn tick(
        &mut self,
        settings: &AppSettings,
        power: &PowerStatusInfo,
        current_mode: PowerMode,
        running_processes: &[String],
        now: DateTime<Utc>,
    ) -> Option<SwitchDecision> {
        if !settings.auto_switch_enabled {
            self.pending_mode = None;
            self.pending_since = None;
            return None;
        }
        let decision = Self::evaluate_desired(settings, power, running_processes);
        if decision.target_mode == current_mode {
            self.pending_mode = None;
            self.pending_since = None;
            return None;
        }

        if settings.switch_delay_seconds == 0 {
            self.pending_mode = None;
            self.pending_since = None;
            return Some(decision);
        }

        if self.pending_mode != Some(decision.target_mode) {
            self.pending_mode = Some(decision.target_mode);
            self.pending_since = Some(now);
            return None;
        }

        if let Some(since) = self.pending_since {
            if (now - since).num_seconds() >= settings.switch_delay_seconds as i64 {
                self.pending_mode = None;
                self.pending_since = None;
                return Some(decision);
            }
        }
        None
    }
}

impl Default for AutoSwitchService {
    fn default() -> Self {
        Self::new()
    }
}
