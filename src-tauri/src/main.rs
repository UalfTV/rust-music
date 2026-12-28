#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod spotify;
mod lyrics;
mod soloist;

use std::sync::Mutex;

pub struct AppState {
    pub token: Mutex<Option<String>>,
}

fn main() {
    // Iniciar Soloist en segundo plano apenas arranca la app
    std::thread::spawn(|| {
        let _ = soloist::start();
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_wallpaper::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState { token: Mutex::new(None) })
        .invoke_handler(tauri::generate_handler![
            commands::login_spotify,
            commands::search_tracks,
            commands::fetch_cover,
            commands::fetch_lyrics,
            commands::soloist_command,
            commands::start_soloist,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Tauri");
}