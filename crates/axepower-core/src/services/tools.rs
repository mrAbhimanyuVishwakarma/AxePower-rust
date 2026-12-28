use crate::services::processes::executable_exists;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalToolItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub download_url: String,
    pub binary_name: String,
    pub linux_binary: String,
    pub installed: bool,
    pub instructions: Vec<String>,
}

pub fn default_tools() -> Vec<ExternalToolItem> {
    let mut items = vec![
        ExternalToolItem {
            id: "afterburner".into(),
            name: "MSI Afterburner".into(),
            category: "GPU & Tuning".into(),
            description: "GPU clock tuning, fan curves, and RivaTuner in-game overlay telemetry.".into(),
            download_url: "https://www.msi.com/Landing/afterburner/graphics-cards".into(),
            binary_name: "MSIAfterburner".into(),
            linux_binary: "nvtop".into(),
            installed: false,
            instructions: vec![
                "Open Settings -> Monitoring to toggle CPU/GPU/FPS graphs in the OSD.".into(),
                "Adjust Power Limit or Fan Curve carefully and test stability.".into(),
            ],
        },
        ExternalToolItem {
            id: "cpuz".into(),
            name: "CPU-Z".into(),
            category: "Diagnostics".into(),
            description: "CPU architecture, cache hierarchy, motherboard BIOS, and memory timings.".into(),
            download_url: "https://www.cpuid.com/softwares/cpu-z.html".into(),
            binary_name: "cpuz".into(),
            linux_binary: "lscpu".into(),
            installed: false,
            instructions: vec!["Check the Memory tab for RAM channel mode and timings.".into()],
        },
        ExternalToolItem {
            id: "gpuz".into(),
            name: "GPU-Z".into(),
            category: "Diagnostics".into(),
            description: "Detailed graphics adapter specs, PCIe link width, and live sensor logging.".into(),
            download_url: "https://www.techpowerup.com/gpuz/".into(),
            binary_name: "GPU-Z".into(),
            linux_binary: "lspci".into(),
            installed: false,
            instructions: vec!["Use the Sensors tab to check PerfCap Reason under load.".into()],
        },
        ExternalToolItem {
            id: "crystaldisk".into(),
            name: "CrystalDiskInfo".into(),
            category: "Storage".into(),
            description: "SSD/HDD S.M.A.R.T. health, TBW wear, power-on hours, and temperatures.".into(),
            download_url: "https://crystalmark.info/en/software/crystaldiskinfo/".into(),
            binary_name: "DiskInfo64".into(),
            linux_binary: "smartctl".into(),
            installed: false,
            instructions: vec!["Inspect Health Status and Temperature for every NVMe/SATA drive.".into()],
        },
        ExternalToolItem {
            id: "wiztree".into(),
            name: "WizTree".into(),
            category: "Storage".into(),
            description: "Ultra-fast disk space analyzer with treemap view.".into(),
            download_url: "https://diskanalyzer.com/".into(),
            binary_name: "WizTree64".into(),
            linux_binary: "du".into(),
            installed: false,
            instructions: vec!["Scan your OS drive to find large forgotten folders.".into()],
        },
        ExternalToolItem {
            id: "bcuninstaller".into(),
            name: "BCUninstaller".into(),
            category: "Cleanup".into(),
            description: "Bulk Crap Uninstaller for automated mass removal.".into(),
            download_url: "https://www.bcuninstaller.com/".into(),
            binary_name: "BCUninstaller".into(),
            linux_binary: "dpkg".into(),
            installed: false,
            instructions: vec!["Use AxePower's built-in Uninstaller tab first for everyday cleanup.".into()],
        },
        ExternalToolItem {
            id: "revo".into(),
            name: "Revo Uninstaller".into(),
            category: "Cleanup".into(),
            description: "Advanced Windows uninstaller with deep registry scan.".into(),
            download_url: "https://www.revouninstaller.com/".into(),
            binary_name: "RevoUnin".into(),
            linux_binary: "apt".into(),
            installed: false,
            instructions: vec!["Always review leftover items before clicking delete.".into()],
        },
    ];
    for item in &mut items {
        item.installed = if cfg!(windows) {
            executable_exists(&item.binary_name)
        } else {
            executable_exists(&item.linux_binary)
        };
    }
    items
}
