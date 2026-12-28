use anyhow::{bail, Context, Result};
use axepower_core::services::updater::{
    generate_signing_keypair, sha256_file_hex, sign_manifest, verify_manifest,
    SignedUpdateManifest, UpdateManifest,
};
use chrono::Utc;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else {
        print_usage();
        return Ok(());
    };

    match cmd {
        "keygen" => {
            let (priv_b64, pub_b64) = generate_signing_keypair();
            if let Some(out_dir) = args.get(1) {
                let dir = PathBuf::from(out_dir);
                fs::create_dir_all(&dir)?;
                fs::write(dir.join("ed25519.private.b64"), format!("{priv_b64}\n"))?;
                fs::write(dir.join("ed25519.public.b64"), format!("{pub_b64}\n"))?;
                println!("Wrote Ed25519 keypair to {}", dir.display());
            } else {
                println!("PRIVATE_KEY_B64={priv_b64}");
                println!("PUBLIC_KEY_B64={pub_b64}");
            }
        }
        "hash" => {
            let path = args.get(1).context("Usage: hash <file>")?;
            let hex = sha256_file_hex(&PathBuf::from(path)).map_err(anyhow::Error::msg)?;
            println!("{hex}");
        }
        "sign" => {
            if args.len() < 6 {
                bail!("Usage: sign <private-key-file> <version> <download-url> <artifact-path> <out-manifest.json> [notes]");
            }
            let priv_b64 = fs::read_to_string(&args[1])?;
            let version = args[2].clone();
            let download_url = args[3].clone();
            let artifact = PathBuf::from(&args[4]);
            let out_file = PathBuf::from(&args[5]);
            let notes = args.get(6).cloned().unwrap_or_default();
            let sha256_hex = sha256_file_hex(&artifact).map_err(anyhow::Error::msg)?;
            let size_bytes = fs::metadata(&artifact)?.len();
            let asset_name = artifact
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();

            let manifest = UpdateManifest {
                version,
                release_notes: notes,
                download_url,
                sha256_hex,
                published_at: Utc::now().to_rfc3339(),
                asset_name,
                size_bytes,
            };
            let signed = sign_manifest(manifest, &priv_b64).map_err(anyhow::Error::msg)?;
            fs::write(&out_file, serde_json::to_string_pretty(&signed)?)?;
            println!("Signed manifest written to {}", out_file.display());
        }
        "verify" => {
            if args.len() < 3 {
                bail!("Usage: verify <public-key-file> <signed-manifest.json>");
            }
            let pub_b64 = fs::read_to_string(&args[1])?;
            let raw = fs::read_to_string(&args[2])?;
            let signed: SignedUpdateManifest = serde_json::from_str(&raw)?;
            verify_manifest(&signed, &pub_b64).map_err(anyhow::Error::msg)?;
            println!(
                "VALID: AxePower {} ({}, {} bytes, sha256={})",
                signed.manifest.version,
                signed.manifest.asset_name,
                signed.manifest.size_bytes,
                signed.manifest.sha256_hex
            );
        }
        _ => print_usage(),
    }
    Ok(())
}

fn print_usage() {
    println!("axepower-update-signing v{}", axepower_core::APP_VERSION);
    println!("Commands:");
    println!("  keygen [out-dir]");
    println!("  hash <file>");
    println!("  sign <private-key-file> <version> <download-url> <artifact-path> <out-manifest.json> [notes]");
    println!("  verify <public-key-file> <signed-manifest.json>");
}
