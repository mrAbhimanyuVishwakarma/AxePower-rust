use crate::models::AppSettings;
use crate::services::LogService;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Persistent JSON settings manager with atomic writes and defensive null/invalid repair.
#[derive(Clone)]
pub struct SettingsService {
    settings_path: PathBuf,
    settings: Arc<Mutex<AppSettings>>,
    log: LogService,
}

impl SettingsService {
    pub fn new(settings_dir: impl AsRef<Path>, log: LogService) -> Self {
        let dir = settings_dir.as_ref();
        let settings_path = dir.join("settings.json");
        let loaded = Self::load_from_path(&settings_path, &log);
        Self {
            settings_path,
            settings: Arc::new(Mutex::new(loaded)),
            log,
        }
    }

    /// Read-only view used by `--self-test` so it never creates or touches user files.
    pub fn read_only(settings_dir: impl AsRef<Path>, log: LogService) -> Self {
        let dir = settings_dir.as_ref();
        let settings_path = dir.join("settings.json");
        let loaded = if settings_path.exists() {
            Self::load_from_path(&settings_path, &log)
        } else {
            AppSettings::create_for_new_install()
        };
        Self {
            settings_path,
            settings: Arc::new(Mutex::new(loaded)),
            log,
        }
    }

    pub fn path(&self) -> &Path {
        &self.settings_path
    }

    pub fn get(&self) -> AppSettings {
        self.settings.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn update<F: FnOnce(&mut AppSettings)>(&self, f: F) -> Result<AppSettings> {
        let mut guard = self
            .settings
            .lock()
            .map_err(|_| anyhow::anyhow!("Settings lock poisoned"))?;
        f(&mut guard);
        guard.repair_invariants();
        let snapshot = guard.clone();
        drop(guard);
        self.save_snapshot(&snapshot)?;
        Ok(snapshot)
    }

    pub fn save(&self, new_settings: AppSettings) -> Result<()> {
        let mut s = new_settings;
        s.repair_invariants();
        self.save_snapshot(&s)?;
        if let Ok(mut guard) = self.settings.lock() {
            *guard = s;
        }
        Ok(())
    }

    pub fn reset_to_defaults(&self) -> Result<AppSettings> {
        let defaults = AppSettings::default();
        self.save(defaults.clone())?;
        Ok(defaults)
    }

    fn save_snapshot(&self, settings: &AppSettings) -> Result<()> {
        if let Some(parent) = self.settings_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}", parent.display()))?;
        }
        let json = serde_json::to_string_pretty(settings)?;
        let tmp = self.settings_path.with_extension("json.tmp");
        fs::write(&tmp, json.as_bytes())
            .with_context(|| format!("Failed to write {}", tmp.display()))?;
        fs::rename(&tmp, &self.settings_path).with_context(|| {
            format!(
                "Failed to atomically replace {}",
                self.settings_path.display()
            )
        })?;
        Ok(())
    }

    fn load_from_path(path: &Path, log: &LogService) -> AppSettings {
        if !path.exists() {
            return AppSettings::create_for_new_install();
        }
        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                log.warn("Settings", format!("Failed reading {}: {err}", path.display()));
                return AppSettings::default();
            }
        };
        // Strip explicit JSON null values on object keys so serde falls back to field defaults
        // instead of failing deserialization (matching AxePower's JsonNullRepairTests).
        let repaired = match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(mut v) => {
                strip_nulls(&mut v);
                serde_json::from_value::<AppSettings>(v)
            }
            Err(err) => {
                log.warn(
                    "Settings",
                    format!("Corrupt settings.json ({err}); backing up and using defaults."),
                );
                let backup = path.with_extension("json.corrupt.bak");
                let _ = fs::copy(path, backup);
                return AppSettings::default();
            }
        };
        match repaired {
            Ok(mut s) => {
                s.repair_invariants();
                s
            }
            Err(err) => {
                log.warn(
                    "Settings",
                    format!("Settings schema mismatch ({err}); using defaults."),
                );
                AppSettings::default()
            }
        }
    }
}

fn strip_nulls(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            // Preserve firstRunCompleted == null since null means legacy existing user.
            map.retain(|k, v| !(v.is_null() && k != "firstRunCompleted"));
            for v in map.values_mut() {
                strip_nulls(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr.iter_mut() {
                strip_nulls(v);
            }
        }
        _ => {}
    }
}
