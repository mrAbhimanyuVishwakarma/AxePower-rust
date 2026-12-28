use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlaybackStatus {
    #[default]
    Stopped,
    Playing,
    Paused,
    Loading,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub duration_secs: f64,
    pub source: String,
    pub path_or_url: String,
    pub cover_art_path: Option<String>,
    pub track_number: Option<u32>,
    pub year: Option<u32>,
    pub bitrate_kbps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub id: String,
    pub track: Track,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub track_count: usize,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub time_secs: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AlbumPalette {
    pub primary_hex: String,
    pub secondary_hex: String,
    pub accent_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentPlay {
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub played_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MusicSettings {
    pub library_folders: Vec<String>,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub auto_lyrics: bool,
    pub ambient_mode_blur: bool,
    pub header_player_enabled: bool,
    pub remote_control_enabled: bool,
    pub last_track_id: Option<String>,
    pub last_position_secs: f64,
    pub recent_searches: Vec<String>,
}

impl Default for MusicSettings {
    fn default() -> Self {
        Self {
            library_folders: dirs::audio_dir()
                .map(|p| vec![p.to_string_lossy().to_string()])
                .unwrap_or_default(),
            volume: 0.75,
            muted: false,
            shuffle: false,
            repeat: RepeatMode::Off,
            auto_lyrics: true,
            ambient_mode_blur: true,
            header_player_enabled: true,
            remote_control_enabled: true,
            last_track_id: None,
            last_position_secs: 0.0,
            recent_searches: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSnapshot {
    pub status: PlaybackStatus,
    pub current_track: Option<Track>,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub error_message: Option<String>,
    pub queue_len: usize,
    pub queue_index: Option<usize>,
}
