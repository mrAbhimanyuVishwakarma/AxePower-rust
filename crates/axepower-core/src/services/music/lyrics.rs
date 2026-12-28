use crate::models::LyricLine;
use regex::Regex;
use std::sync::OnceLock;

/// Parses standard `[mm:ss.xx]` / `[mm:ss.xxx]` LRC synced lyrics.
pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]").unwrap());

    let mut out = Vec::new();
    for line in raw.lines() {
        let mut timestamps = Vec::new();
        let mut last_end = 0usize;
        for cap in re.captures_iter(line) {
            let mins: f64 = cap[1].parse().unwrap_or(0.0);
            let secs: f64 = cap[2].parse().unwrap_or(0.0);
            let frac: f64 = cap
                .get(3)
                .map(|m| {
                    let s = m.as_str();
                    let denom = 10f64.powi(s.len() as i32);
                    s.parse::<f64>().unwrap_or(0.0) / denom
                })
                .unwrap_or(0.0);
            timestamps.push(mins * 60.0 + secs + frac);
            last_end = cap.get(0).map(|m| m.end()).unwrap_or(last_end);
        }
        let text = line[last_end..].trim().to_string();
        if !timestamps.is_empty() && !text.is_empty() {
            for t in timestamps {
                out.push(LyricLine {
                    time_secs: t,
                    text: text.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.time_secs.partial_cmp(&b.time_secs).unwrap_or(std::cmp::Ordering::Equal));
    out
}

pub fn active_lyric_index(lines: &[LyricLine], position_secs: f64) -> Option<usize> {
    if lines.is_empty() {
        return None;
    }
    lines.iter().rposition(|l| l.time_secs <= position_secs + 0.05)
}

/// Optional online lookup against LRCLIB (only called when user plays a track with auto-lyrics on).
pub async fn fetch_lrclib_lyrics(
    artist: &str,
    title: &str,
    album: &str,
    duration_secs: f64,
) -> Result<Vec<LyricLine>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent(format!("AxePower/{}", crate::APP_VERSION))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get("https://lrclib.net/api/get")
        .query(&[
            ("artist_name", artist),
            ("track_name", title),
            ("album_name", album),
            ("duration", &(duration_secs.round() as i64).to_string()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("LRCLIB returned HTTP {}", resp.status()));
    }
    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    if let Some(synced) = json["syncedLyrics"].as_str() {
        let lines = parse_lrc(synced);
        if !lines.is_empty() {
            return Ok(lines);
        }
    }
    if let Some(plain) = json["plainLyrics"].as_str() {
        return Ok(plain
            .lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(i, l)| LyricLine {
                time_secs: i as f64 * 4.0,
                text: l.trim().to_string(),
            })
            .collect());
    }
    Err("No lyrics found".to_string())
}
