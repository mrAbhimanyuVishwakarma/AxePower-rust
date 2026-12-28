use crate::models::{BatteryCapacitySample, BatteryHistoryPoint, PowerStatusInfo};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const MAX_HISTORY_POINTS: usize = 2880; // 24h at 30s resolution

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedBatteryStore {
    points: Vec<BatteryHistoryPoint>,
    capacities: Vec<BatteryCapacitySample>,
}

#[derive(Clone)]
pub struct BatteryService {
    history_path: Option<PathBuf>,
    state: Arc<Mutex<BatteryInner>>,
}

struct BatteryInner {
    points: VecDeque<BatteryHistoryPoint>,
    capacities: Vec<BatteryCapacitySample>,
    latest: PowerStatusInfo,
}

impl BatteryService {
    pub fn in_memory() -> Self {
        let latest = Self::read_os_status();
        Self {
            history_path: None,
            state: Arc::new(Mutex::new(BatteryInner {
                points: VecDeque::new(),
                capacities: Vec::new(),
                latest,
            })),
        }
    }

    pub fn with_history_file(path: PathBuf) -> Self {
        let store: PersistedBatteryStore = if path.is_file() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            PersistedBatteryStore::default()
        };
        let cutoff = Utc::now() - Duration::hours(24);
        let points: VecDeque<BatteryHistoryPoint> = store
            .points
            .into_iter()
            .filter(|p| p.timestamp >= cutoff)
            .collect();
        let latest = Self::read_os_status();
        Self {
            history_path: Some(path),
            state: Arc::new(Mutex::new(BatteryInner {
                points,
                capacities: store.capacities,
                latest,
            })),
        }
    }

    pub fn refresh(&self) -> PowerStatusInfo {
        let info = Self::read_os_status();
        let now = Utc::now();
        let cutoff = now - Duration::hours(24);
        if let Ok(mut g) = self.state.lock() {
            g.latest = info.clone();
            let should_push = g
                .points
                .back()
                .map(|last| (now - last.timestamp).num_seconds() >= 15 || last.percentage != info.battery_percentage || last.is_plugged_in != info.is_plugged_in)
                .unwrap_or(true);
            if should_push {
                g.points.push_back(BatteryHistoryPoint {
                    timestamp: now,
                    percentage: info.battery_percentage,
                    is_plugged_in: info.is_plugged_in,
                    is_charging: info.is_charging,
                    power_watts: info.power_watts,
                });
                while g.points.len() > MAX_HISTORY_POINTS
                    || g.points.front().map(|p| p.timestamp < cutoff).unwrap_or(false)
                {
                    g.points.pop_front();
                }
                if let (Some(d), Some(f)) = (info.design_capacity_mwh, info.full_charge_capacity_mwh)
                {
                    let add_cap = g
                        .capacities
                        .last()
                        .map(|c| (now - c.timestamp).num_hours() >= 6)
                        .unwrap_or(true);
                    if add_cap {
                        g.capacities.push(BatteryCapacitySample {
                            timestamp: now,
                            design_mwh: d,
                            full_charge_mwh: f,
                            cycle_count: info.cycle_count.parse().ok(),
                        });
                    }
                }
                if let Some(ref path) = self.history_path {
                    let _ = path.parent().map(fs::create_dir_all);
                    let store = PersistedBatteryStore {
                        points: g.points.iter().cloned().collect(),
                        capacities: g.capacities.clone(),
                    };
                    if let Ok(json) = serde_json::to_string(&store) {
                        let _ = fs::write(path, json);
                    }
                }
            }
        }
        info
    }

    pub fn latest(&self) -> PowerStatusInfo {
        self.state.lock().map(|g| g.latest.clone()).unwrap_or_default()
    }

    pub fn history_since_hours(&self, hours: i64) -> Vec<BatteryHistoryPoint> {
        let cutoff = Utc::now() - Duration::hours(hours);
        self.state
            .lock()
            .map(|g| {
                g.points
                    .iter()
                    .filter(|p| p.timestamp >= cutoff)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn capacity_history(&self) -> Vec<BatteryCapacitySample> {
        self.state
            .lock()
            .map(|g| g.capacities.clone())
            .unwrap_or_default()
    }

    pub fn read_os_status() -> PowerStatusInfo {
        #[cfg(windows)]
        {
            Self::read_windows_status()
        }
        #[cfg(target_os = "linux")]
        {
            Self::read_linux_status()
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            PowerStatusInfo::default()
        }
    }

    #[cfg(windows)]
    fn read_windows_status() -> PowerStatusInfo {
        use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut sps = SYSTEM_POWER_STATUS {
            ACLineStatus: 1,
            BatteryFlag: 128,
            BatteryLifePercent: 255,
            SystemStatusFlag: 0,
            BatteryLifeTime: u32::MAX,
            BatteryFullLifeTime: u32::MAX,
        };
        let ok = unsafe { GetSystemPowerStatus(&mut sps) };
        if ok == 0 {
            return PowerStatusInfo::default();
        }
        let has_battery = sps.BatteryFlag != 128 && sps.BatteryFlag != 255 && sps.BatteryLifePercent <= 100;
        let is_plugged_in = sps.ACLineStatus == 1;
        let is_charging = (sps.BatteryFlag & 8) != 0;
        let pct = if has_battery { sps.BatteryLifePercent as i32 } else { 100 };
        let eta = if is_plugged_in && !is_charging {
            "Plugged in".to_string()
        } else if sps.BatteryLifeTime != u32::MAX && sps.BatteryLifeTime > 0 {
            let h = sps.BatteryLifeTime / 3600;
            let m = (sps.BatteryLifeTime % 3600) / 60;
            format!("{h}h {m:02}m remaining")
        } else if is_charging {
            "Charging".to_string()
        } else {
            "Calculating...".to_string()
        };
        PowerStatusInfo {
            is_plugged_in,
            battery_percentage: pct,
            has_battery,
            is_charging,
            health_status: if has_battery { "Good".to_string() } else { "AC Only".to_string() },
            health_percentage: if has_battery { "100%".to_string() } else { "N/A".to_string() },
            estimated_time_remaining: eta,
            ..PowerStatusInfo::default()
        }
    }

    #[cfg(target_os = "linux")]
    fn read_linux_status() -> PowerStatusInfo {
        let base = std::path::Path::new("/sys/class/power_supply");
        let read_trim = |p: &std::path::Path| -> Option<String> {
            fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        };
        let mut is_plugged_in = true;
        let mut info = PowerStatusInfo::default();

        if let Ok(entries) = fs::read_dir(base) {
            for entry in entries.flatten() {
                let p = entry.path();
                let kind = read_trim(&p.join("type")).unwrap_or_default();
                if kind == "Mains" || kind == "USB" {
                    if let Some(online) = read_trim(&p.join("online")) {
                        is_plugged_in = online == "1";
                    }
                } else if kind == "Battery" && !info.has_battery {
                    info.has_battery = true;
                    if let Some(cap) = read_trim(&p.join("capacity")).and_then(|s| s.parse::<i32>().ok()) {
                        info.battery_percentage = cap.clamp(0, 100);
                    }
                    let status = read_trim(&p.join("status")).unwrap_or_default();
                    info.is_charging = status.eq_ignore_ascii_case("Charging");
                    if status.eq_ignore_ascii_case("Discharging") {
                        is_plugged_in = false;
                    }
                    if let Some(tech) = read_trim(&p.join("technology")) {
                        info.chemistry = tech;
                    }
                    if let Some(mfg) = read_trim(&p.join("manufacturer")) {
                        info.manufacturer = mfg;
                    }
                    if let Some(serial) = read_trim(&p.join("serial_number")) {
                        info.serial_number = serial;
                    }
                    if let Some(cycles) = read_trim(&p.join("cycle_count")) {
                        info.cycle_count = cycles;
                    }
                    if let Some(volt_uv) = read_trim(&p.join("voltage_now")).and_then(|s| s.parse::<f64>().ok()) {
                        info.voltage = format!("{:.2} V", volt_uv / 1_000_000.0);
                    }
                    if let Some(pow_uw) = read_trim(&p.join("power_now")).and_then(|s| s.parse::<f64>().ok()) {
                        let w = pow_uw / 1_000_000.0;
                        info.power_watts = w;
                        info.current_power_usage = format!("{w:.1} W");
                    } else if let (Some(curr_ua), Some(volt_uv)) = (
                        read_trim(&p.join("current_now")).and_then(|s| s.parse::<f64>().ok()),
                        read_trim(&p.join("voltage_now")).and_then(|s| s.parse::<f64>().ok()),
                    ) {
                        let w = (curr_ua * volt_uv) / 1e12;
                        info.power_watts = w;
                        info.current_power_usage = format!("{w:.1} W");
                    }
                    if let Some(temp_t) = read_trim(&p.join("temp")).and_then(|s| s.parse::<f64>().ok()) {
                        info.temperature_c = Some(temp_t / 10.0);
                    }
                    let full_uwh = read_trim(&p.join("energy_full")).and_then(|s| s.parse::<u64>().ok());
                    let design_uwh = read_trim(&p.join("energy_full_design")).and_then(|s| s.parse::<u64>().ok());
                    if let (Some(f), Some(d)) = (full_uwh, design_uwh) {
                        let f_mwh = f / 1000;
                        let d_mwh = d / 1000;
                        info.full_charge_capacity_mwh = Some(f_mwh);
                        info.design_capacity_mwh = Some(d_mwh);
                        info.full_charge_capacity = format!("{:.1} Wh", f_mwh as f64 / 1000.0);
                        info.design_capacity = format!("{:.1} Wh", d_mwh as f64 / 1000.0);
                        if d_mwh > 0 {
                            let pct = ((f_mwh as f64 / d_mwh as f64) * 100.0).min(100.0);
                            info.health_percentage = format!("{pct:.1}%");
                            info.health_status = if pct >= 85.0 {
                                "Excellent".to_string()
                            } else if pct >= 70.0 {
                                "Good".to_string()
                            } else {
                                "Degraded".to_string()
                            };
                        }
                    }
                    if let (Some(now_uwh), Some(pow_uw)) = (
                        read_trim(&p.join("energy_now")).and_then(|s| s.parse::<f64>().ok()),
                        read_trim(&p.join("power_now")).and_then(|s| s.parse::<f64>().ok()),
                    ) {
                        if pow_uw > 100_000.0 {
                            let hours = if info.is_charging {
                                full_uwh
                                    .map(|f| (f as f64 - now_uwh).max(0.0) / pow_uw)
                                    .unwrap_or(0.0)
                            } else {
                                now_uwh / pow_uw
                            };
                            let total_mins = (hours * 60.0) as u64;
                            info.estimated_time_remaining = if total_mins > 0 {
                                format!("{}h {:02}m {}", total_mins / 60, total_mins % 60, if info.is_charging { "to full" } else { "remaining" })
                            } else {
                                "Full".to_string()
                            };
                        }
                    }
                }
            }
        }
        info.is_plugged_in = is_plugged_in;
        if !info.has_battery {
            info.estimated_time_remaining = "AC Power (no battery detected)".to_string();
        }
        info
    }
}
