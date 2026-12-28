use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ApplicationType {
    #[default]
    Win32,
    Msix,
    SystemPackage,
    Deb,
    Snap,
    Flatpak,
    AppImage,
    Portable,
}

impl ApplicationType {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Win32 => "Win32",
            Self::Msix => "MSIX / Store",
            Self::SystemPackage => "System",
            Self::Deb => "DEB / APT",
            Self::Snap => "Snap",
            Self::Flatpak => "Flatpak",
            Self::AppImage => "AppImage",
            Self::Portable => "Portable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UninstallerKind {
    #[default]
    Unknown,
    Msi,
    InnoSetup,
    Nsis,
    InstallShield,
    Squirrel,
    WiXBurn,
    Appx,
    Dpkg,
    Flatpak,
    Snap,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CertificateStatus {
    #[default]
    Unknown,
    Trusted,
    Untrusted,
    Unsigned,
    Expired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum UninstallOutcome {
    #[default]
    Success,
    RebootRequired,
    Cancelled,
    PartialSuccess,
    Failed,
    BrokenEntry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LeftoverConfidence {
    Low,
    #[default]
    Medium,
    High,
    Verified,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApplication {
    pub id: String,
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub install_date: String,
    pub install_location: String,
    pub uninstall_string: String,
    pub quiet_uninstall_string: String,
    pub estimated_size_bytes: u64,
    pub app_type: ApplicationType,
    pub uninstaller_kind: UninstallerKind,
    pub registry_key: String,
    pub is_system_component: bool,
    pub is_protected: bool,
    pub is_broken: bool,
    pub certificate_status: CertificateStatus,
    pub discovery_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftoverItem {
    pub id: String,
    pub path: String,
    pub kind: String,
    pub size_bytes: u64,
    pub confidence: LeftoverConfidence,
    pub confidence_score: f32,
    pub reason: String,
    pub selected: bool,
    pub is_protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallPlan {
    pub app: InstalledApplication,
    pub use_quiet_mode: bool,
    pub create_restore_point: bool,
    pub backup_registry: bool,
    pub scan_leftovers: bool,
    pub command_preview: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallResult {
    pub app_id: String,
    pub app_name: String,
    pub outcome: UninstallOutcome,
    pub exit_code: i32,
    pub message: String,
    pub leftovers_found: usize,
    pub leftovers_removed: usize,
    pub bytes_reclaimed: u64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreemapRect {
    pub label: String,
    pub value: f64,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UninstallerSettings {
    pub show_system_components: bool,
    pub show_updates: bool,
    pub auto_backup_registry: bool,
    pub auto_scan_leftovers: bool,
    pub prefer_quiet_uninstall: bool,
    pub require_confirmation: bool,
    pub min_leftover_confidence: LeftoverConfidence,
}

impl Default for UninstallerSettings {
    fn default() -> Self {
        Self {
            show_system_components: false,
            show_updates: false,
            auto_backup_registry: true,
            auto_scan_leftovers: true,
            prefer_quiet_uninstall: false,
            require_confirmation: true,
            min_leftover_confidence: LeftoverConfidence::Medium,
        }
    }
}
