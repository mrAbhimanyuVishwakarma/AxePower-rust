use axepower_core::models::{
    AppRule, AppSettings, InstalledApplication, LyricLine, PowerMode, PowerStatusInfo,
    PowerTimerAction, RepeatMode, Routine, RoutineAction, RoutineActionKind, RoutineCondition,
    RoutineConditionKind, RoutineMatch, Track, UninstallOutcome, ApplicationType,
};
use axepower_core::services::{
    accounts::{initials_for, validate_username},
    auto_switch::AutoSwitchService,
    lan_drop::{
        security::{
            generate_portal_token, sanitize_upload_filename, tokens_equal_ct,
            AuthenticationRateLimiter,
        },
        LanDropService,
    },
    music::{
        library::LibraryDatabase,
        lyrics::{active_lyric_index, parse_lrc},
        palette::extract_palette_from_rgb,
        MusicPlayerService, PlaybackQueue,
    },
    power_plan::PowerPlanCatalog,
    power_timer::PowerTimerService,
    processes::validate_launch_uri,
    routines::{RoutineEngine, RoutineEvent, RoutineWorldSnapshot},
    skins::{hex, SkinCatalog},
    software_hub::{is_valid_winget_id, SoftwareCatalog},
    uninstaller::{
        detect_uninstaller_kind, interpret_exit_code,
        leftovers::{is_protected_path, normalize_app_name, scan_leftovers_in_roots, sift4_similarity},
        treemap::compute_treemap,
    },
    updater::{
        generate_signing_keypair, is_newer_version, sign_manifest, verify_manifest, UpdateManifest,
    },
    LogRedactor, LogService, SettingsService,
};
use chrono::{Duration, NaiveTime, Utc};
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

#[test]
fn all_shipped_skins_compile() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let skins_dir = manifest_dir.join("../../skins");
    let catalog = SkinCatalog::load(&[skins_dir]);
    assert!(
        catalog.all().len() >= 35,
        "expected shipped skins, got {}",
        catalog.all().len()
    );
    let dark = catalog.find("dark");
    assert!(!dark.is_light);
    assert_eq!(dark.id, "dark");
    let light = catalog.find("light");
    assert!(light.is_light);
    let glass = catalog.find("glass");
    assert!(glass.uses_acrylic);
    assert!(glass.has_rim);
    assert!(glass.sheen_percent > 0);
}

#[test]
fn hex_color_math_and_contrast() {
    assert_eq!(hex::normalize("#abc", "t").unwrap(), "#FFAABBCC");
    assert_eq!(hex::normalize("112233", "t").unwrap(), "#FF112233");
    assert_eq!(hex::text_on("#FFFFFF"), "#FF000000");
    assert_eq!(hex::text_on("#090A0D"), "#FFFFFFFF");
    assert!(hex::contrast_ratio("#FFFFFF", "#000000") > 20.0);
    assert_eq!(hex::over("#80FFFFFF", "#FF000000").len(), 9);
}

#[test]
fn settings_atomic_save_and_null_repair() {
    let tmp = tempfile::tempdir().unwrap();
    let log = LogService::in_memory();
    let svc = SettingsService::new(tmp.path(), log.clone());
    // Fresh install defaults stay conservative.
    let fresh = svc.get();
    assert_eq!(fresh.first_run_completed, Some(false));
    assert!(!fresh.auto_switch_enabled);
    assert!(!fresh.start_with_windows);

    // Inject explicit nulls and verify repair falls back safely.
    let broken_json = r#"{
        "schemaVersion": 2,
        "firstRunCompleted": null,
        "pluggedInMode": "Beast",
        "music": null,
        "lowBatteryThresholdPercent": 200,
        "skinId": ""
    }"#;
    std::fs::write(tmp.path().join("settings.json"), broken_json).unwrap();
    let repaired = SettingsService::new(tmp.path(), log).get();
    assert_eq!(repaired.first_run_completed, None);
    assert_eq!(repaired.plugged_in_mode, PowerMode::Beast);
    assert_eq!(repaired.low_battery_threshold_percent, 80);
    assert_eq!(repaired.skin_id, "dark");
}

