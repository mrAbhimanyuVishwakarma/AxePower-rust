use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

pub const MAX_UPLOAD_BYTES: usize = 250 * 1024 * 1024; // 250 MiB
pub const MAX_NOTE_BYTES: usize = 64 * 1024; // 64 KiB
pub const AUTH_MAX_ATTEMPTS_PER_WINDOW: u32 = 12;
pub const AUTH_WINDOW: Duration = Duration::from_secs(60);

/// Generates an unguessable 192-bit bearer token for each LAN Drop session.
pub fn generate_portal_token() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Constant-time token comparison to avoid timing side-channels.
pub fn tokens_equal_ct(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Sanitizes untrusted uploaded filenames to prevent path traversal, null bytes,
/// drive letters, and reserved device names on Windows.
pub fn sanitize_upload_filename(raw: &str) -> String {
    let stripped = raw
        .replace('\0', "")
        .replace('\\', "/");
    let base = stripped
        .rsplit('/')
        .next()
        .unwrap_or("upload.bin")
        .trim()
        .trim_matches('.');
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let candidate = if cleaned.is_empty() {
        "upload.bin".to_string()
    } else {
        cleaned
    };
    let stem = candidate
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
        "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    if reserved.contains(&stem.as_str()) {
        format!("_{candidate}")
    } else {
        candidate.chars().take(180).collect()
    }
}

pub fn is_private_lan_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

pub struct AuthenticationRateLimiter {
    attempts: HashMap<IpAddr, (u32, Instant)>,
}

impl AuthenticationRateLimiter {
    pub fn new() -> Self {
        Self {
            attempts: HashMap::new(),
        }
    }

    pub fn allow(&mut self, ip: IpAddr) -> bool {
        let now = Instant::now();
        let entry = self.attempts.entry(ip).or_insert((0, now));
        if now.duration_since(entry.1) >= AUTH_WINDOW {
            *entry = (0, now);
        }
        entry.0 < AUTH_MAX_ATTEMPTS_PER_WINDOW
    }

    pub fn record_failure(&mut self, ip: IpAddr) {
        let now = Instant::now();
        let entry = self.attempts.entry(ip).or_insert((0, now));
        if now.duration_since(entry.1) >= AUTH_WINDOW {
            *entry = (1, now);
        } else {
            entry.0 += 1;
        }
    }

    pub fn record_success(&mut self, ip: IpAddr) {
        self.attempts.remove(&ip);
    }
}

impl Default for AuthenticationRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}
