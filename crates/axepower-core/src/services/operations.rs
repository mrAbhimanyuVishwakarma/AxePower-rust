use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionConfirmation {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub details: Vec<String>,
    pub risk: RiskLevel,
    pub reversible: bool,
    pub command_preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationRecord {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub category: String,
    pub action: String,
    pub succeeded: bool,
    pub summary: String,
    pub rollback_hint: Option<String>,
}

#[derive(Clone)]
pub struct OperationJournal {
    path: Option<PathBuf>,
    records: Arc<Mutex<Vec<OperationRecord>>>,
}

impl OperationJournal {
    pub fn in_memory() -> Self {
        Self {
            path: None,
            records: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn with_file(path: PathBuf) -> Self {
        let loaded = if path.is_file() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<Vec<OperationRecord>>(&s).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        Self {
            path: Some(path),
            records: Arc::new(Mutex::new(loaded)),
        }
    }

    pub fn record(
        &self,
        category: impl Into<String>,
        action: impl Into<String>,
        succeeded: bool,
        summary: impl Into<String>,
        rollback_hint: Option<String>,
    ) -> OperationRecord {
        let rec = OperationRecord {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            category: category.into(),
            action: action.into(),
            succeeded,
            summary: summary.into(),
            rollback_hint,
        };
        if let Ok(mut guard) = self.records.lock() {
            guard.push(rec.clone());
            if guard.len() > 500 {
                let drain = guard.len() - 500;
                guard.drain(0..drain);
            }
            if let Some(ref p) = self.path {
                if let Some(parent) = p.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if let Ok(json) = serde_json::to_string_pretty(&*guard) {
                    let _ = fs::write(p, json);
                }
            }
        }
        rec
    }

    pub fn list(&self) -> Vec<OperationRecord> {
        self.records
            .lock()
            .map(|g| g.iter().rev().cloned().collect())
            .unwrap_or_default()
    }
}

pub fn confirmation_for(action_id: &str) -> ActionConfirmation {
    match action_id {
        "debloat_win11" => ActionConfirmation {
            id: action_id.to_string(),
            title: "Run Win11Debloat (third-party script)".to_string(),
            summary: "Downloads and launches Raphire's Win11Debloat PowerShell script with administrator privileges.".to_string(),
            details: vec![
                "This is a third-party script outside AxePower's source code.".to_string(),
                "AxePower cannot enumerate or automatically undo every change it makes.".to_string(),
                "Create a System Restore Point first if you are unsure.".to_string(),
            ],
            risk: RiskLevel::High,
            reversible: false,
            command_preview: Some("powershell -ExecutionPolicy Bypass -Command \"& ([scriptblock]::Create((irm 'https://debloat.raphi.re/'))) \"".to_string()),
        },
        "debloat_winutil" => ActionConfirmation {
            id: action_id.to_string(),
            title: "Run Chris Titus Tech WinUtil (third-party script)".to_string(),
            summary: "Launches WinUtil in an elevated PowerShell window.".to_string(),
            details: vec![
                "Third-party interactive utility with system tweaking options.".to_string(),
                "Review every checkbox inside WinUtil before applying.".to_string(),
            ],
            risk: RiskLevel::High,
            reversible: false,
            command_preview: Some("powershell -ExecutionPolicy Bypass -Command \"irm https://christitus.com/win | iex\"".to_string()),
        },
        "clean_cache" => ActionConfirmation {
            id: action_id.to_string(),
            title: "Clean selected temporary files".to_string(),
            summary: "Removes verified temporary cache files outside protected OS directories.".to_string(),
            details: vec![
                "Files currently locked by running apps are skipped safely.".to_string(),
                "Protected system folders are never touched.".to_string(),
            ],
            risk: RiskLevel::Low,
            reversible: false,
            command_preview: None,
        },
        "uninstall_batch" => ActionConfirmation {
            id: action_id.to_string(),
            title: "Uninstall selected applications".to_string(),
            summary: "Runs each application's native uninstaller and optionally scans leftovers.".to_string(),
            details: vec![
                "Protected system components are blocked automatically.".to_string(),
                "Registry backup is saved before cleaning Windows uninstall entries.".to_string(),
            ],
            risk: RiskLevel::Medium,
            reversible: false,
            command_preview: None,
        },
        _ => ActionConfirmation {
            id: action_id.to_string(),
            title: "Confirm action".to_string(),
            summary: "Review this action before continuing.".to_string(),
            details: Vec::new(),
            risk: RiskLevel::Medium,
            reversible: true,
            command_preview: None,
        },
    }
}
