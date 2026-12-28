use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::{distributions::Alphanumeric, Rng};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;
use tiny_http::{Header, Response, Server};
use url::Url;
use crate::commands::Track;

const CLIENT_ID: &str = "cddee8ecb9a249039b50575ff4052e42";
const REDIRECT_URI: &str = "http://127.0.0.1:8888/callback";
const AUTH_URL: &str = "https://accounts.spotify.com/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";

#[derive(Deserialize)]
struct SearchResponse { tracks: TrackList }
#[derive(Deserialize)]
struct TrackList { items: Vec<SpotifyTrack> }
#[derive(Deserialize)]
struct SpotifyTrack {
    id: String, uri: String, name: String,
    album: Album, artists: Vec<Artist>, duration_ms: u32,
}
#[derive(Deserialize)]
struct Album { name: String, images: Vec<Image> }
#[derive(Deserialize)]
struct Artist { name: String }
#[derive(Deserialize)]
struct Image { url: String }
#[derive(Deserialize)]
struct TokenResponse { access_token: String }

pub fn login() -> Result<String, String> {
    let verifier: String = rand::thread_rng().sample_iter(&Alphanumeric).take(64).map(char::from).collect();
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state: String = rand::thread_rng().sample_iter(&Alphanumeric).take(24).map(char::from).collect();
    let mut auth_url = Url::parse(AUTH_URL).unwrap();
    auth_url.query_pairs_mut()
        .append_pair("client_id", CLIENT_ID)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", REDIRECT_URI)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", &challenge)
        .append_pair("state", &state)
        .append_pair("scope", "user-read-private user-read-playback-state user-modify-playback-state");
    let server = Server::http("127.0.0.1:8888").map_err(|e| e.to_string())?;
    open::that(auth_url.as_str()).map_err(|e| e.to_string())?;
    let request = server.recv().map_err(|e| e.to_string())?;
    let path = request.url().to_owned();
    let callback = Url::parse(&format!("http://127.0.0.1:8888{path}")).map_err(|e| e.to_string())?;
    let params: HashMap<String, String> = callback.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let html = "<html><body style='font-family:system-ui;background:#121212;color:#fff;padding:60px;text-align:center'><h2>Conectado</h2><p>Volve a RUST Music.</p></body></html>";
    let header = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
    let _ = request.respond(Response::from_string(html).with_header(header));
    if params.get("state") != Some(&state) { return Err("state invalido".into()); }
    if let Some(err) = params.get("error") { return Err(format!("Spotify: {err}")); }
    let code = params.get("code").ok_or("sin codigo")?;
    let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())?;
    let resp = client.post(TOKEN_URL).form(&[
        ("client_id", CLIENT_ID),
        ("grant_type", "authorization_code"),
        ("code", code.as_str()),
        ("redirect_uri", REDIRECT_URI),
        ("code_verifier", verifier.as_str()),
    ]).send().map_err(|e| e.to_string())?;
    let body = resp.text().map_err(|e| e.to_string())?;
    let tok: TokenResponse = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(tok.access_token)
}

pub fn search(token: &str, query: &str) -> Result<Vec<Track>, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    
    let resp = client.get("https://api.spotify.com/v1/search")
        .bearer_auth(token)
        .query(&[
            ("q", query),
            ("type", "track"),
            ("limit", "10"), // <-- FIX: Cadenas limpias, SIN espacios ocultos
        ])
        .send()
        .map_err(|e| e.to_string())?;
    
    let status = resp.status();
    if !status.is_success() {
        let err_body = resp.text().unwrap_or_else(|_| "Sin detalle".into());
        return Err(format!("Spotify API error ({}): {}", status, err_body));
    }

    let body = resp.text().map_err(|e| e.to_string())?;
    let parsed: SearchResponse = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(parsed.tracks.items.into_iter().map(|t| Track {
        id: t.id, uri: t.uri, name: t.name,
        album: t.album.name,
        artists: t.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "),
        duration_ms: t.duration_ms,
        cover_url: t.album.images.get(1).or(t.album.images.first()).map(|i| i.url.clone()),
    }).collect())
}