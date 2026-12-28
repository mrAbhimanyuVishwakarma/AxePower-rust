use crate::{APP_VERSION, GITHUB_RELEASES_API};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManifest {
    pub version: String,
    pub release_notes: String,
    pub download_url: String,
    pub sha256_hex: String,
    pub published_at: String,
    pub asset_name: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedUpdateManifest {
    pub manifest: UpdateManifest,
    pub signature_base64: String,
    pub public_key_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_notes: String,
    pub html_url: String,
    pub published_at: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateDownloadState {
    pub active: bool,
    pub phase: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub verified_path: Option<PathBuf>,
    pub target_version: Option<String>,
    pub error: Option<String>,
}

impl UpdateDownloadState {
    pub fn percent(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.downloaded_bytes as f32 / self.total_bytes as f32).clamp(0.0, 1.0)
        }
    }
}

impl UpdateManifest {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
}

/// Generates a new Ed25519 keypair (base64-encoded private seed and public key).
pub fn generate_signing_keypair() -> (String, String) {
    use rand::RngCore;
    let mut seed = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut seed);
    let signing = SigningKey::from_bytes(&seed);
    let verifying = signing.verifying_key();
    (
        STANDARD.encode(signing.to_bytes()),
        STANDARD.encode(verifying.to_bytes()),
    )
}

pub fn sign_manifest(
    manifest: UpdateManifest,
    private_key_b64: &str,
) -> Result<SignedUpdateManifest, String> {
    let seed_bytes = STANDARD
        .decode(private_key_b64.trim())
        .map_err(|e| format!("Invalid private key base64: {e}"))?;
    let seed: [u8; 32] = seed_bytes
        .try_into()
        .map_err(|_| "Private key must be 32 bytes (Ed25519 seed)".to_string())?;
    let signing = SigningKey::from_bytes(&seed);
    let payload = manifest.canonical_bytes()?;
    let sig = signing.sign(&payload);
    Ok(SignedUpdateManifest {
        manifest,
        signature_base64: STANDARD.encode(sig.to_bytes()),
        public_key_base64: STANDARD.encode(signing.verifying_key().to_bytes()),
    })
}

pub fn verify_manifest(
    signed: &SignedUpdateManifest,
    expected_public_key_b64: &str,
) -> Result<(), String> {
    let pk_bytes = STANDARD
        .decode(expected_public_key_b64.trim())
        .map_err(|e| format!("Invalid public key base64: {e}"))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| "Public key must be 32 bytes".to_string())?;
    let verifying = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|e| format!("Malformed Ed25519 public key: {e}"))?;
    let sig_bytes = STANDARD
        .decode(signed.signature_base64.trim())
        .map_err(|e| format!("Invalid signature base64: {e}"))?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "Signature must be 64 bytes".to_string())?;
    let signature = Signature::from_bytes(&sig_arr);
    let payload = signed.manifest.canonical_bytes()?;
    verifying
        .verify(&payload, &signature)
        .map_err(|_| "Ed25519 signature verification FAILED — manifest may be tampered with.".to_string())
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

/// Parses `v2.1.6`, `2.1.6.42`, or `v2.1.6-build.42` into `(major, minor, patch, build)`.
pub fn parse_semver(raw: &str) -> (u64, u64, u64, u64) {
    let clean = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match clean.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (clean, None),
    };
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut build = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    if build == 0 {
        if let Some(p) = pre {
            if let Some(num) = p.rsplit('.').next().and_then(|s| s.parse::<u64>().ok()) {
                build = num;
            }
        }
    }
    (major, minor, patch, build)
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    parse_semver(candidate) > parse_semver(current)
}

/// Selects the right installer asset for the current OS and install layout.
pub fn select_best_asset(assets: &[ReleaseAsset]) -> Option<ReleaseAsset> {
    #[cfg(windows)]
    {
        assets
            .iter()
            .find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.ends_with(".exe") && n.contains("setup")
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    let n = a.name.to_ascii_lowercase();
                    n.contains("windows") && n.ends_with(".zip")
                })
            })
            .cloned()
    }
    #[cfg(not(windows))]
    {
        let installed_in_usr = std::env::current_exe()
            .map(|p| p.starts_with("/usr/bin"))
            .unwrap_or(false);
        if installed_in_usr {
            assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".deb"))
                .or_else(|| {
                    assets
                        .iter()
                        .find(|a| a.name.to_ascii_lowercase().ends_with(".tar.gz"))
                })
                .cloned()
        } else {
            assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".tar.gz"))
                .or_else(|| {
                    assets
                        .iter()
                        .find(|a| a.name.to_ascii_lowercase().ends_with(".deb"))
                })
                .cloned()
        }
    }
}

