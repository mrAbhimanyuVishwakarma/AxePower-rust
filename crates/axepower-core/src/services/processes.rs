use crate::models::CommandResult;
use std::process::{Command, Stdio};
use std::time::Instant;
use url::Url;

/// Strict URL schemes allowed to be launched via the OS shell (matches UserShellLauncher).
pub const DEFAULT_ALLOWED_SCHEMES: &[&str] = &[
    "https",
    "http",
    "ms-phone",
    "ms-windows-store",
    "ms-settings",
    "steam",
    "com.epicgames.launcher",
    "uplay",
    "battlenet",
    "goggalaxy",
    "origin",
    "ea",
];

pub fn validate_launch_uri(raw: &str, allowed_schemes: &[&str]) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty URI".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URI: {e}"))?;
    let scheme = parsed.scheme().to_ascii_lowercase();
    if !allowed_schemes
        .iter()
        .any(|s| s.eq_ignore_ascii_case(&scheme))
    {
        return Err(format!("Scheme '{scheme}' is not in the allow-list"));
    }
    if (scheme == "http" || scheme == "https") && parsed.host_str().is_none() {
        return Err("HTTP(S) URL must have a host".to_string());
    }
    Ok(parsed)
}

/// Validates and opens an allow-listed URL in the user's default browser or handler.
pub fn open_url_safe(raw: &str) -> Result<(), String> {
    let url = validate_launch_uri(raw, DEFAULT_ALLOWED_SCHEMES)?;
    open_external_target(url.as_str())
}

pub fn open_external_target(target: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", target])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to open {target}: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to open {target}: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to open {target}: {e}"))?;
        Ok(())
    }
}

/// Runs a direct executable (never via shell interpolation) and captures stdout/stderr + timing.
pub fn run_program(program: &str, args: &[&str]) -> CommandResult {
    let display = if args.is_empty() {
        program.to_string()
    } else {
        format!("{program} {}", args.join(" "))
    };
    let start = Instant::now();
    match Command::new(program).args(args).output() {
        Ok(out) => {
            let duration_ms = start.elapsed().as_millis() as u64;
            let code = out.status.code().unwrap_or(-1);
            CommandResult {
                command: display,
                exit_code: code,
                stdout: String::from_utf8_lossy(&out.stdout).to_string(),
                stderr: String::from_utf8_lossy(&out.stderr).to_string(),
                succeeded: out.status.success(),
                duration_ms,
            }
        }
        Err(err) => CommandResult::err(
            display,
            -1,
            err.to_string(),
            start.elapsed().as_millis() as u64,
        ),
    }
}

pub fn executable_exists(name: &str) -> bool {
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return true;
            }
            #[cfg(windows)]
            {
                let exe = dir.join(format!("{name}.exe"));
                if exe.is_file() {
                    return true;
                }
            }
        }
    }
    false
}
