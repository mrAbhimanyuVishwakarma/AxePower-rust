use crate::services::processes::{executable_exists, run_program};

pub struct DisplayService;

impl DisplayService {
    pub fn current_refresh_rate() -> u32 {
        Self::current_display_info().1
    }

    pub fn current_display_info() -> (String, u32) {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Graphics::Gdi::{
                EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS,
            };
            let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let ok = unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) };
            if ok != 0 {
                return (
                    format!("{}x{}", dm.dmPelsWidth, dm.dmPelsHeight),
                    dm.dmDisplayFrequency,
                );
            }
            ("Primary Display".to_string(), 60)
        }
        #[cfg(not(windows))]
        {
            if executable_exists("xrandr") {
                let res = run_program("xrandr", &["--current"]);
                if res.succeeded {
                    for line in res.stdout.lines() {
                        if line.contains('*') {
                            let tokens: Vec<&str> = line.split_whitespace().collect();
                            let resolution = tokens.first().copied().unwrap_or("Unknown").to_string();
                            let hz = tokens
                                .iter()
                                .find(|t| t.contains('*'))
                                .map(|t| t.trim_end_matches(['*', '+']).parse::<f32>().unwrap_or(60.0).round() as u32)
                                .unwrap_or(60);
                            return (resolution, hz);
                        }
                    }
                }
            }
            ("Display".to_string(), 60)
        }
    }

    pub fn supported_refresh_rates() -> Vec<u32> {
        #[cfg(windows)]
        {
            use std::collections::BTreeSet;
            use windows_sys::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW};
            let mut rates = BTreeSet::new();
            let mut idx = 0u32;
            loop {
                let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
                dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
                if unsafe { EnumDisplaySettingsW(std::ptr::null(), idx, &mut dm) } == 0 {
                    break;
                }
                if dm.dmDisplayFrequency >= 30 && dm.dmDisplayFrequency <= 540 {
                    rates.insert(dm.dmDisplayFrequency);
                }
                idx += 1;
                if idx > 2048 {
                    break;
                }
            }
            if rates.is_empty() {
                vec![60]
            } else {
                rates.into_iter().collect()
            }
        }
        #[cfg(not(windows))]
        {
            let mut rates = vec![60u32];
            if executable_exists("xrandr") {
                let res = run_program("xrandr", &["--current"]);
                if res.succeeded {
                    let mut set = std::collections::BTreeSet::new();
                    for line in res.stdout.lines() {
                        if line.starts_with("   ") {
                            for tok in line.split_whitespace().skip(1) {
                                if let Ok(v) = tok.trim_end_matches(['*', '+']).parse::<f32>() {
                                    let hz = v.round() as u32;
                                    if (30..=540).contains(&hz) {
                                        set.insert(hz);
                                    }
                                }
                            }
                        }
                    }
                    if !set.is_empty() {
                        rates = set.into_iter().collect();
                    }
                }
            }
            rates
        }
    }

    pub fn set_refresh_rate(target_hz: u32) -> Result<String, String> {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Graphics::Gdi::{
                ChangeDisplaySettingsExW, EnumDisplaySettingsW, CDS_UPDATEREGISTRY, DEVMODEW,
                DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY, ENUM_CURRENT_SETTINGS,
            };
            let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) } == 0 {
                return Err("Could not query current display settings".to_string());
            }
            dm.dmDisplayFrequency = target_hz;
            dm.dmFields |= DM_DISPLAYFREQUENCY;
            let rc = unsafe {
                ChangeDisplaySettingsExW(
                    std::ptr::null(),
                    &dm,
                    std::ptr::null_mut(),
                    CDS_UPDATEREGISTRY,
                    std::ptr::null(),
                )
            };
            if rc == DISP_CHANGE_SUCCESSFUL {
                Ok(format!("Display refresh rate switched to {target_hz} Hz"))
            } else {
                Err(format!("ChangeDisplaySettingsExW returned {rc}"))
            }
        }
        #[cfg(not(windows))]
        {
            if executable_exists("xrandr") {
                let res = run_program("xrandr", &["--rate", &target_hz.to_string()]);
                if res.succeeded {
                    return Ok(format!("Requested display rate {target_hz} Hz via xrandr"));
                }
                return Err(format!("xrandr failed: {}", res.stderr.trim()));
            }
            Err("No display refresh control tool (xrandr) available on this session".to_string())
        }
    }
}
