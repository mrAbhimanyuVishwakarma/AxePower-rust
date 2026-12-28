use crate::models::{CommandResult, PowerMode};
use crate::services::processes::{executable_exists, run_program};
use crate::services::LogService;
use std::sync::{Arc, Mutex};

// Exact Windows power-plan GUIDs owned by AxePower (from PowerPlanCatalog.cs).
pub const PLAN_ECO_GUID: &str = "c6e48611-9078-4644-ac4e-b1a64f82ef93";
pub const PLAN_SMART_GUID: &str = "e52a4182-aad1-4083-bc2b-a331d7960e14";
pub const PLAN_BEAST_GUID: &str = "0510a366-0a10-4105-b341-ecc5553c7cca";
pub const PLAN_GAME_GUID: &str = "073f1c31-01d8-4b9e-a1a1-c62a6f6fcccf";

pub const WIN_POWER_SAVER_GUID: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";
pub const WIN_BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const WIN_HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const WIN_ULTIMATE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

// powercfg subgroup & setting GUIDs.
pub const SUB_PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
pub const PROC_THROTTLE_MIN: &str = "893dee8e-2bef-41e0-89c6-b55d0929964c";
pub const PROC_THROTTLE_MAX: &str = "bc5038f7-23e0-4960-96da-33abaf5935ec";
pub const PERF_BOOST_MODE: &str = "be337238-0d82-4146-a960-4f3749d470c7";
pub const PERF_ENERGY_PREF: &str = "36687f9e-e3a5-4dbf-b1dc-15eb381c6863";
pub const SUB_PCI_EXPRESS: &str = "501a4d13-42af-4429-9fd1-a8218c268e20";
pub const PCIE_ASPM: &str = "ee12f906-d277-404b-b6da-e5fa1a576df5";
pub const SUB_ENERGY_SAVER: &str = "de830923-a562-41af-a086-e3a2c6bad2da";
pub const ENERGY_SAVER_THRESHOLD: &str = "e69653ca-cf7f-4f05-aa73-cb833fa90ad4";

#[derive(Debug, Clone)]
pub struct PlanSetting {
    pub subgroup: &'static str,
    pub setting: &'static str,
    pub ac: u32,
    pub dc: u32,
    pub label: &'static str,
}

#[derive(Debug, Clone)]
pub struct AxePowerPlan {
    pub mode: PowerMode,
    pub guid: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub source_guids: &'static [&'static str],
    pub settings: &'static [PlanSetting],
    pub linux_profile: &'static str,
    pub linux_governor: &'static str,
}

const ECO_SETTINGS: &[PlanSetting] = &[
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PROC_THROTTLE_MIN, ac: 5, dc: 5, label: "CPU minimum 5%" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PROC_THROTTLE_MAX, ac: 70, dc: 70, label: "CPU maximum 70%" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PERF_BOOST_MODE, ac: 0, dc: 0, label: "Turbo off" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PERF_ENERGY_PREF, ac: 80, dc: 80, label: "Favour efficiency" },
    PlanSetting { subgroup: SUB_PCI_EXPRESS, setting: PCIE_ASPM, ac: 2, dc: 2, label: "PCIe link power saving" },
    PlanSetting { subgroup: SUB_ENERGY_SAVER, setting: ENERGY_SAVER_THRESHOLD, ac: 100, dc: 100, label: "Energy Saver on battery" },
];

const PERF_SETTINGS: &[PlanSetting] = &[
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PROC_THROTTLE_MIN, ac: 100, dc: 100, label: "CPU minimum 100%" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PROC_THROTTLE_MAX, ac: 100, dc: 100, label: "CPU maximum 100%" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PERF_BOOST_MODE, ac: 2, dc: 2, label: "Aggressive turbo" },
    PlanSetting { subgroup: SUB_PROCESSOR, setting: PERF_ENERGY_PREF, ac: 0, dc: 0, label: "Favour performance" },
    PlanSetting { subgroup: SUB_PCI_EXPRESS, setting: PCIE_ASPM, ac: 0, dc: 0, label: "PCIe link power saving off" },
    PlanSetting { subgroup: SUB_ENERGY_SAVER, setting: ENERGY_SAVER_THRESHOLD, ac: 0, dc: 0, label: "Energy Saver never" },
];

pub struct PowerPlanCatalog;

