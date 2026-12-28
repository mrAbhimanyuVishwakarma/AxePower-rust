use crate::models::{LogEntry, LogLevel};
use chrono::Utc;
use regex::Regex;
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

const MAX_IN_MEMORY_LOGS: usize = 2000;

/// Redacts sensitive tokens, Bearer headers, API keys, Windows/Linux usernames,
/// and query secrets before anything is written to disk or exported.
pub struct LogRedactor;

impl LogRedactor {
    pub fn redact(input: &str) -> String {
        static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
        let rules = RULES.get_or_init(|| {
            vec![
                (
                    Regex::new(r"(?i)(bearer\s+)[A-Za-z0-9._\-+/=]{8,}").unwrap(),
                    "${1}[REDACTED]",
                ),
                (
                    Regex::new(r"(?i)((?:token|api[_-]?key|secret|password|authorization|auth)=)[^&\s\x22\x27]{4,}").unwrap(),
                    "${1}[REDACTED]",
                ),
                (
                    Regex::new(r"(?i)(eyJ[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{10,}\.[A-Za-z0-9_\-]{5,})").unwrap(),
                    "[REDACTED_JWT]",
                ),
                (
                    Regex::new(r"(?i)(C:\\Users\\)[^\\\s/]+").unwrap(),
                    "${1}<user>",
                ),
                (
                    Regex::new(r"(/home/)[^/\s]+").unwrap(),
                    "${1}<user>",
                ),
                (
                    Regex::new(r"\b(ghp_|gho_|github_pat_)[A-Za-z0-9_]{12,}").unwrap(),
                    "[REDACTED_GH_TOKEN]",
                ),
            ]
        });

        let mut out = input.to_string();
        for (re, replacement) in rules {
            out = re.replace_all(&out, *replacement).into_owned();
        }
        out
    }
}

#[derive(Clone)]
pub struct LogService {
    inner: Arc<Mutex<LogInner>>,
}

struct LogInner {
    entries: VecDeque<LogEntry>,
    log_file: Option<PathBuf>,
}

impl LogService {
    /// In-memory log (used by tests and `--self-test` so no files are created).
    pub fn in_memory() -> Self {
        Self {
            inner: Arc::new(Mutex::new(LogInner {
                entries: VecDeque::with_capacity(256),
                log_file: None,
            })),
        }
    }

    /// Disk-backed log inside `diagnostics_dir`.
    pub fn with_directory(diagnostics_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&diagnostics_dir);
        let file = diagnostics_dir.join(format!("axepower-{}.log", Utc::now().format("%Y-%m-%d")));
        Self {
            inner: Arc::new(Mutex::new(LogInner {
                entries: VecDeque::with_capacity(256),
                log_file: Some(file),
            })),
        }
    }

    pub fn log(&self, level: LogLevel, category: impl Into<String>, message: impl Into<String>) {
        let cat = category.into();
        let clean = LogRedactor::redact(&message.into());
        let entry = LogEntry {
            timestamp: Utc::now(),
            level,
            category: cat,
            message: clean,
        };
        if let Ok(mut guard) = self.inner.lock() {
            if guard.entries.len() >= MAX_IN_MEMORY_LOGS {
                guard.entries.pop_front();
            }
            if let Some(ref path) = guard.log_file {
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
                    let _ = writeln!(
                        f,
                        "[{}] [{}] [{}] {}",
                        entry.timestamp.to_rfc3339(),
                        entry.level,
                        entry.category,
                        entry.message
                    );
                }
            }
            guard.entries.push_back(entry);
        }
    }

    pub fn info(&self, category: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Info, category, message);
    }

    pub fn warn(&self, category: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Warning, category, message);
    }

    pub fn error(&self, category: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Error, category, message);
    }

    pub fn debug(&self, category: impl Into<String>, message: impl Into<String>) {
        self.log(LogLevel::Debug, category, message);
    }

    pub fn entries(&self) -> Vec<LogEntry> {
        self.inner
            .lock()
            .map(|g| g.entries.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.entries.clear();
        }
    }

    pub fn export_redacted_text(&self) -> String {
        self.entries()
            .into_iter()
            .map(|e| {
                format!(
                    "[{}] [{}] [{}] {}",
                    e.timestamp.format("%Y-%m-%d %H:%M:%S"),
                    e.level,
                    e.category,
                    LogRedactor::redact(&e.message)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn log_file_path(&self) -> Option<PathBuf> {
        self.inner.lock().ok().and_then(|g| g.log_file.clone())
    }
}

impl Default for LogService {
    fn default() -> Self {
        Self::in_memory()
    }
}
