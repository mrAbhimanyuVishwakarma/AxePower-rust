pub mod models;
pub mod services;

pub const APP_NAME: &str = "AxePower";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_URL: &str = "https://github.com/mrAbhimanyuVishwakarma/AxePower";
pub const RUST_REPO_URL: &str = "https://github.com/mrAbhimanyuVishwakarma/AxePower-rust";
pub const HELP_URL: &str = "https://axepower.vercel.app/help.html";
pub const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/mrAbhimanyuVishwakarma/AxePower-rust/releases/latest";

/// Standard filesystem paths for AxePower data, logs, skins, and cache.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: std::path::PathBuf,
    pub config_dir: std::path::PathBuf,
    pub cache_dir: std::path::PathBuf,
    pub diagnostics_dir: std::path::PathBuf,
    pub settings_file: std::path::PathBuf,
    pub music_db_file: std::path::PathBuf,
    pub battery_history_file: std::path::PathBuf,
    pub uninstall_history_file: std::path::PathBuf,
    pub operation_journal_file: std::path::PathBuf,
    pub lan_drop_dir: std::path::PathBuf,
    pub registry_backup_dir: std::path::PathBuf,
}

impl AppPaths {
    pub fn default_paths() -> Self {
        let data_base = dirs::data_local_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join(APP_NAME);
        let config_base = dirs::config_dir()
            .unwrap_or_else(|| data_base.clone())
            .join(APP_NAME);
        let cache_base = dirs::cache_dir()
            .unwrap_or_else(|| data_base.join("cache"))
            .join(APP_NAME);
        Self::from_bases(data_base, config_base, cache_base)
    }

    pub fn from_root(root: impl AsRef<std::path::Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        Self::from_bases(root.clone(), root.clone(), root.join("cache"))
    }

    fn from_bases(
        data_dir: std::path::PathBuf,
        config_dir: std::path::PathBuf,
        cache_dir: std::path::PathBuf,
    ) -> Self {
        let diagnostics_dir = data_dir.join("Diagnostics");
        let settings_file = data_dir.join("settings.json");
        let music_db_file = data_dir.join("music_library.db");
        let battery_history_file = data_dir.join("battery_history.json");
        let uninstall_history_file = data_dir.join("uninstall_history.json");
        let operation_journal_file = data_dir.join("operation_journal.json");
        let lan_drop_dir = data_dir.join("LanDrop");
        let registry_backup_dir = data_dir.join("Backups");
        Self {
            data_dir,
            config_dir,
            cache_dir,
            diagnostics_dir,
            settings_file,
            music_db_file,
            battery_history_file,
            uninstall_history_file,
            operation_journal_file,
            lan_drop_dir,
            registry_backup_dir,
        }
    }

    pub fn ensure_data_dir(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)
    }

    pub fn ensure_diagnostics_dir(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.diagnostics_dir)
    }

    pub fn ensure_lan_drop_dir(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.lan_drop_dir)
    }
}
