use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::util::app_dir;

#[derive(Debug, Serialize, Deserialize)]
pub struct SettingsFile {
    pub settings: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionFile {
    pub session: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StartupFile {
    pub auto_launch: bool,
}

fn settings_path(dir: &Path) -> PathBuf {
    dir.join("settings.json")
}

pub fn load_settings(app_dir: &PathBuf) -> SettingsFile {
    let settings = std::fs::read_to_string(settings_path(app_dir))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    SettingsFile { settings }
}

pub fn save_settings(app_dir: &PathBuf, settings: &serde_json::Value) -> Result<(), String> {
    std::fs::create_dir_all(app_dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(settings_path(app_dir), text).map_err(|e| e.to_string())
}

/// Whether the window X hides Lobby into the tray instead of quitting.
/// Defaults to on; the Settings toggle writes `minimizeToTray` to settings.json.
pub fn close_to_tray() -> bool {
    let dir = app_dir();
    load_settings(&dir)
        .settings
        .get("minimizeToTray")
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

pub fn load_session_data(app_dir: &PathBuf) -> SessionFile {
    let session = std::fs::read_to_string(app_dir.join("session.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    SessionFile { session }
}

pub fn load_startup(app_dir: &PathBuf) -> StartupFile {
    let auto_launch = std::fs::read_to_string(app_dir.join("startup.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|v| v.get("auto_launch").and_then(|x| x.as_bool()))
        .unwrap_or(false);
    StartupFile { auto_launch }
}

pub fn save_startup(app_dir: &PathBuf, auto_launch: bool) -> Result<(), String> {
    std::fs::create_dir_all(app_dir).map_err(|e| e.to_string())?;
    let text = serde_json::json!({ "auto_launch": auto_launch }).to_string();
    std::fs::write(app_dir.join("startup.json"), text).map_err(|e| e.to_string())
}