pub fn parse_sha256sums(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(hash), Some(name)) = (parts.next(), parts.next()) {
            let clean_name = name.trim_start_matches('*');
            if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                map.insert(clean_name.to_string(), hash.to_ascii_lowercase());
            }
        }
    }
    map
}

pub fn current_version_string() -> String {
    if let Some(build) = option_env!("AXEPOWER_BUILD_NUMBER") {
        if !build.is_empty() && build != "0" {
            return format!("{APP_VERSION}-build.{build}");
        }
    }
    APP_VERSION.to_string()
}

pub async fn check_latest_github_release() -> Result<UpdateCheckResult, String> {
    let current = current_version_string();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent(format!("AxePower/{current}"))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(GITHUB_RELEASES_API)
        .send()
        .await
        .map_err(|e| format!("Network error checking updates: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }
    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let tag = json["tag_name"].as_str().unwrap_or(APP_VERSION).to_string();
    let body = json["body"]
        .as_str()
        .unwrap_or("No release notes provided.")
        .to_string();
    let url = json["html_url"]
        .as_str()
        .unwrap_or("https://github.com/mrAbhimanyuVishwakarma/AxePower-rust/releases")
        .to_string();
    let published = json["published_at"].as_str().unwrap_or("").to_string();
    let assets: Vec<ReleaseAsset> = json["assets"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    Some(ReleaseAsset {
                        name: a["name"].as_str()?.to_string(),
                        download_url: a["browser_download_url"].as_str()?.to_string(),
                        size_bytes: a["size"].as_u64().unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(UpdateCheckResult {
        update_available: is_newer_version(&current, &tag),
        current_version: current,
        latest_version: tag,
        release_notes: body,
        html_url: url,
        published_at: published,
        assets,
    })
}

/// Downloads the best matching release asset, verifies its SHA-256 against SHA256SUMS.txt
/// (when published in the release), and writes live progress into `progress`.
pub async fn download_update_with_progress(
    release: &UpdateCheckResult,
    updates_dir: PathBuf,
    progress: Arc<Mutex<UpdateDownloadState>>,
) -> Result<PathBuf, String> {
    let asset = select_best_asset(&release.assets)
        .ok_or_else(|| "No matching installer asset found for this platform.".to_string())?;
    std::fs::create_dir_all(&updates_dir).map_err(|e| e.to_string())?;
    let target_path = updates_dir.join(&asset.name);
    let partial_path = updates_dir.join(format!("{}.part", asset.name));

    if let Ok(mut g) = progress.lock() {
        *g = UpdateDownloadState {
            active: true,
            phase: format!("Downloading {}...", asset.name),
            downloaded_bytes: 0,
            total_bytes: asset.size_bytes,
            verified_path: None,
            target_version: Some(release.latest_version.clone()),
            error: None,
        };
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .user_agent(format!("AxePower/{}", current_version_string()))
        .build()
        .map_err(|e| e.to_string())?;

    // Fetch SHA256SUMS.txt if present.
    let expected_sha = if let Some(sum_asset) = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
    {
        match client.get(&sum_asset.download_url).send().await {
            Ok(r) if r.status().is_success() => r
                .text()
                .await
                .ok()
                .and_then(|txt| parse_sha256sums(&txt).get(&asset.name).cloned()),
            _ => None,
        }
    } else {
        None
    };

    let mut resp = client
        .get(&asset.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download failed with HTTP {}", resp.status()));
    }
    let total = resp.content_length().unwrap_or(asset.size_bytes);
    if let Ok(mut g) = progress.lock() {
        g.total_bytes = total;
    }

    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::File::create(&partial_path)
        .await
        .map_err(|e| format!("Failed creating temp file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Stream interrupted: {e}"))?
    {
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("Disk write error: {e}"))?;
        hasher.update(&chunk);
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if let Ok(mut g) = progress.lock() {
            g.downloaded_bytes = downloaded;
        }
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    let actual_sha = hex::encode(hasher.finalize());
    if let Some(ref exp) = expected_sha {
        if !actual_sha.eq_ignore_ascii_case(exp) {
            let _ = std::fs::remove_file(&partial_path);
            let err = format!(
                "SHA-256 verification failed for {} (expected {}, got {}).",
                asset.name, exp, actual_sha
            );
            if let Ok(mut g) = progress.lock() {
                g.active = false;
                g.error = Some(err.clone());
            }
            return Err(err);
        }
    }

    std::fs::rename(&partial_path, &target_path)
        .map_err(|e| format!("Failed finalizing download: {e}"))?;

    if let Ok(mut g) = progress.lock() {
        g.active = false;
        g.phase = format!("Ready to install {}", release.latest_version);
        g.downloaded_bytes = downloaded;
        g.verified_path = Some(target_path.clone());
    }
    Ok(target_path)
}

/// Launches the verified installer in silent/auto-relaunch mode so AxePower updates
/// and restarts itself automatically. Returns Ok once the handoff process is spawned.
pub fn launch_installer_and_restart(installer_path: &Path) -> Result<(), String> {
    if !installer_path.is_file() {
        return Err(format!("Installer not found: {}", installer_path.display()));
    }
    let current_exe = std::env::current_exe().ok();

    #[cfg(windows)]
    {
        let inst_str = installer_path.to_string_lossy().to_string();
        let exe_str = current_exe
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let lower = inst_str.to_ascii_lowercase();
        if lower.ends_with(".exe") {
            // Wait 2s for current process to exit, run NSIS installer silently (/S), then relaunch AxePower.exe!
            let script = if !exe_str.is_empty() {
                format!("timeout /t 2 /nobreak >nul & \"{inst_str}\" /S & start \"\" \"{exe_str}\"")
            } else {
                format!("timeout /t 2 /nobreak >nul & \"{inst_str}\" /S")
            };
            std::process::Command::new("cmd.exe")
                .args(["/C", &script])
                .spawn()
                .map_err(|e| format!("Failed starting updater helper: {e}"))?;
            return Ok(());
        }
        Err("Unsupported Windows update artifact format.".to_string())
    }

    #[cfg(not(windows))]
    {
        let inst_str = installer_path.to_string_lossy().to_string();
        let exe_str = current_exe
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "/usr/bin/axepower".to_string());
        if inst_str.ends_with(".deb") {
            let script = format!(
                "sleep 1 && pkexec dpkg -i '{inst_str}' && nohup '{exe_str}' >/dev/null 2>&1 &"
            );
            std::process::Command::new("sh")
                .args(["-c", &script])
                .spawn()
                .map_err(|e| format!("Failed starting .deb updater: {e}"))?;
            Ok(())
        } else if inst_str.ends_with(".tar.gz") {
            let exe_dir = Path::new(&exe_str)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| ".".to_string());
            let script = format!(
                "sleep 1 && TMP=$(mktemp -d) && tar -xzf '{inst_str}' -C \"$TMP\" && \
                 SRC=$(find \"$TMP\" -maxdepth 2 -name axepower -type f | head -n1) && \
                 SIGN=$(find \"$TMP\" -maxdepth 2 -name axepower-update-signing -type f | head -n1) && \
                 if [ -n \"$SRC\" ]; then cp -f \"$SRC\" '{exe_str}' && chmod +x '{exe_str}'; fi && \
                 if [ -n \"$SIGN\" ]; then cp -f \"$SIGN\" '{exe_dir}/axepower-update-signing' && chmod +x '{exe_dir}/axepower-update-signing'; fi && \
                 rm -rf \"$TMP\" && nohup '{exe_str}' >/dev/null 2>&1 &"
            );
            std::process::Command::new("sh")
                .args(["-c", &script])
                .spawn()
                .map_err(|e| format!("Failed starting tarball updater: {e}"))?;
            Ok(())
        } else {
            Err("Unsupported Linux update artifact format.".to_string())
        }
    }
}