#[test]
fn log_redactor_strips_secrets_and_usernames() {
    let raw = r"Bearer abcdef123456789 token=supersecret C:\Users\Abhimanyu\file /home/alice/doc eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signature123";
    let clean = LogRedactor::redact(raw);
    assert!(!clean.contains("abcdef123456789"));
    assert!(!clean.contains("supersecret"));
    assert!(!clean.contains("Abhimanyu"));
    assert!(!clean.contains("/home/alice"));
    assert!(!clean.contains("signature123"));
    assert!(clean.contains("[REDACTED]"));
    assert!(clean.contains("<user>"));
}

#[test]
fn power_plan_catalog_guids_unique() {
    assert_eq!(PowerPlanCatalog::ALL.len(), 4);
    for plan in &PowerPlanCatalog::ALL {
        assert_eq!(PowerPlanCatalog::for_guid(plan.guid).unwrap().mode, plan.mode);
    }
}

#[test]
fn auto_switch_rules_and_hysteresis() {
    let mut settings = AppSettings::default();
    settings.auto_switch_enabled = true;
    settings.plugged_in_mode = PowerMode::Smart;
    settings.unplugged_mode = PowerMode::Eco;
    settings.low_battery_rule_enabled = true;
    settings.low_battery_threshold_percent = 25;
    settings.low_battery_mode = PowerMode::Eco;
    settings.switch_delay_seconds = 5;
    settings.app_rules_enabled = true;
    settings.app_rules = vec![AppRule {
        executable_name: "cyberpunk2077.exe".into(),
        target_mode: PowerMode::Beast,
    }];

    let battery_power = PowerStatusInfo {
        is_plugged_in: false,
        has_battery: true,
        battery_percentage: 20,
        ..Default::default()
    };

    // App rule wins even on battery.
    let d_app = AutoSwitchService::evaluate_desired(
        &settings,
        &battery_power,
        &["Cyberpunk2077.exe".to_string()],
    );
    assert_eq!(d_app.target_mode, PowerMode::Beast);

    // Without app running, hysteresis delays switch until 5s have passed.
    let mut svc = AutoSwitchService::new();
    let t0 = Utc::now();
    assert!(svc.tick(&settings, &battery_power, PowerMode::Smart, &[], t0).is_none());
    assert!(svc
        .tick(
            &settings,
            &battery_power,
            PowerMode::Smart,
            &[],
            t0 + Duration::seconds(3)
        )
        .is_none());
    let fired = svc.tick(
        &settings,
        &battery_power,
        PowerMode::Smart,
        &[],
        t0 + Duration::seconds(6),
    );
    assert_eq!(fired.unwrap().target_mode, PowerMode::Eco);
}

#[test]
fn routine_engine_midnight_wrap_and_undo() {
    let routine = Routine {
        name: "Night Quiet".into(),
        enabled: true,
        match_mode: RoutineMatch::All,
        conditions: vec![RoutineCondition {
            kind: RoutineConditionKind::TimeBetween,
            from: "23:00".into(),
            to: "07:00".into(),
            ..Default::default()
        }],
        actions: vec![RoutineAction {
            kind: RoutineActionKind::SetPowerMode,
            mode: PowerMode::Eco,
            ..Default::default()
        }],
        undo_when_it_ends: true,
        ..Default::default()
    };
    assert!(routine.problems().is_empty());

    let power = PowerStatusInfo::default();
    let mut engine = RoutineEngine::new();
    let late = RoutineWorldSnapshot {
        power: &power,
        now_time: NaiveTime::from_hms_opt(23, 30, 0).unwrap(),
        running_apps: &[],
        current_mode: PowerMode::Smart,
    };
    let evs = engine.tick(std::slice::from_ref(&routine), &late);
    assert!(matches!(
        evs.first(),
        Some(RoutineEvent::SetPowerMode { mode: PowerMode::Eco, .. })
    ));

    let noon = RoutineWorldSnapshot {
        power: &power,
        now_time: NaiveTime::from_hms_opt(12, 0, 0).unwrap(),
        running_apps: &[],
        current_mode: PowerMode::Eco,
    };
    let undo = engine.tick(std::slice::from_ref(&routine), &noon);
    assert!(matches!(
        undo.first(),
        Some(RoutineEvent::RestorePowerMode { mode: PowerMode::Smart, .. })
    ));
}

