use crate::{spotify, lyrics, soloist, AppState};
use serde::{Deserialize, Serialize};
use tauri::{command, State};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub uri: String,
    pub name: String,
    pub album: String,
    pub artists: String,
    pub duration_ms: u32,
    pub cover_url: Option<String>,
}

#[command]
pub async fn login_spotify(state: State<'_, AppState>) -> Result<String, String> {
    let token = tokio::task::spawn_blocking(|| spotify::login())
        .await.map_err(|e| e.to_string())??;
    *state.token.lock().unwrap() = Some(token.clone());
    Ok(token)
}

#[command]
pub async fn search_tracks(query: String, state: State<'_, AppState>) -> Result<Vec<Track>, String> {
    let token = state.token.lock().unwrap().clone()
        .ok_or_else(|| "No hay sesión de Spotify.".to_string())?;
    tokio::task::spawn_blocking(move || spotify::search(&token, &query))
        .await.map_err(|e| e.to_string())?
}

#[command]
pub async fn fetch_cover(url: String) -> Result<(Vec<u8>, u32, u32, [u8; 3]), String> {
    tokio::task::spawn_blocking(move || {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build().map_err(|e| e.to_string())?;
        let bytes = client.get(&url).send()
            .map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
        let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?.to_rgba8();
        let (w, h) = img.dimensions();
        let color = average_color(&img);
        Ok((img.into_raw(), w, h, color))
    }).await.map_err(|e| e.to_string())?
}

fn average_color(img: &image::RgbaImage) -> [u8; 3] {
    let pixels = img.as_raw();
    let mut r_sum = 0u64; let mut g_sum = 0u64; let mut b_sum = 0u64;
    let mut count = 0u64;
    let step = (pixels.len() / 4 / 400).max(4);
    for chunk in pixels.chunks(4).step_by(step) {
        if chunk.len() < 3 { continue; }
        r_sum += chunk[0] as u64; g_sum += chunk[1] as u64; b_sum += chunk[2] as u64;
        count += 1;
    }
    if count == 0 { return [60, 70, 65]; }
    let r = (r_sum / count) as f32;
    let g = (g_sum / count) as f32;
    let b = (b_sum / count) as f32;
    let max_c = r.max(g).max(b).max(1.0);
    let boost = (160.0 / max_c).clamp(1.0, 2.2);
    [(r * boost).min(255.0) as u8, (g * boost).min(255.0) as u8, (b * boost).min(255.0) as u8]
}

#[command]
pub async fn fetch_lyrics(track: String, artist: String, album: String, duration_ms: u32) -> Result<lyrics::LyricsResult, String> {
    tokio::task::spawn_blocking(move || lyrics::fetch(&track, &artist, &album, duration_ms))
        .await.map_err(|e| e.to_string())?
}

#[command]
pub async fn soloist_command(command: String, payload: Option<serde_json::Value>) -> Result<String, String> {
    tokio::task::spawn_blocking(move || soloist::send_command(&command, payload))
        .await.map_err(|e| e.to_string())?
}

#[command]
pub async fn start_soloist() -> Result<String, String> {
    tokio::task::spawn_blocking(soloist::start).await.map_err(|e| e.to_string())?
}
