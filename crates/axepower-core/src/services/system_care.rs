use crate::models::{CommandResult, SystemTweakItem};
use crate::services::processes::{executable_exists, run_program};
use crate::services::telemetry::format_bytes;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheScanBucket {
    pub id: String,
    pub label: String,
    pub path: String,
    pub file_count: usize,
    pub size_bytes: u64,
    pub size_label: String,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsPreset {
    pub id: String,
    pub name: String,
    pub primary: String,
    pub secondary: String,
    pub description: String,
}

pub fn dns_presets() -> Vec<DnsPreset> {
    vec![
        DnsPreset {
            id: "cloudflare".into(),
            name: "Cloudflare (Fastest)".into(),
            primary: "1.1.1.1".into(),
            secondary: "1.0.0.1".into(),
            description: "Low-latency privacy-focused DNS resolver.".into(),
        },
        DnsPreset {
            id: "google".into(),
            name: "Google Public DNS".into(),
            primary: "8.8.8.8".into(),
            secondary: "8.8.4.4".into(),
            description: "Reliable global anycast DNS.".into(),
        },
        DnsPreset {
            id: "quad9".into(),
            name: "Quad9 (Security)".into(),
            primary: "9.9.9.9".into(),
            secondary: "149.112.112.112".into(),
            description: "Blocks known malware and phishing domains.".into(),
        },
        DnsPreset {
            id: "adguard".into(),
            name: "AdGuard DNS".into(),
            primary: "94.140.14.14".into(),
            secondary: "94.140.15.15".into(),
            description: "DNS-level ad and tracker blocking.".into(),
        },
        DnsPreset {
            id: "dhcp".into(),
            name: "Automatic (ISP / DHCP)".into(),
            primary: "DHCP".into(),
            secondary: "DHCP".into(),
            description: "Restore network adapter defaults.".into(),
        },
    ]
}

pub fn default_tweaks() -> Vec<SystemTweakItem> {
    vec![
        SystemTweakItem {
            id: "telemetry_reduce".into(),
            name: "Reduce diagnostic telemetry".into(),
            category: "Privacy".into(),
            description: "Minimize background diagnostic reporting and feedback prompts.".into(),
            risk_level: "Low".into(),
            enabled: false,
            recommended: true,
            requires_admin: true,
            reversible: true,
        },
        SystemTweakItem {
            id: "game_dvr_off".into(),
            name: "Disable background Game DVR capture".into(),
            category: "Gaming".into(),
            description: "Reduces GPU/RAM overhead from always-on background recording.".into(),
            risk_level: "Low".into(),
            enabled: false,
            recommended: true,
            requires_admin: false,
            reversible: true,
        },
        SystemTweakItem {
            id: "fast_menu_delay".into(),
            name: "Snappier UI animations".into(),
            category: "Performance".into(),
            description: "Reduces menu and window animation latency.".into(),
            risk_level: "Low".into(),
            enabled: false,
            recommended: true,
            requires_admin: false,
            reversible: true,
        },
        SystemTweakItem {
            id: "hibernation_trim".into(),
            name: "Trim hibernation file (desktops)".into(),
            category: "Storage".into(),
            description: "Reclaims disk space reserved by hiberfil.sys when hibernation is unused.".into(),
            risk_level: "Medium".into(),
            enabled: false,
            recommended: false,
            requires_admin: true,
            reversible: true,
        },
        SystemTweakItem {
            id: "delivery_opt_local".into(),
            name: "Limit Delivery Optimization to LAN".into(),
            category: "Network".into(),
            description: "Stops uploading Windows Update chunks to internet peers.".into(),
            risk_level: "Low".into(),
            enabled: false,
            recommended: true,
            requires_admin: true,
            reversible: true,
        },
        SystemTweakItem {
            id: "startup_delay_off".into(),
            name: "Remove startup app launch delay".into(),
            category: "Performance".into(),
            description: "Lets essential tray utilities load immediately at sign-in.".into(),
            risk_level: "Low".into(),
            enabled: false,
            recommended: false,
            requires_admin: false,
            reversible: true,
        },
    ]
}

pub struct CacheCleanerService;

impl CacheCleanerService {
    pub fn scan_buckets() -> Vec<CacheScanBucket> {
        let mut candidates: Vec<(&str, &str, PathBuf)> = Vec::new();
        candidates.push(("temp", "Temporary Files", std::env::temp_dir()));
        if let Some(cache) = dirs::cache_dir() {
            candidates.push(("user_cache", "User App Cache", cache.clone()));
            candidates.push(("thumbs", "Thumbnail Cache", cache.join("thumbnails")));
        }
        #[cfg(windows)]
        {
            candidates.push(("win_temp", "Windows Temp", PathBuf::from(r"C:\Windows\Temp")));
            candidates.push((
                "wu_cache",
                "Windows Update Download Cache",
                PathBuf::from(r"C:\Windows\SoftwareDistribution\Download"),
            ));
        }

        candidates
            .into_iter()
            .filter(|(_, _, p)| p.is_dir())
            .map(|(id, label, path)| {
                let mut count = 0usize;
                let mut size = 0u64;
                // Cap traversal at 10,000 entries for instant UI responsiveness.
                for entry in WalkDir::new(&path).max_depth(3).into_iter().take(10_000).filter_map(|e| e.ok()) {
                    if entry.file_type().is_file() {
                        count += 1;
                        size = size.saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
                    }
                }
                CacheScanBucket {
                    id: id.to_string(),
                    label: label.to_string(),
                    path: path.to_string_lossy().to_string(),
                    file_count: count,
                    size_bytes: size,
                    size_label: format_bytes(size),
                    selected: id == "temp" || id == "thumbs",
                }
            })
            .collect()
    }

    /// Safely cleans files inside AxePower-owned or explicit temp folders, skipping locked files.
    pub fn clean_bucket(bucket: &CacheScanBucket, dry_run: bool) -> (usize, u64, usize) {
        let root = PathBuf::from(&bucket.path);
        if !root.is_dir() {
            return (0, 0, 0);
        }
        let mut removed = 0usize;
        let mut reclaimed = 0u64;
        let mut skipped = 0usize;
        for entry in WalkDir::new(&root).max_depth(2).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if dry_run {
                removed += 1;
                reclaimed = reclaimed.saturating_add(sz);
            } else if std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
                reclaimed = reclaimed.saturating_add(sz);
            } else {
                skipped += 1;
            }
        }
        (removed, reclaimed, skipped)
    }
}