#[test]
fn power_timer_lifecycle() {
    let timer = PowerTimerService::new();
    timer.start(PowerTimerAction::Sleep, 10);
    assert!(timer.state().active);
    timer.pause_toggle();
    assert!(timer.state().paused);
    timer.cancel();
    assert!(!timer.state().active);
}

#[test]
fn music_queue_sqlite_lyrics_and_palette() {
    let mut q = PlaybackQueue::new();
    let t1 = Track { id: "1".into(), title: "One".into(), artist: "A".into(), path_or_url: "/a.mp3".into(), ..Default::default() };
    let t2 = Track { id: "2".into(), title: "Two".into(), artist: "B".into(), path_or_url: "/b.mp3".into(), ..Default::default() };
    q.set_tracks(vec![t1.clone(), t2.clone()], 0);
    assert_eq!(q.advance(RepeatMode::All, false).unwrap().id, "2");
    assert_eq!(q.advance(RepeatMode::All, false).unwrap().id, "1");
    assert_eq!(q.advance(RepeatMode::One, false).unwrap().id, "1");

    let conn = LibraryDatabase::open_in_memory().unwrap();
    LibraryDatabase::upsert_track(&conn, &t1).unwrap();
    LibraryDatabase::upsert_track(&conn, &t2).unwrap();
    assert_eq!(LibraryDatabase::list_tracks(&conn, "Two").unwrap().len(), 1);
    let pid = LibraryDatabase::create_playlist(&conn, "Focus", "Chill coding").unwrap();
    assert!(pid > 0);
    assert_eq!(LibraryDatabase::list_playlists(&conn).unwrap().len(), 1);
    LibraryDatabase::record_play(&conn, &t1).unwrap();
    assert_eq!(LibraryDatabase::recent_plays(&conn, 5).unwrap().len(), 1);

    let lrc = "[00:10.50]First line\n[00:25.00]Second line";
    let parsed: Vec<LyricLine> = parse_lrc(lrc);
    assert_eq!(parsed.len(), 2);
    assert_eq!(active_lyric_index(&parsed, 12.0), Some(0));
    assert_eq!(active_lyric_index(&parsed, 30.0), Some(1));

    let rgb = [200u8, 60, 80].repeat(16);
    let pal = extract_palette_from_rgb(&rgb);
    assert!(pal.primary_hex.starts_with("#FF"));
}

#[test]
fn lan_drop_security_and_live_http_roundtrip() {
    let tok = generate_portal_token();
    assert!(tok.len() >= 24);
    assert!(tokens_equal_ct(&tok, &tok));
    assert!(!tokens_equal_ct(&tok, "wrong"));
    assert_eq!(sanitize_upload_filename("../../etc/passwd"), "passwd");
    assert_eq!(sanitize_upload_filename("CON.txt"), "_CON.txt");

    let ip = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));
    let mut lim = AuthenticationRateLimiter::new();
    for _ in 0..12 {
        assert!(lim.allow(ip));
        lim.record_failure(ip);
    }
    assert!(!lim.allow(ip));
    lim.record_success(ip);
    assert!(lim.allow(ip));

    let rt = tokio::runtime::Runtime::new().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let log = LogService::in_memory();
    let music = MusicPlayerService::new(log.clone());
    let lan = LanDropService::new(tmp.path().to_path_buf(), music, log);
    let status = lan.start(rt.handle(), 0).unwrap();
    assert!(status.running);
    let port: u16 = status.bind_addr.rsplit(':').next().unwrap().parse().unwrap();

    rt.block_on(async {
        let client = reqwest::Client::new();
        // Unauthorized request must return 401.
        let unauth = client
            .get(format!("http://127.0.0.1:{port}/api/status"))
            .send()
            .await
            .unwrap();
        assert_eq!(unauth.status().as_u16(), 401);

        // Add note with valid token.
        let note_res = client
            .post(format!("http://127.0.0.1:{port}/api/notes"))
            .header("x-axepower-token", &status.token)
            .json(&serde_json::json!({ "text": "hello from phone" }))
            .send()
            .await
            .unwrap();
        assert_eq!(note_res.status().as_u16(), 200);

        let st: serde_json::Value = client
            .get(format!("http://127.0.0.1:{port}/api/status"))
            .header("x-axepower-token", &status.token)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(st["notes"][0]["text"], "hello from phone");
    });

    lan.stop();
}

