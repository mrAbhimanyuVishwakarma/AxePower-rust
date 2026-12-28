use crate::models::{Playlist, RecentPlay, Track};
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const LIBRARY_SCHEMA_VERSION: u32 = 1;
const AUDIO_EXTS: &[&str] = &["mp3", "flac", "ogg", "opus", "wav", "m4a", "aac"];

/// SQLite-backed music library repository (schema v1).
pub struct LibraryDatabase {
    file_path: PathBuf,
}

impl LibraryDatabase {
    pub fn new(file_path: PathBuf) -> Self {
        Self { file_path }
    }

    pub fn file_path(&self) -> &Path {
        &self.file_path
    }

    pub fn exists(&self) -> bool {
        self.file_path.is_file()
    }

    pub fn open_and_migrate(&self) -> Result<Connection> {
        if let Some(parent) = self.file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&self.file_path)?;
        Self::init_schema(&conn)?;
        Ok(conn)
    }

    pub fn open_in_memory() -> Result<Connection> {
        let conn = Connection::open_in_memory()?;
        Self::init_schema(&conn)?;
        Ok(conn)
    }

    fn init_schema(conn: &Connection) -> Result<()> {
        conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS schema_meta (
                version INTEGER PRIMARY KEY
            );
            CREATE TABLE IF NOT EXISTS tracks (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                album TEXT NOT NULL,
                genre TEXT NOT NULL,
                duration_secs REAL NOT NULL,
                source TEXT NOT NULL,
                path_or_url TEXT UNIQUE NOT NULL,
                cover_art_path TEXT,
                track_number INTEGER,
                year INTEGER,
                bitrate_kbps INTEGER
            );
            CREATE TABLE IF NOT EXISTS playlists (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS playlist_tracks (
                playlist_id INTEGER NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id)
            );
            CREATE TABLE IF NOT EXISTS recent_plays (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                track_id TEXT NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                played_at TEXT NOT NULL
            );
            ",
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_meta (version) VALUES (?1)",
            params![LIBRARY_SCHEMA_VERSION],
        )?;
        Ok(())
    }

    pub fn upsert_track(conn: &Connection, track: &Track) -> Result<()> {
        conn.execute(
            "INSERT INTO tracks (id, title, artist, album, genre, duration_secs, source, path_or_url, cover_art_path, track_number, year, bitrate_kbps)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
             ON CONFLICT(path_or_url) DO UPDATE SET
               title=excluded.title, artist=excluded.artist, album=excluded.album,
               genre=excluded.genre, duration_secs=excluded.duration_secs,
               track_number=excluded.track_number, year=excluded.year, bitrate_kbps=excluded.bitrate_kbps",
            params![
                track.id,
                track.title,
                track.artist,
                track.album,
                track.genre,
                track.duration_secs,
                track.source,
                track.path_or_url,
                track.cover_art_path,
                track.track_number,
                track.year,
                track.bitrate_kbps,
            ],
        )?;
        Ok(())
    }

    pub fn list_tracks(conn: &Connection, query: &str) -> Result<Vec<Track>> {
        let trimmed = query.trim();
        let mut tracks = Vec::new();
        let mut stmt = if trimmed.is_empty() {
            conn.prepare(
                "SELECT id, title, artist, album, genre, duration_secs, source, path_or_url, cover_art_path, track_number, year, bitrate_kbps
                 FROM tracks ORDER BY artist, album, COALESCE(track_number, 0), title",
            )?
        } else {
            conn.prepare(
                "SELECT id, title, artist, album, genre, duration_secs, source, path_or_url, cover_art_path, track_number, year, bitrate_kbps
                 FROM tracks WHERE title LIKE ?1 OR artist LIKE ?1 OR album LIKE ?1 OR genre LIKE ?1
                 ORDER BY artist, album, title",
            )?
        };
        let pattern = format!("%{trimmed}%");
        let rows = if trimmed.is_empty() {
            stmt.query_map([], map_track_row)?
        } else {
            stmt.query_map(params![pattern], map_track_row)?
        };
        for r in rows {
            tracks.push(r?);
        }
        Ok(tracks)
    }

    pub fn create_playlist(conn: &Connection, name: &str, description: &str) -> Result<i64> {
        conn.execute(
            "INSERT INTO playlists (name, description, created_at) VALUES (?1, ?2, ?3)",
            params![name.trim(), description.trim(), Utc::now().to_rfc3339()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_playlists(conn: &Connection) -> Result<Vec<Playlist>> {
        let mut stmt = conn.prepare(
            "SELECT p.id, p.name, p.description, p.created_at,
                    (SELECT COUNT(*) FROM playlist_tracks pt WHERE pt.playlist_id = p.id)
             FROM playlists p ORDER BY p.name",
        )?;
        let rows = stmt.query_map([], |row| {
            let ts: String = row.get(3)?;
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: DateTime::parse_from_rfc3339(&ts)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
                track_count: row.get::<_, i64>(4)? as usize,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn record_play(conn: &Connection, track: &Track) -> Result<()> {
        conn.execute(
            "INSERT INTO recent_plays (track_id, title, artist, played_at) VALUES (?1, ?2, ?3, ?4)",
            params![track.id, track.title, track.artist, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn recent_plays(conn: &Connection, limit: usize) -> Result<Vec<RecentPlay>> {
        let mut stmt = conn.prepare(
            "SELECT track_id, title, artist, played_at FROM recent_plays ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let ts: String = row.get(3)?;
            Ok(RecentPlay {
                track_id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                played_at: DateTime::parse_from_rfc3339(&ts)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    /// Scans folders for audio files, reads tags via lofty (MIT/Apache-2.0), and upserts into SQLite.
    pub fn scan_folders(&self, folders: &[String]) -> Result<usize> {
        let conn = self.open_and_migrate()?;
        let mut count = 0usize;
        for folder in folders {
            let root = Path::new(folder);
            if !root.is_dir() {
                continue;
            }
            for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file() {
                    continue;
                }
                let ext = entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if !AUDIO_EXTS.contains(&ext.as_str()) {
                    continue;
                }
                let track = read_track_metadata(entry.path());
                Self::upsert_track(&conn, &track)?;
                count += 1;
            }
        }
        Ok(count)
    }
}

fn map_track_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get(0)?,
        title: row.get(1)?,
        artist: row.get(2)?,
        album: row.get(3)?,
        genre: row.get(4)?,
        duration_secs: row.get(5)?,
        source: row.get(6)?,
        path_or_url: row.get(7)?,
        cover_art_path: row.get(8)?,
        track_number: row.get(9)?,
        year: row.get(10)?,
        bitrate_kbps: row.get(11)?,
    })
}

pub fn read_track_metadata(path: &Path) -> Track {
    let path_str = path.to_string_lossy().to_string();
    let mut hasher = Sha256::new();
    hasher.update(path_str.as_bytes());
    let id = hex::encode(&hasher.finalize()[..12]);

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_string();

    let mut track = Track {
        id,
        title: stem,
        artist: "Unknown Artist".to_string(),
        album: "Local Library".to_string(),
        genre: "Other".to_string(),
        duration_secs: 0.0,
        source: "local".to_string(),
        path_or_url: path_str,
        cover_art_path: None,
        track_number: None,
        year: None,
        bitrate_kbps: None,
    };

    #[cfg(feature = "audio")]
    {
        use lofty::file::{AudioFile, TaggedFileExt};
        use lofty::probe::Probe;
        use lofty::tag::Accessor;
        if let Ok(tagged) = Probe::open(path).and_then(|p| p.read()) {
            let props = tagged.properties();
            track.duration_secs = props.duration().as_secs_f64();
            track.bitrate_kbps = props.audio_bitrate();
            if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
                if let Some(t) = tag.title() {
                    if !t.trim().is_empty() {
                        track.title = t.to_string();
                    }
                }
                if let Some(a) = tag.artist() {
                    if !a.trim().is_empty() {
                        track.artist = a.to_string();
                    }
                }
                if let Some(al) = tag.album() {
                    if !al.trim().is_empty() {
                        track.album = al.to_string();
                    }
                }
                if let Some(g) = tag.genre() {
                    if !g.trim().is_empty() {
                        track.genre = g.to_string();
                    }
                }
                track.track_number = tag.track();
                track.year = tag.year();
            }
        }
    }

    track
}

pub fn split_multi_values(raw: &str) -> Vec<String> {
    raw.split([';', ',', '/', '&'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