impl PowerPlanCatalog {
    pub const ALL: [AxePowerPlan; 4] = [
        AxePowerPlan {
            mode: PowerMode::Eco,
            guid: PLAN_ECO_GUID,
            name: "Eco",
            description: "AxePower Eco: longest battery life. CPU capped at 70% with no turbo; Energy Saver always on while on battery.",
            source_guids: &[WIN_POWER_SAVER_GUID, WIN_BALANCED_GUID],
            settings: ECO_SETTINGS,
            linux_profile: "power-saver",
            linux_governor: "powersave",
        },
        AxePowerPlan {
            mode: PowerMode::Smart,
            guid: PLAN_SMART_GUID,
            name: "Smart",
            description: "AxePower Smart: balanced everyday use.",
            source_guids: &[WIN_BALANCED_GUID],
            settings: &[],
            linux_profile: "balanced",
            linux_governor: "schedutil",
        },
        AxePowerPlan {
            mode: PowerMode::Beast,
            guid: PLAN_BEAST_GUID,
            name: "Beast",
            description: "AxePower Beast: maximum performance. Full CPU clocks, aggressive turbo.",
            source_guids: &[WIN_ULTIMATE_GUID, WIN_HIGH_PERF_GUID, WIN_BALANCED_GUID],
            settings: PERF_SETTINGS,
            linux_profile: "performance",
            linux_governor: "performance",
        },
        AxePowerPlan {
            mode: PowerMode::GameMode,
            guid: PLAN_GAME_GUID,
            name: "GameMode",
            description: "AxePower GameMode: maximum performance while a game is running.",
            source_guids: &[WIN_ULTIMATE_GUID, WIN_HIGH_PERF_GUID, WIN_BALANCED_GUID],
            settings: PERF_SETTINGS,
            linux_profile: "performance",
            linux_governor: "performance",
        },
    ];

    pub fn for_mode(mode: PowerMode) -> &'static AxePowerPlan {
        Self::ALL.iter().find(|p| p.mode == mode).unwrap()
    }

    pub fn for_guid(guid: &str) -> Option<&'static AxePowerPlan> {
        let g = guid.trim().trim_matches(|c| c == '{' || c == '}');
        Self::ALL.iter().find(|p| p.guid.eq_ignore_ascii_case(g))
    }
}

#[derive(Clone)]
pub struct PowerPlanService {
    log: LogService,
    active_mode: Arc<Mutex<PowerMode>>,
    last_status: Arc<Mutex<String>>,
}

impl PowerPlanService {
    pub fn new(log: LogService) -> Self {
        let initial = Self::detect_os_mode().unwrap_or(PowerMode::Smart);
        Self {
            log,
            active_mode: Arc::new(Mutex::new(initial)),
            last_status: Arc::new(Mutex::new("Ready".to_string())),
        }
    }

    pub fn current_mode(&self) -> PowerMode {
        self.active_mode.lock().map(|g| *g).unwrap_or(PowerMode::Smart)
    }

    pub fn last_status(&self) -> String {
        self.last_status.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn backend_summary(&self) -> String {
        #[cfg(windows)]
        {
            "Windows powercfg (4 owned GUID plans)".to_string()
        }
        #[cfg(not(windows))]
        {
            if executable_exists("powerprofilesctl") {
                "Linux powerprofilesctl (power-profiles-daemon)".to_string()
            } else if std::path::Path::new("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor").exists() {
                "Linux cpufreq sysfs governor".to_string()
            } else {
                "Simulated profile state (no cpufreq/powerprofilesctl available in this container)".to_string()
            }
        }
    }

    pub fn detect_os_mode() -> Option<PowerMode> {
        #[cfg(windows)]
        {
            let res = run_program("powercfg", &["/getactivescheme"]);
            if res.succeeded {
                let low = res.stdout.to_ascii_lowercase();
                for plan in &PowerPlanCatalog::ALL {
                    if low.contains(plan.guid) {
                        return Some(plan.mode);
                    }
                }
                if low.contains(WIN_POWER_SAVER_GUID) {
                    return Some(PowerMode::Eco);
                }
                if low.contains(WIN_ULTIMATE_GUID) || low.contains(WIN_HIGH_PERF_GUID) {
                    return Some(PowerMode::Beast);
                }
                return Some(PowerMode::Smart);
            }
            None
        }
        #[cfg(not(windows))]
        {
            if executable_exists("powerprofilesctl") {
                let res = run_program("powerprofilesctl", &["get"]);
                if res.succeeded {
                    return match res.stdout.trim() {
                        "power-saver" => Some(PowerMode::Eco),
                        "performance" => Some(PowerMode::Beast),
                        _ => Some(PowerMode::Smart),
                    };
                }
            }
            if let Ok(gov) = std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor") {
                return match gov.trim() {
                    "powersave" => Some(PowerMode::Eco),
                    "performance" => Some(PowerMode::Beast),
                    _ => Some(PowerMode::Smart),
                };
            }
            None
        }
    }