#[test]
fn software_catalog_and_uninstaller_and_treemap() {
    let catalog = SoftwareCatalog::create_default(None);
    assert!(!catalog.items().is_empty());
    assert!(catalog.rejected().is_empty(), "rejected: {:?}", catalog.rejected());
    assert!(is_valid_winget_id("Valve.Steam"));
    assert!(!is_valid_winget_id("--evil"));
    assert!(validate_launch_uri("https://example.com", &["https"]).is_ok());
    assert!(validate_launch_uri("javascript:alert(1)", &["https"]).is_err());

    assert_eq!(normalize_app_name("Example App x64 Inc."), "example");
    assert!(sift4_similarity("spotify", "spotfy") > 0.75);
    assert!(is_protected_path(Path::new("/usr")));
    assert_eq!(interpret_exit_code(3010), UninstallOutcome::RebootRequired);
    assert_eq!(
        detect_uninstaller_kind("msiexec /x {ABC}", ApplicationType::Win32),
        axepower_core::models::UninstallerKind::Msi
    );

    let tmp = tempfile::tempdir().unwrap();
    let app_dir = tmp.path().join("MyCoolApp");
    std::fs::create_dir_all(&app_dir).unwrap();
    std::fs::write(app_dir.join("cache.dat"), b"123456").unwrap();
    let app = InstalledApplication {
        display_name: "MyCoolApp".into(),
        publisher: "CoolCorp".into(),
        ..Default::default()
    };
    let leftovers = scan_leftovers_in_roots(&app, &[tmp.path().to_path_buf()]);
    assert_eq!(leftovers.len(), 1);
    assert_eq!(leftovers[0].size_bytes, 6);

    let rects = compute_treemap(&[("A".into(), 60.0), ("B".into(), 40.0)], 100.0, 50.0);
    assert_eq!(rects.len(), 2);
    let area: f32 = rects.iter().map(|r| r.w * r.h).sum();
    assert!((area - 5000.0).abs() < 1.0);
}

#[test]
fn ed25519_update_manifest_sign_verify_and_tamper_check() {
    let (priv_b64, pub_b64) = generate_signing_keypair();
    let manifest = UpdateManifest {
        version: "2.2.0".into(),
        release_notes: "Rust remake release".into(),
        download_url: "https://example.com/setup.exe".into(),
        sha256_hex: "deadbeef".into(),
        published_at: "2026-12-28T00:00:00Z".into(),
        asset_name: "AxePower-2.2.0-Setup.exe".into(),
        size_bytes: 1024,
    };
    let mut signed = sign_manifest(manifest, &priv_b64).unwrap();
    assert!(verify_manifest(&signed, &pub_b64).is_ok());

    signed.manifest.version = "9.9.9".into();
    assert!(verify_manifest(&signed, &pub_b64).is_err());

    assert!(is_newer_version("2.1.6", "v2.2.0"));
    assert!(is_newer_version("2.1.6", "v2.1.6-build.1"));
    assert!(is_newer_version("2.1.6-build.1", "v2.1.6-build.2"));
    assert!(is_newer_version("2.1.6-build.9", "v2.1.7"));
    assert!(!is_newer_version("2.1.6", "2.1.6"));
    assert!(!is_newer_version("2.1.6-build.5", "v2.1.6-build.5"));

    let sum_text = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  AxePower-v2.1.6-Windows-Setup.exe\n";
    let parsed = axepower_core::services::updater::parse_sha256sums(sum_text);
    assert_eq!(
        parsed.get("AxePower-v2.1.6-Windows-Setup.exe").map(String::as_str),
        Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    );
}

#[test]
fn username_rules_and_initials() {
    assert!(validate_username("abhi_dev").is_ok());
    assert!(validate_username("admin").is_err());
    assert!(validate_username("ab").is_err());
    assert_eq!(initials_for("Abhimanyu Vishwakarma"), "AV");
}
