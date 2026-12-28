use crate::models::{StorageDiskInfo, TelemetrySnapshot};
use crate::services::display::DisplayService;
use crate::services::processes::{executable_exists, run_program};
use chrono::Utc;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{Components, Disks, Networks, System};

const SPARKLINE_LEN: usize = 60;

#[derive(Debug, Clone, Default)]
pub struct TelemetryHistory {
    pub cpu: VecDeque<f32>,
    pub gpu: VecDeque<f32>,
    pub ram: VecDeque<f32>,
    pub net_kbps: VecDeque<f32>,
}

#[derive(Clone)]
pub struct HardwareMonitorService {
    inner: Arc<Mutex<MonitorInner>>,
}

struct MonitorInner {
    sys: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    last_sample_at: Instant,
    last_rx: u64,
    last_tx: u64,
    snapshot: TelemetrySnapshot,
    history: TelemetryHistory,
}

impl HardwareMonitorService {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        let disks = Disks::new_with_refreshed_list();
        let networks = Networks::new_with_refreshed_list();
        let components = Components::new_with_refreshed_list();
        let (last_rx, last_tx) = sum_net_bytes(&networks);

        let mut inner = MonitorInner {
            sys,
            disks,
            networks,
            components,
            last_sample_at: Instant::now(),
            last_rx,
            last_tx,
            snapshot: TelemetrySnapshot::default(),
            history: TelemetryHistory::default(),
        };
        inner.capture(false);
        Self {
            inner: Arc::new(Mutex::new(inner)),
        }
    }

    pub fn sample(&self) -> TelemetrySnapshot {
        if let Ok(mut g) = self.inner.lock() {
            g.capture(true);
            g.snapshot.clone()
        } else {
            TelemetrySnapshot::default()
        }
    }

    pub fn latest(&self) -> TelemetrySnapshot {
        self.inner
            .lock()
            .map(|g| g.snapshot.clone())
            .unwrap_or_default()
    }

    pub fn history(&self) -> TelemetryHistory {
        self.inner
            .lock()
            .map(|g| g.history.clone())
            .unwrap_or_default()
    }

    pub fn running_processes(&self) -> Vec<(u32, String, f64, f32)> {
        if let Ok(mut g) = self.inner.lock() {
            g.sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let mut list: Vec<(u32, String, f64, f32)> = g
                .sys
                .processes()
                .iter()
                .map(|(pid, proc_)| {
                    (
                        pid.as_u32(),
                        proc_.name().to_string_lossy().to_string(),
                        proc_.memory() as f64 / (1024.0 * 1024.0),
                        proc_.cpu_usage(),
                    )
                })
                .collect();
            list.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
            list
        } else {
            Vec::new()
        }
    }
}

impl Default for HardwareMonitorService {
    fn default() -> Self {
        Self::new()
    }
}

