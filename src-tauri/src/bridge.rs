use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

pub fn last_heartbeat_time(app_dir: &PathBuf) -> Option<i64> {
    let path = app_dir.join("bridge_heartbeat");
    std::fs::read_to_string(path).ok().and_then(|s| s.parse().ok())
}

pub fn spawn_relay(_app: &AppHandle, _port: u16, _pid: u32) -> Result<(), String> {
    Ok(())
}

pub fn send_launch_event(app: &AppHandle, label: &str, payload: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.emit("launch-event", payload);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("launch-event", payload);
    }
    if let Some(window) = app.get_webview_window("game-launch") {
        let _ = window.emit("launch-event", payload);
    }
    if let Some(window) = app.get_webview_window("game-launch-main") {
        let _ = window.emit("launch-event", payload);
    }
}
