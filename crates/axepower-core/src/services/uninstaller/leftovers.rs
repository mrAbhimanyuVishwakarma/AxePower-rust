use crate::models::{InstalledApplication, LeftoverConfidence, LeftoverItem};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use walkdir::WalkDir;

const NOISE_WORDS: &[&str] = &[
    "x64", "x86", "amd64", "64-bit", "32-bit", "setup", "installer", "inc", "llc", "corp",
    "corporation", "ltd", "software", "desktop", "app", "edition", "windows", "the", "for",
];

/// Normalizes an application or publisher name for leftover matching.
pub fn normalize_app_name(raw: &str) -> String {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in raw.chars() {
        if ch.is_alphanumeric() {
            cur.push(ch.to_ascii_lowercase());
        } else if !cur.is_empty() {
            if !NOISE_WORDS.contains(&cur.as_str()) && cur.len() > 1 {
                tokens.push(cur.clone());
            }
            cur.clear();
        }
    }
    if !cur.is_empty() && !NOISE_WORDS.contains(&cur.as_str()) && cur.len() > 1 {
        tokens.push(cur);
    }
    tokens.join(" ")
}

/// Sift4 approximate string distance (matching AxePower.Core.Services.Uninstaller.Leftovers.Sift4).
pub fn sift4_distance(s1: &str, s2: &str, max_offset: usize) -> usize {
    let a: Vec<char> = s1.chars().collect();
    let b: Vec<char> = s2.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut c1 = 0usize;
    let mut c2 = 0usize;
    let mut lcss = 0usize;
    let mut local_cs = 0usize;
    while c1 < a.len() && c2 < b.len() {
        if a[c1] == b[c2] {
            local_cs += 1;
        } else {
            lcss += local_cs;
            local_cs = 0;
            if c1 != c2 {
                c1 = c1.max(c2);
                c2 = c1;
            }
            for i in 0..max_offset {
                if c1 + i < a.len() && a[c1 + i] == b[c2] {
                    c1 += i;
                    local_cs += 1;
                    break;
                }
                if c2 + i < b.len() && a[c1] == b[c2 + i] {
                    c2 += i;
                    local_cs += 1;
                    break;
                }
            }
        }
        c1 += 1;
        c2 += 1;
    }
    lcss += local_cs;
    a.len().max(b.len()).saturating_sub(lcss)
}

pub fn sift4_similarity(a: &str, b: &str) -> f32 {
    let max_len = a.chars().count().max(b.chars().count());
    if max_len == 0 {
        return 1.0;
    }
    let dist = sift4_distance(a, b, 5);
    (1.0 - dist as f32 / max_len as f32).clamp(0.0, 1.0)
}

pub fn is_protected_path(path: &Path) -> bool {
    let low = path.to_string_lossy().to_ascii_lowercase().replace('/', "\\");
    let win_protected = [
        "c:\\windows",
        "c:\\program files\\windows",
        "c:\\program files (x86)\\windows",
        "c:\\program files\\microsoft",
        "c:\\system volume information",
    ];
    if win_protected.iter().any(|p| low == *p || low.starts_with(&format!("{p}\\"))) {
        return true;
    }
    let unix_raw = path.to_string_lossy();
    let unix_protected = ["/bin", "/sbin", "/usr", "/lib", "/etc", "/boot", "/proc", "/sys", "/dev"];
    unix_protected.iter().any(|p| unix_raw == *p)
}

pub fn scan_leftovers_in_roots(app: &InstalledApplication, roots: &[PathBuf]) -> Vec<LeftoverItem> {
    let norm_name = normalize_app_name(&app.display_name);
    let norm_pub = normalize_app_name(&app.publisher);
    if norm_name.len() < 3 {
        return Vec::new();
    }
    let compact_name: String = norm_name.chars().filter(|c| !c.is_whitespace()).collect();
    let mut found = Vec::new();

    for root in roots {
        if !root.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if is_protected_path(&p) {
                continue;
            }
            let dir_name = entry.file_name().to_string_lossy().to_string();
            let norm_dir = normalize_app_name(&dir_name);
            let compact_dir: String = norm_dir.chars().filter(|c| !c.is_whitespace()).collect();
            if compact_dir.len() < 3 {
                continue;
            }

            let (score, reason) = if compact_dir == compact_name {
                (0.95f32, "Exact normalized app name match")
            } else if compact_dir.contains(&compact_name) && compact_name.len() >= 4 {
                (0.82f32, "Folder name contains normalized app name")
            } else {
                let sim = sift4_similarity(&compact_dir, &compact_name);
                if sim >= 0.80 {
                    (sim * 0.9, "High Sift4 similarity match")
                } else if !norm_pub.is_empty() && norm_dir == norm_pub && norm_pub.len() >= 5 {
                    (0.55f32, "Publisher folder match (verify before deleting)")
                } else {
                    continue;
                }
            };

            let confidence = if score >= 0.90 {
                LeftoverConfidence::Verified
            } else if score >= 0.78 {
                LeftoverConfidence::High
            } else if score >= 0.60 {
                LeftoverConfidence::Medium
            } else {
                LeftoverConfidence::Low
            };

            let size_bytes = if p.is_dir() {
                WalkDir::new(&p)
                    .max_depth(3)
                    .into_iter()
                    .take(2000)
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
                    .sum()
            } else {
                p.metadata().map(|m| m.len()).unwrap_or(0)
            };

            found.push(LeftoverItem {
                id: Uuid::new_v4().to_string(),
                path: p.to_string_lossy().to_string(),
                kind: if p.is_dir() { "Folder" } else { "File" }.to_string(),
                size_bytes,
                confidence,
                confidence_score: score,
                reason: reason.to_string(),
                selected: matches!(confidence, LeftoverConfidence::High | LeftoverConfidence::Verified),
                is_protected: false,
            });
        }
    }

    found.sort_by(|a, b| {
        b.confidence_score
            .partial_cmp(&a.confidence_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}
