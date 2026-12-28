use crate::models::CommandResult;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub struct TerminalService {
    inner: Arc<Mutex<TerminalInner>>,
}

struct TerminalInner {
    lines: Vec<String>,
    shell: String,
    cwd: String,
}

impl TerminalService {
    pub fn new() -> Self {
        let shell = if cfg!(windows) {
            "powershell".to_string()
        } else {
            std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string())
        };
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string());
        let mut lines = Vec::new();
        lines.push(format!("AxePower Console v{} — shell: {shell}", crate::APP_VERSION));
        lines.push(format!("Working directory: {cwd}"));
        lines.push("All commands AxePower runs also log here.".to_string());
        Self {
            inner: Arc::new(Mutex::new(TerminalInner { lines, shell, cwd })),
        }
    }

    pub fn lines(&self) -> Vec<String> {
        self.inner.lock().map(|g| g.lines.clone()).unwrap_or_default()
    }

    pub fn shell(&self) -> String {
        self.inner.lock().map(|g| g.shell.clone()).unwrap_or_default()
    }

    pub fn append(&self, text: impl Into<String>) {
        if let Ok(mut g) = self.inner.lock() {
            for l in text.into().lines() {
                g.lines.push(l.to_string());
            }
            if g.lines.len() > 2500 {
                let drop_n = g.lines.len() - 2500;
                g.lines.drain(0..drop_n);
            }
        }
    }

    pub fn clear(&self) {
        if let Ok(mut g) = self.inner.lock() {
            g.lines.clear();
        }
    }

    pub fn execute(&self, command: &str) -> CommandResult {
        let cmd_trim = command.trim();
        if cmd_trim.is_empty() {
            return CommandResult::ok("", "", 0);
        }
        let (shell, cwd) = self
            .inner
            .lock()
            .map(|g| (g.shell.clone(), g.cwd.clone()))
            .unwrap_or_else(|_| ("/bin/sh".to_string(), ".".to_string()));
        self.append(format!("> {cmd_trim}"));

        // Handle built-in cd so interactive directory changes stick across commands.
        if let Some(rest) = cmd_trim.strip_prefix("cd ") {
            let target = rest.trim().trim_matches('"');
            let new_path = if std::path::Path::new(target).is_absolute() {
                std::path::PathBuf::from(target)
            } else {
                std::path::PathBuf::from(&cwd).join(target)
            };
            return if new_path.is_dir() {
                let canon = std::fs::canonicalize(&new_path).unwrap_or(new_path);
                let s = canon.to_string_lossy().to_string();
                if let Ok(mut g) = self.inner.lock() {
                    g.cwd = s.clone();
                }
                self.append(format!("Moved to {s}"));
                CommandResult::ok(cmd_trim, s, 0)
            } else {
                let msg = format!("Directory not found: {target}");
                self.append(&msg);
                CommandResult::err(cmd_trim, 1, msg, 0)
            };
        }

        let start = Instant::now();
        let output = if cfg!(windows) {
            if shell.to_ascii_lowercase().contains("cmd") {
                Command::new("cmd").args(["/C", cmd_trim]).current_dir(&cwd).output()
            } else {
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", cmd_trim])
                    .current_dir(&cwd)
                    .output()
            }
        } else {
            Command::new(&shell).args(["-c", cmd_trim]).current_dir(&cwd).output()
        };

        let elapsed = start.elapsed().as_millis() as u64;
        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                if !stdout.is_empty() {
                    self.append(&stdout);
                }
                if !stderr.is_empty() {
                    self.append(format!("[stderr] {stderr}"));
                }
                let code = out.status.code().unwrap_or(-1);
                CommandResult {
                    command: cmd_trim.to_string(),
                    exit_code: code,
                    stdout,
                    stderr,
                    succeeded: out.status.success(),
                    duration_ms: elapsed,
                }
            }
            Err(e) => {
                let msg = format!("Failed to spawn shell command: {e}");
                self.append(&msg);
                CommandResult::err(cmd_trim, -1, msg, elapsed)
            }
        }
    }
}

impl Default for TerminalService {
    fn default() -> Self {
        Self::new()
    }
}