impl MonitorInner {
    fn capture(&mut self, update_history: bool) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.disks.refresh(true);
        self.networks.refresh(true);
        self.components.refresh(true);

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_sample_at).as_secs_f64().max(0.1);
        self.last_sample_at = now;

        let (rx, tx) = sum_net_bytes(&self.networks);
        let net_rx_bps = ((rx.saturating_sub(self.last_rx)) as f64 / elapsed) as u64;
        let net_tx_bps = ((tx.saturating_sub(self.last_tx)) as f64 / elapsed) as u64;
        self.last_rx = rx;
        self.last_tx = tx;

        let cpus = self.sys.cpus();
        let cpu_name = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "CPU".to_string());
        let cpu_usage_percent = self.sys.global_cpu_usage();
        let cpu_freq_mhz: u64 = if cpus.is_empty() {
            0
        } else {
            cpus.iter().map(|c| c.frequency()).sum::<u64>() / cpus.len() as u64
        };
        let cpu_freq_ghz = cpu_freq_mhz as f32 / 1000.0;

        let cpu_temp_c = self
            .components
            .iter()
            .find(|c| {
                let l = c.label().to_ascii_lowercase();
                l.contains("cpu") || l.contains("package") || l.contains("tctl") || l.contains("core")
            })
            .and_then(|c| c.temperature())
            .filter(|t| *t > 0.0 && *t < 150.0);

        let (gpu_name, gpu_usage_percent, gpu_freq_ghz, gpu_temp_c) = query_gpu_metrics();

        let ram_total_bytes = self.sys.total_memory();
        let ram_used_bytes = self.sys.used_memory();
        let ram_usage_percent = if ram_total_bytes > 0 {
            (ram_used_bytes as f32 / ram_total_bytes as f32) * 100.0
        } else {
            0.0
        };

        let disks: Vec<StorageDiskInfo> = self
            .disks
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|d| {
                let total = d.total_space();
                let avail = d.available_space();
                let used_pct = ((total.saturating_sub(avail)) as f32 / total as f32) * 100.0;
                StorageDiskInfo {
                    name: d.name().to_string_lossy().to_string(),
                    mount_point: d.mount_point().to_string_lossy().to_string(),
                    file_system: d.file_system().to_string_lossy().to_string(),
                    total_bytes: total,
                    available_bytes: avail,
                    used_percent: used_pct,
                }
            })
            .collect();

        let display_info = DisplayService::current_display_info();

        self.snapshot = TelemetrySnapshot {
            timestamp: Utc::now(),
            cpu_name,
            cpu_usage_percent,
            cpu_freq_ghz,
            cpu_cores: cpus.len(),
            cpu_temp_c,
            gpu_name,
            gpu_usage_percent,
            gpu_freq_ghz,
            gpu_temp_c,
            ram_used_bytes,
            ram_total_bytes,
            ram_usage_percent,
            swap_used_bytes: self.sys.used_swap(),
            swap_total_bytes: self.sys.total_swap(),
            net_rx_bps,
            net_tx_bps,
            net_latency_ms: None,
            uptime_seconds: System::uptime(),
            process_count: self.sys.processes().len(),
            disks,
            display_resolution: display_info.0,
            display_refresh_hz: display_info.1,
        };

        if update_history {
            push_cap(&mut self.history.cpu, cpu_usage_percent.clamp(0.0, 100.0));
            push_cap(&mut self.history.gpu, gpu_usage_percent.clamp(0.0, 100.0));
            push_cap(&mut self.history.ram, ram_usage_percent.clamp(0.0, 100.0));
            let net_kbps = ((net_rx_bps + net_tx_bps) as f32) / 1024.0;
            push_cap(&mut self.history.net_kbps, net_kbps);
        }
    }
}

fn push_cap(q: &mut VecDeque<f32>, val: f32) {
    if q.len() >= SPARKLINE_LEN {
        q.pop_front();
    }
    q.push_back(val);
}

fn sum_net_bytes(networks: &Networks) -> (u64, u64) {
    let mut rx = 0u64;
    let mut tx = 0u64;
    for (_, data) in networks {
        rx = rx.saturating_add(data.total_received());
        tx = tx.saturating_add(data.total_transmitted());
    }
    (rx, tx)
}

fn query_gpu_metrics() -> (String, f32, f32, Option<f32>) {
    if executable_exists("nvidia-smi") {
        let res = run_program(
            "nvidia-smi",
            &[
                "--query-gpu=name,utilization.gpu,clocks.gr,temperature.gpu",
                "--format=csv,noheader,nounits",
            ],
        );
        if res.succeeded {
            if let Some(line) = res.stdout.lines().next() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 4 {
                    let name = parts[0].to_string();
                    let util = parts[1].parse::<f32>().unwrap_or(0.0);
                    let freq = parts[2].parse::<f32>().unwrap_or(0.0) / 1000.0;
                    let temp = parts[3].parse::<f32>().ok();
                    return (name, util, freq, temp);
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let busy = entry.path().join("device/gpu_busy_percent");
                if busy.is_file() {
                    let util = std::fs::read_to_string(&busy)
                        .ok()
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .unwrap_or(0.0);
                    return ("Integrated / DRM GPU".to_string(), util, 0.0, None);
                }
            }
        }
    }
    ("System Graphics".to_string(), 0.0, 0.0, None)
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_bps(bps: u64) -> String {
    if bps >= 1_000_000 {
        format!("{:.1} MB/s", bps as f64 / 1_000_000.0)
    } else if bps >= 1_000 {
        format!("{:.1} KB/s", bps as f64 / 1_000.0)
    } else {
        format!("{bps} B/s")
    }
}
