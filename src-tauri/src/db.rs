use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

/* Library state that has to survive a restart.
   Lobby keeps everything in one settings.json next to the app (see
   settings.rs). This module owns the parts of that file that describe what
   happened to a library entry: games the user removed ("Deleted") or hid,
   plus their per-game launch options.

   Removed games stay removed across rescans: the scanner keeps finding the
   files on disk, so a scan result is only marked hidden here, never dropped
   in the scanner. That way "Delete" behaves like Playnite's "exclude" and the
   entry can be restored from Settings without touching the disk. */

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SavedLauncher {
    pub name: String,
    pub cmd: Vec<String>,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PendingLaunch {
    pub game_id: String,
    pub started_at_ms: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SavedSession {
    pub pid: u32,
    pub path: String,
    pub game_id: String,
    pub started_at_ms: i64,
    pub window_labels: Vec<String>,
}

fn read_settings_json() -> serde_json::Value {
    let dir = crate::util::app_dir();
    crate::settings::load_settings(&dir).settings
}

fn write_settings_json(value: &serde_json::Value) -> Result<(), String> {
    let dir = crate::util::app_dir();
    crate::settings::save_settings(&dir, value)
}

/// Ids the user removed or hid. Both lists are read together because a hidden
/// game and a deleted game must look the same to the library.
pub fn hidden_games() -> std::collections::HashSet<String> {
    let settings = read_settings_json();
    let mut out = std::collections::HashSet::new();
    for key in ["hiddenGames", "removedGames"] {
        if let Some(list) = settings.get(key).and_then(|v| v.as_array()) {
            for id in list.iter().filter_map(|v| v.as_str()) {
                out.insert(id.to_string());
            }
        }
    }
    out
}

fn set_flag(key: &str, game_id: &str, hidden: bool) -> Result<(), String> {
    let mut settings = read_settings_json();
    let entry = settings
        .as_object_mut()
        .ok_or_else(|| "settings.json is not an object".to_string())?;
    let list = entry
        .entry(key.to_string())
        .or_insert_with(|| serde_json::json!([]));
    if !list.is_array() {
        *list = serde_json::json!([]);
    }
    let arr = list.as_array_mut().expect("array");

    let existing = arr.iter().position(|v| v.as_str() == Some(game_id));
    if hidden {
        if existing.is_none() {
            arr.push(serde_json::json!(game_id));
        }
    } else if let Some(pos) = existing {
        arr.remove(pos);
    }
    write_settings_json(&settings)
}

/// "Hide": the card leaves the shelf but the game keeps its place in the
/// library (Recent, Favorites) — Settings → Hidden brings it back.
pub fn hide_game(game_id: &str) {
    let _ = set_flag("hiddenGames", game_id, true);
}

/// Restoring clears both lists: a game removed with "Delete" came back the
/// same way a hidden one does.
pub fn unhide_game(game_id: &str) {
    let _ = set_flag("hiddenGames", game_id, false);
    let _ = set_flag("removedGames", game_id, false);
}

/// "Delete" removes the entry from the library. The files on disk belong to
/// the launcher, so nothing here touches them — this only records the removal
/// so the next scan does not put the card back.
pub fn uninstall_game(game_id: &str) {
    let _ = set_flag("removedGames", game_id, true);
}

pub fn save_pending_launch(game_id: &str) -> Option<PendingLaunch> {
    let started_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Some(PendingLaunch {
        game_id: game_id.to_string(),
        started_at_ms,
    })
}

pub fn remove_pending_launch(_game_id: &str) {
    let _ = true;
}

pub fn mark_game_launched(game_id: &str) {
    let mut settings = read_settings_json();
    let Some(obj) = settings.as_object_mut() else { return };
    let last = obj
        .entry("lastPlayed".to_string())
        .or_insert_with(|| serde_json::json!({}));
    if let Some(map) = last.as_object_mut() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        map.insert(game_id.to_string(), serde_json::json!(now));
    }
    let _ = write_settings_json(&settings);
}

pub fn find_executable(_game_id: &str) -> Option<String> {
    None
}

pub fn set_launch_options(
    game_id: &str,
    cmd: Vec<String>,
    args: Vec<String>,
) -> Result<(), String> {
    let mut settings = read_settings_json();
    let Some(obj) = settings.as_object_mut() else {
        return Ok(());
    };
    let options = obj
        .entry("gameOptions".to_string())
        .or_insert_with(|| serde_json::json!({}));
    if !options.is_object() {
        *options = serde_json::json!({});
    }
    let entry = options
        .as_object_mut()
        .expect("object")
        .entry(game_id.to_string())
        .or_insert_with(|| serde_json::json!({}));
    if let Some(e) = entry.as_object_mut() {
        e.insert("launchArgs".to_string(), serde_json::json!(args.join(" ")));
        if !cmd.is_empty() {
            e.insert("launchCmd".to_string(), serde_json::json!(cmd));
        }
    }
    write_settings_json(&settings)
}

pub fn resolve_launch_options(exe: &PathBuf, game_id: &str) -> SavedLauncher {
    let _ = (exe, game_id);
    SavedLauncher {
        name: "lobby".into(),
        cmd: vec!["lobby".into()],
        args: vec![],
        cwd: None,
        env: vec![],
    }
}

pub fn persist_launch_options(
    _exe: &PathBuf,
    _game_id: &str,
    _cmd: Vec<String>,
    _args: Vec<String>,
    _cwd: Option<String>,
    _env: Vec<(String, String)>,
) -> Result<SavedLauncher, String> {
    Ok(SavedLauncher {
        name: "lobby".into(),
        cmd: vec!["lobby".into()],
        args: vec![],
        cwd: None,
        env: vec![],
    })
}

pub fn save_session(_session: SavedSession) -> Result<(), String> {
    Ok(())
}

pub fn load_session(_pid: u32) -> Option<SavedSession> {
    None
}

pub fn clear_session(_pid: u32) -> Result<(), String> {
    Ok(())
}

pub fn session_dir(_pid: u32) -> PathBuf {
    PathBuf::from(".")
}

pub fn loaded_settings(app_dir: &PathBuf) -> HashMap<String, String> {
    read_settings(app_dir)
}

pub fn write_settings(app_dir: &PathBuf, settings: &HashMap<String, String>) {
    let value = serde_json::json!(settings);
    let _ = crate::settings::save_settings(app_dir, &value);
}

pub fn read_settings(app_dir: &PathBuf) -> HashMap<String, String> {
    let settings = crate::settings::load_settings(app_dir).settings;
    settings
        .as_object()
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

pub fn load_settings(app_dir: &PathBuf) -> HashMap<String, String> {
    read_settings(app_dir)
}

pub fn save_settings(
    app_dir: &PathBuf,
    settings: serde_json::Value,
) -> Result<(), String> {
    crate::settings::save_settings(app_dir, &settings)
}

pub fn latest_settings(app_dir: &PathBuf) -> HashMap<String, String> {
    read_settings(app_dir)
}

pub fn load_session_data(app_dir: &PathBuf) -> HashMap<String, serde_json::Value> {
    let mut map = HashMap::new();
    map.insert(
        "session".to_string(),
        crate::settings::load_session_data(app_dir)
            .session
            .unwrap_or(serde_json::Value::Null),
    );
    map
}

pub fn load_startup(app_dir: &PathBuf) -> bool {
    crate::settings::load_startup(app_dir).auto_launch
}

pub fn save_startup(app_dir: &PathBuf, auto_launch: bool) -> Result<(), String> {
    crate::settings::save_startup(app_dir, auto_launch)
}
