pub mod portal;
pub mod security;

use crate::services::lan_drop::portal::LAN_DROP_PORTAL_HTML;
use crate::services::lan_drop::security::{
    generate_portal_token, sanitize_upload_filename, tokens_equal_ct,
    AuthenticationRateLimiter, MAX_NOTE_BYTES,
};
use crate::services::music::MusicPlayerService;
use crate::services::telemetry::format_bytes;
use crate::services::LogService;
use axum::body::Body;
use axum::extract::{ConnectInfo, Multipart, Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedFileEntry {
    pub name: String,
    pub size_bytes: u64,
    pub size_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanDropNote {
    pub text: String,
    pub sender: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanDropStatus {
    pub running: bool,
    pub bind_addr: String,
    pub url: String,
    pub token: String,
    pub shared_dir: String,
    pub files: Vec<SharedFileEntry>,
    pub notes: Vec<LanDropNote>,
    pub last_error: Option<String>,
}

struct LanDropState {
    token: String,
    shared_dir: PathBuf,
    notes: Mutex<Vec<LanDropNote>>,
    limiter: Mutex<AuthenticationRateLimiter>,
    music: MusicPlayerService,
    log: LogService,
}

#[derive(Deserialize)]
struct TokenQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
struct NoteBody {
    text: String,
}

#[derive(Clone)]
pub struct LanDropService {
    inner: Arc<Mutex<LanDropHandle>>,
    shared_dir: PathBuf,
    music: MusicPlayerService,
    log: LogService,
}

struct LanDropHandle {
    running: bool,
    bind_addr: String,
    url: String,
    token: String,
    notes: Arc<Mutex<Vec<LanDropNote>>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    last_error: Option<String>,
}

impl LanDropService {
    pub fn new(shared_dir: PathBuf, music: MusicPlayerService, log: LogService) -> Self {
        Self {
            inner: Arc::new(Mutex::new(LanDropHandle {
                running: false,
                bind_addr: String::new(),
                url: String::new(),
                token: String::new(),
                notes: Arc::new(Mutex::new(Vec::new())),
                shutdown_tx: None,
                last_error: None,
            })),
            shared_dir,
            music,
            log,
        }
    }

    pub fn start(&self, runtime: &tokio::runtime::Handle, port: u16) -> Result<LanDropStatus, String> {
        let mut guard = self.inner.lock().map_err(|_| "lock poisoned".to_string())?;
        if guard.running {
            return Ok(self.build_status(&guard));
        }

        std::fs::create_dir_all(&self.shared_dir)
            .map_err(|e| format!("Could not create LAN Drop folder: {e}"))?;

        let token = generate_portal_token();
        let bind_ip = format!("0.0.0.0:{port}");
        let local_ip = local_ip_address::local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let std_listener = std::net::TcpListener::bind(&bind_ip)
            .map_err(|e| format!("Failed to bind {bind_ip}: {e}"))?;
        std_listener
            .set_nonblocking(true)
            .map_err(|e| format!("Failed to configure listener: {e}"))?;
        let actual_port = std_listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(port);

        let notes_arc = guard.notes.clone();
        let state = Arc::new(LanDropState {
            token: token.clone(),
            shared_dir: self.shared_dir.clone(),
            notes: Mutex::new(notes_arc.lock().map(|g| g.clone()).unwrap_or_default()),
            limiter: Mutex::new(AuthenticationRateLimiter::new()),
            music: self.music.clone(),
            log: self.log.clone(),
        });

        // Keep shared notes pointer synced.
        let (tx, rx) = oneshot::channel::<()>();
        let state_bg = state.clone();
        let inner_ref = self.inner.clone();
        let url = format!("http://{local_ip}:{actual_port}/?token={token}");

        let router = Router::new()
            .route("/", get(serve_portal))
            .route("/api/status", get(api_status))
            .route("/api/upload", post(api_upload))
            .route("/api/notes", post(api_add_note))
            .route("/api/files/{name}", get(api_download_file))
            .route("/api/music/{action}", post(api_music_action))
            .with_state(state);

        runtime.spawn(async move {
            let Ok(listener) = tokio::net::TcpListener::from_std(std_listener) else {
                return;
            };
            let _ = axum::serve(
                listener,
                router.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                let _ = rx.await;
            })
            .await;

            // Sync notes back on shutdown.
            if let Ok(mut h) = inner_ref.lock() {
                h.running = false;
                h.shutdown_tx = None;
                if let Ok(n) = state_bg.notes.lock() {
                    if let Ok(mut dst) = h.notes.lock() {
                        *dst = n.clone();
                    }
                }
            }
        });

        guard.running = true;
        guard.bind_addr = format!("0.0.0.0:{actual_port}");
        guard.url = url;
        guard.token = token;
        guard.shutdown_tx = Some(tx);
        guard.last_error = None;
        self.log
            .info("LanDrop", format!("Started LAN Drop portal on {}", guard.bind_addr));
        Ok(self.build_status(&guard))
    }

    pub fn stop(&self) {
        if let Ok(mut g) = self.inner.lock() {
            if let Some(tx) = g.shutdown_tx.take() {
                let _ = tx.send(());
            }
            g.running = false;
            g.url.clear();
            g.token.clear();
            self.log.info("LanDrop", "Stopped LAN Drop portal.");
        }
    }

    pub fn status(&self) -> LanDropStatus {
        match self.inner.lock() {
            Ok(g) => self.build_status(&g),
            Err(_) => LanDropStatus {
                running: false,
                bind_addr: String::new(),
                url: String::new(),
                token: String::new(),
                shared_dir: self.shared_dir.to_string_lossy().to_string(),
                files: Vec::new(),
                notes: Vec::new(),
                last_error: Some("Lock poisoned".to_string()),
            },
        }
    }

    pub fn add_local_note(&self, text: String) {
        let t = text.trim().to_string();
        if t.is_empty() {
            return;
        }
        if let Ok(g) = self.inner.lock() {
            if let Ok(mut notes) = g.notes.lock() {
                notes.push(LanDropNote {
                    text: t,
                    sender: "PC".to_string(),
                    timestamp: Utc::now(),
                });
            }
        }
    }

    fn build_status(&self, g: &LanDropHandle) -> LanDropStatus {
        LanDropStatus {
            running: g.running,
            bind_addr: g.bind_addr.clone(),
            url: g.url.clone(),
            token: g.token.clone(),
            shared_dir: self.shared_dir.to_string_lossy().to_string(),
            files: list_shared_files(&self.shared_dir),
            notes: g.notes.lock().map(|n| n.clone()).unwrap_or_default(),
            last_error: g.last_error.clone(),
        }
    }
}

fn list_shared_files(dir: &PathBuf) -> Vec<SharedFileEntry> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(SharedFileEntry {
                name: entry.file_name().to_string_lossy().to_string(),
                size_bytes: size,
                size_label: format_bytes(size),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn check_auth(
    state: &Arc<LanDropState>,
    addr: SocketAddr,
    headers: &HeaderMap,
    query: &TokenQuery,
) -> Result<(), StatusCode> {
    let ip = addr.ip();
    if let Ok(mut lim) = state.limiter.lock() {
        if !lim.allow(ip) {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
    }
    let provided = headers
        .get("x-axepower-token")
        .and_then(|v| v.to_str().ok())
        .or(query.token.as_deref())
        .unwrap_or("");
    if tokens_equal_ct(provided, &state.token) {
        if let Ok(mut lim) = state.limiter.lock() {
            lim.record_success(ip);
        }
        Ok(())
    } else {
        if let Ok(mut lim) = state.limiter.lock() {
            lim.record_failure(ip);
        }
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn serve_portal(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return (code, "Unauthorized: scan the current QR code in AxePower.").into_response();
    }
    Html(LAN_DROP_PORTAL_HTML).into_response()
}

async fn api_status(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return code.into_response();
    }
    let files = list_shared_files(&state.shared_dir);
    let notes = state.notes.lock().map(|n| n.clone()).unwrap_or_default();
    let snap = state.music.snapshot();
    let now_playing = snap
        .current_track
        .map(|t| format!("{} — {} ({:?})", t.artist, t.title, snap.status));
    let mut payload = HashMap::<&str, serde_json::Value>::new();
    payload.insert("files", serde_json::to_value(files).unwrap_or_default());
    payload.insert("notes", serde_json::to_value(notes).unwrap_or_default());
    payload.insert("nowPlaying", serde_json::to_value(now_playing).unwrap_or_default());
    Json(payload).into_response()
}

async fn api_upload(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    mut multipart: Multipart,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return code.into_response();
    }
    while let Ok(Some(field)) = multipart.next_field().await {
        let raw_name = field.file_name().unwrap_or("upload.bin").to_string();
        let safe_name = sanitize_upload_filename(&raw_name);
        let Ok(bytes) = field.bytes().await else {
            return (StatusCode::BAD_REQUEST, "Failed reading upload").into_response();
        };
        let dest = state.shared_dir.join(&safe_name);
        if std::fs::write(&dest, &bytes).is_err() {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Write failed").into_response();
        }
        state.log.info(
            "LanDrop",
            format!("Received file '{}' ({})", safe_name, format_bytes(bytes.len() as u64)),
        );
    }
    StatusCode::OK.into_response()
}

async fn api_add_note(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    Json(body): Json<NoteBody>,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return code.into_response();
    }
    if body.text.len() > MAX_NOTE_BYTES {
        return (StatusCode::PAYLOAD_TOO_LARGE, "Note too large").into_response();
    }
    if let Ok(mut notes) = state.notes.lock() {
        notes.push(LanDropNote {
            text: body.text.trim().to_string(),
            sender: addr.ip().to_string(),
            timestamp: Utc::now(),
        });
    }
    StatusCode::OK.into_response()
}

async fn api_download_file(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    AxumPath(name): AxumPath<String>,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return code.into_response();
    }
    let safe = sanitize_upload_filename(&name);
    let path = state.shared_dir.join(&safe);
    let Ok(bytes) = tokio::fs::read(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let disp = format!("attachment; filename=\"{safe}\"");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_DISPOSITION, disp)
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn api_music_action(
    State(state): State<Arc<LanDropState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    AxumPath(action): AxumPath<String>,
) -> Response {
    if let Err(code) = check_auth(&state, addr, &headers, &q) {
        return code.into_response();
    }
    match action.as_str() {
        "toggle" => state.music.toggle_play_pause(),
        "next" => state.music.next(),
        "prev" => state.music.previous(),
        "stop" => state.music.stop(),
        _ => return StatusCode::BAD_REQUEST.into_response(),
    }
    StatusCode::OK.into_response()
}
