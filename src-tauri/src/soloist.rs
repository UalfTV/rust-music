use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;
use tungstenite::{connect, Message};

const WS: &str = "ws://127.0.0.1:9090";

pub fn send_command(cmd: &str, extra: Option<Value>) -> Result<String, String> {
    // Intentar conectar con reintentos por si recién está arrancando
    for attempt in 1..=3 {
        match connect(WS) {
            Ok((mut socket, _)) => {
                let mut payload = json!({"type": "command", "command": cmd});
                if let Some(v) = extra { payload["uri"] = v; }
                socket.send(Message::Text(payload.to_string())).map_err(|e| e.to_string())?;
                loop {
                    match socket.read().map_err(|e| e.to_string())? {
                        Message::Text(t) => {
                            let r: Value = serde_json::from_str(&t).map_err(|e| e.to_string())?;
                            match r["type"].as_str() {
                                Some("command_result") => { let _ = socket.close(None); return Ok(cmd.into()); }
                                Some("error") => return Err(r["message"].as_str().unwrap_or("error").into()),
                                _ => {}
                            }
                        }
                        Message::Close(_) => return Err("cerrado".into()),
                        _ => {}
                    }
                }
            }
            Err(e) => {
                if attempt == 3 {
                    return Err(format!("Soloist no conectado. Asegurate de que soloist.exe esté en la carpeta. Detalle: {e}"));
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
    Err("No se pudo conectar a Soloist".into())
}

pub fn start() -> Result<String, String> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::current_dir() { 
        dirs.push(p.clone()); 
        dirs.push(p.join("src-tauri")); 
    }
    if let Ok(p) = std::env::current_exe() { 
        if let Some(p) = p.parent() { dirs.push(p.into()); } 
    }
    
    let exe = dirs.iter().map(|d| d.join("soloist.exe"))
        .find(|p| p.is_file())
        .or_else(|| dirs.iter().map(|d| d.join("soloist")).find(|p| p.is_file()))
        .ok_or_else(|| format!("soloist.exe no encontrado en: {:?}", dirs))?;
        
    Command::new(&exe)
        .args(["--device-name", "RUST Music", "--ws", "127.0.0.1:9090"])
        .spawn()
        .map_err(|e| format!("Error al iniciar {}: {}", exe.display(), e))?;
        
    // Darle un momento para que abra el puerto
    std::thread::sleep(std::time::Duration::from_millis(800));
    Ok(format!("Soloist iniciado desde {}", exe.display()))
}