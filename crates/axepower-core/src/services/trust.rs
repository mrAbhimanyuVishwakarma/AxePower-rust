use crate::{APP_NAME, APP_VERSION, GITHUB_RELEASES_API, HELP_URL, REPO_URL, RUST_REPO_URL};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildInfo {
    pub app_name: String,
    pub version: String,
    pub platform: String,
    pub arch: String,
    pub license: String,
    pub engine: String,
    pub source_repo: String,
    pub upstream_repo: String,
    pub help_url: String,
}

impl BuildInfo {
    pub fn current() -> Self {
        Self {
            app_name: APP_NAME.to_string(),
            version: APP_VERSION.to_string(),
            platform: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            license: "MIT".to_string(),
            engine: "Pure Rust + eframe/egui (glow)".to_string(),
            source_repo: RUST_REPO_URL.to_string(),
            upstream_repo: REPO_URL.to_string(),
            help_url: HELP_URL.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConnectionEntry {
    pub endpoint: String,
    pub trigger: String,
    pub data_sent: String,
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalListenerEntry {
    pub name: String,
    pub default_bind: String,
    pub auth_model: String,
    pub when_active: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredDataEntry {
    pub file: String,
    pub purpose: String,
    pub contains_secrets: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustInventory {
    pub telemetry_enabled: bool,
    pub ads_present: bool,
    pub network_connections: Vec<NetworkConnectionEntry>,
    pub local_listeners: Vec<LocalListenerEntry>,
    pub stored_files: Vec<StoredDataEntry>,
    pub guarantees: Vec<String>,
}

impl TrustInventory {
    pub fn canonical() -> Self {
        Self {
            telemetry_enabled: false,
            ads_present: false,
            network_connections: vec![
                NetworkConnectionEntry {
                    endpoint: GITHUB_RELEASES_API.to_string(),
                    trigger: "Update check (manual or when Auto-check updates is enabled)".to_string(),
                    data_sent: "Standard HTTP GET with AxePower User-Agent only (no IDs or telemetry)".to_string(),
                    optional: true,
                },
                NetworkConnectionEntry {
                    endpoint: "https://lrclib.net/api/get".to_string(),
                    trigger: "Playing a track in Music with auto-lyrics enabled".to_string(),
                    data_sent: "Track title, artist, album, and duration".to_string(),
                    optional: true,
                },
                NetworkConnectionEntry {
                    endpoint: "https://www.steamgriddb.com/api/v2/*".to_string(),
                    trigger: "Only if you enter a SteamGridDB API key and scan game posters".to_string(),
                    data_sent: "Game name and your API key header".to_string(),
                    optional: true,
                },
                NetworkConnectionEntry {
                    endpoint: "https://debloat.raphi.re/ / https://christitus.com/win".to_string(),
                    trigger: "Only when you explicitly confirm launching a third-party Debloat tool".to_string(),
                    data_sent: "None (script download only)".to_string(),
                    optional: true,
                },
            ],
            local_listeners: vec![
                LocalListenerEntry {
                    name: "LAN Drop & Remote Music Portal".to_string(),
                    default_bind: "0.0.0.0:8765 (only while started)".to_string(),
                    auth_model: "Per-session cryptographic bearer token embedded in QR code + rate limiting".to_string(),
                    when_active: "Off by default; runs only when started on the LAN Drop page".to_string(),
                },
            ],
            stored_files: vec![
                StoredDataEntry {
                    file: "settings.json".to_string(),
                    purpose: "App preferences, auto-switch rules, routines, theme skin id".to_string(),
                    contains_secrets: false,
                },
                StoredDataEntry {
                    file: "music_library.db".to_string(),
                    purpose: "SQLite index of local audio tracks, playlists, and history".to_string(),
                    contains_secrets: false,
                },
                StoredDataEntry {
                    file: "battery_history.json".to_string(),
                    purpose: "24-hour battery percentage & power wattage samples".to_string(),
                    contains_secrets: false,
                },
                StoredDataEntry {
                    file: "uninstall_history.json / operation_journal.json".to_string(),
                    purpose: "Audit log of uninstalls, system care, and tweak operations".to_string(),
                    contains_secrets: false,
                },
                StoredDataEntry {
                    file: "Diagnostics/axepower-YYYY-MM-DD.log".to_string(),
                    purpose: "Redacted runtime logs (tokens, JWTs, API keys, and usernames stripped)".to_string(),
                    contains_secrets: false,
                },
            ],
            guarantees: vec![
                "Zero ads, zero usage analytics, zero hidden telemetry beacons.".to_string(),
                "Fresh installs default to no auto-start, no auto-switch, no elevation, and no update checks until chosen.".to_string(),
                "All logs pass through LogRedactor before hitting disk or diagnostics export.".to_string(),
                "Update verification supports Ed25519 manifest signatures + SHA-256 checksums.".to_string(),
                "Pure Rust core replaces LGPL TagLib# with MIT/Apache-2.0 lofty.".to_string(),
            ],
        }
    }
}