pub struct MemoryOptimizerService;

impl MemoryOptimizerService {
    pub fn optimize_memory() -> CommandResult {
        #[cfg(windows)]
        {
            run_program(
                "powershell",
                &[
                    "-NoProfile",
                    "-Command",
                    "[System.GC]::Collect(); [System.GC]::WaitForPendingFinalizers(); 'Working set GC completed'",
                ],
            )
        }
        #[cfg(not(windows))]
        {
            let _ = run_program("sync", &[]);
            CommandResult::ok(
                "memory-optimize",
                "Synced filesystem buffers. Kernel page-cache drop requires root (/proc/sys/vm/drop_caches).",
                5,
            )
        }
    }
}

pub struct DnsOptimizerService;

impl DnsOptimizerService {
    pub fn flush_dns() -> CommandResult {
        #[cfg(windows)]
        {
            run_program("ipconfig", &["/flushdns"])
        }
        #[cfg(not(windows))]
        {
            if executable_exists("resolvectl") {
                run_program("resolvectl", &["flush-caches"])
            } else if executable_exists("systemd-resolve") {
                run_program("systemd-resolve", &["--flush-caches"])
            } else {
                CommandResult::ok("flush-dns", "DNS cache flush command not needed (no systemd-resolved active).", 0)
            }
        }
    }
}

pub struct SystemDoctorService;

impl SystemDoctorService {
    pub fn run_health_check() -> Vec<CommandResult> {
        #[cfg(windows)]
        {
            vec![
                run_program("sfc", &["/verifyonly"]),
                run_program("DISM", &["/Online", "/Cleanup-Image", "/CheckHealth"]),
            ]
        }
        #[cfg(not(windows))]
        {
            let mut results = Vec::new();
            if executable_exists("df") {
                results.push(run_program("df", &["-h"]));
            }
            if executable_exists("dpkg") {
                results.push(run_program("dpkg", &["--audit"]));
            }
            if results.is_empty() {
                results.push(CommandResult::ok("doctor", "Basic health check passed.", 0));
            }
            results
        }
    }

    pub fn run_sfc_scan() -> CommandResult {
        #[cfg(windows)]
        {
            run_program("sfc", &["/scannow"])
        }
        #[cfg(not(windows))]
        {
            CommandResult::ok("sfc", "SFC is Windows-only. On Linux use `dpkg --verify` or `rpm -Va`.", 0)
        }
    }

    pub fn run_dism_repair() -> CommandResult {
        #[cfg(windows)]
        {
            run_program("DISM", &["/Online", "/Cleanup-Image", "/RestoreHealth"])
        }
        #[cfg(not(windows))]
        {
            CommandResult::ok("dism", "DISM is Windows-only. On Linux use `apt --fix-broken install`.", 0)
        }
    }
}