    pub fn initialize_plans(&self) -> Vec<CommandResult> {
        let mut results = Vec::new();
        #[cfg(windows)]
        {
            let existing = run_program("powercfg", &["/list"]).stdout.to_ascii_lowercase();
            for plan in &PowerPlanCatalog::ALL {
                if !existing.contains(plan.guid) {
                    let mut created = false;
                    for src in plan.source_guids {
                        let r = run_program("powercfg", &["/duplicatescheme", src, plan.guid]);
                        if r.succeeded {
                            created = true;
                            results.push(r);
                            break;
                        }
                    }
                    if created {
                        results.push(run_program("powercfg", &["/changename", plan.guid, plan.name, plan.description]));
                    }
                }
                for s in plan.settings {
                    let ac = s.ac.to_string();
                    let dc = s.dc.to_string();
                    results.push(run_program("powercfg", &["/setacvalueindex", plan.guid, s.subgroup, s.setting, &ac]));
                    results.push(run_program("powercfg", &["/setdcvalueindex", plan.guid, s.subgroup, s.setting, &dc]));
                }
            }
        }
        #[cfg(not(windows))]
        {
            results.push(CommandResult::ok(
                "power-init",
                format!("Backend ready: {}", self.backend_summary()),
                0,
            ));
        }
        results
    }

    pub fn apply_mode(&self, mode: PowerMode) -> Result<String, String> {
        let plan = PowerPlanCatalog::for_mode(mode);
        let msg = self.apply_os_mode(plan)?;
        if let Ok(mut g) = self.active_mode.lock() {
            *g = mode;
        }
        if let Ok(mut st) = self.last_status.lock() {
            *st = msg.clone();
        }
        self.log.info("PowerPlan", format!("Applied {} — {msg}", mode.display_name()));
        Ok(msg)
    }

    fn apply_os_mode(&self, plan: &AxePowerPlan) -> Result<String, String> {
        #[cfg(windows)]
        {
            let existing = run_program("powercfg", &["/list"]);
            if !existing.stdout.to_ascii_lowercase().contains(plan.guid) {
                let _ = self.initialize_plans();
            }
            let res = run_program("powercfg", &["/setactive", plan.guid]);
            if res.succeeded {
                Ok(format!("Active Windows power plan set to {} ({})", plan.name, plan.guid))
            } else {
                // Fallback to built-in GUID if duplicating custom scheme requires elevation.
                let fallback = plan.source_guids.last().copied().unwrap_or(WIN_BALANCED_GUID);
                let fb = run_program("powercfg", &["/setactive", fallback]);
                if fb.succeeded {
                    Ok(format!("Switched to built-in Windows plan {fallback} for {}", plan.name))
                } else {
                    Err(format!("powercfg failed: {}", res.stderr.trim()))
                }
            }
        }
        #[cfg(not(windows))]
        {
            if executable_exists("powerprofilesctl") {
                let res = run_program("powerprofilesctl", &["set", plan.linux_profile]);
                if res.succeeded {
                    return Ok(format!(
                        "Set Linux power profile to '{}' via powerprofilesctl",
                        plan.linux_profile
                    ));
                }
            }
            // Attempt sysfs governor write when permitted.
            let mut applied = 0usize;
            if let Ok(entries) = std::fs::read_dir("/sys/devices/system/cpu") {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("cpu") && name[3..].chars().all(|c| c.is_ascii_digit()) {
                        let gov_path = entry.path().join("cpufreq/scaling_governor");
                        if gov_path.exists() && std::fs::write(&gov_path, plan.linux_governor).is_ok() {
                            applied += 1;
                        }
                    }
                }
            }
            if applied > 0 {
                Ok(format!(
                    "Set CPU scaling_governor='{}' on {applied} cores",
                    plan.linux_governor
                ))
            } else {
                Ok(format!(
                    "Mode set to {} (profile '{}' queued; root or power-profiles-daemon needed for kernel governor writes)",
                    plan.name, plan.linux_profile
                ))
            }
        }
    }
}
