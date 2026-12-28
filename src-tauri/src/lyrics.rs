use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LyricsResult {
    Synced(Vec<(f64, String)>),
    Plain(String),
}

#[derive(Deserialize)]
struct LrcResponse {
    #[serde(rename = "syncedLyrics")]
    synced: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain: Option<String>,
}

pub fn fetch(track: &str, artist: &str, album: &str, duration_ms: u32) -> Result<LyricsResult, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    
    let duration_secs = (duration_ms / 1000).to_string();
    
    // FIX: Claves LIMPIAS, sin espacios al final
    let resp = client.get("https://lrclib.net/api/get")
        .query(&[
            ("track_name", track),
            ("artist_name", artist),
            ("album_name", album),
            ("duration", duration_secs.as_str()),
        ])
        .send()
        .map_err(|e| e.to_string())?;
    
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err("Sin letras".into());
    }
    
    let body = resp.text().map_err(|e| e.to_string())?;
    let parsed: LrcResponse = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    
    if let Some(s) = parsed.synced {
        let lines = parse_lrc(&s);
        if !lines.is_empty() {
            return Ok(LyricsResult::Synced(lines));
        }
    }
    
    if let Some(p) = parsed.plain {
        return Ok(LyricsResult::Plain(p));
    }
    
    Err("Sin letras".into())
}

fn parse_lrc(input: &str) -> Vec<(f64, String)> {
    let mut lines = Vec::new();
    for raw in input.lines() {
        let line = raw.trim();
        if !line.starts_with('[') { continue; }
        let Some(close) = line.find(']') else { continue };
        let time_str = &line[1..close];
        let text = line[close+1..].trim().to_string();
        let parts: Vec<&str> = time_str.split(':').collect();
        if parts.len() != 2 { continue; }
        let mins: f64 = parts[0].trim().parse().ok().unwrap_or(0.0);
        let secs: f64 = parts[1].trim().parse().ok().unwrap_or(0.0);
        lines.push((mins * 60.0 + secs, text));
    }
    lines.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    lines
}