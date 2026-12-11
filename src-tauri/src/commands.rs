use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::util::app_dir;
use crate::util::app_image_dir;

#[derive(Deserialize)]
pub struct ScanRequest {
    #[serde(default)]
    pub library_dirs: Vec<String>,
    #[serde(default)]
    pub force_launcher: Option<String>,
}

/// Native "select a folder" dialog (Windows shell picker via tauri-plugin-dialog).
/// Returns an empty string when the user cancels, so the frontend can just
/// ignore the result instead of treating cancel as an error.
#[tauri::command]
pub async fn pick_folder(app: AppHandle) -> Result<String, String> {
    // The dialog is opened without blocking a thread (blocking_pick_folder
    // deadlocks when it ends up on the main thread) and the command awaits the
    // user's choice through a one-shot channel instead.
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let picked = rx.await.map_err(|e| e.to_string())?;
    Ok(picked
        .and_then(|path| path.into_path().ok())
        .map(|path| path.display().to_string())
        .unwrap_or_default())
}

/// Save a PNG the webview drew (Stats → yearly recap) through the native
/// "save as" dialog. The image arrives as a data URL, is decoded here and
/// written to the path the user picks; an empty result means they cancelled.
#[tauri::command]
pub async fn save_png(
    app: AppHandle,
    data_url: String,
    file_name: String,
) -> Result<String, String> {
    let name = if file_name.to_lowercase().ends_with(".png") {
        file_name
    } else {
        format!("{file_name}.png")
    };

    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name(name)
        .add_filter("PNG image", &["png"])
        .save_file(move |path| {
            let _ = tx.send(path);
        });
    let picked = rx.await.map_err(|e| e.to_string())?;
    let Some(path) = picked.and_then(|path| path.into_path().ok()) else {
        return Ok(String::new());
    };

    let payload = data_url
        .split_once(',')
        .map(|(_, body)| body)
        .unwrap_or(&data_url);
    let bytes = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        payload.trim(),
    )
    .map_err(|e| format!("Couldn't read that image: {e}"))?;

    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

/// Native "select the game's .exe" dialog for the Add-a-game form. Same
/// one-shot pattern as `pick_folder`: an empty string means the user cancelled.
#[tauri::command]
pub async fn pick_file(app: AppHandle) -> Result<String, String> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Programs", &["exe"])
        .pick_file(move |file| {
            let _ = tx.send(file);
        });
    let picked = rx.await.map_err(|e| e.to_string())?;
    Ok(picked
        .and_then(|path| path.into_path().ok())
        .map(|path| path.display().to_string())
        .unwrap_or_default())
}

#[derive(Serialize)]
pub struct LaunchOptions {
    pub cmd: Vec<String>,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub env: Vec<(String, String)>,
}


/// `forceLauncher` only matters to the dev bridge; a Tauri scan always reads
/// every launcher, so the argument is accepted and ignored here.
///
/// Games the user deleted from the library are still on disk, so the scan
/// finds them again on purpose — they are flagged `hidden: true` here instead
/// of being silently dropped, which keeps the Settings → hidden list working.
/// Settings → Emulators: which emulators were found on this PC and which ROM
/// folders the user added.
#[tauri::command]
pub fn emulator_status() -> Result<serde_json::Value, String> {
    Ok(crate::scanners::emulators::status_json())
}

#[tauri::command]
pub fn scan_games(force_launcher: Option<String>) -> Result<serde_json::Value, String> {
    let _ = force_launcher;
    let image_dir = app_image_dir(&app_dir());
    std::fs::create_dir_all(&image_dir).map_err(|e| e.to_string())?;
    let (games, statuses, log) = crate::scanners::scan();

    let covers = crate::scanners::list_custom_covers(&image_dir);
    Ok(serde_json::json!({
        "games": crate::scanners::games_json_with_hidden(&games),
        "statuses": crate::scanners::statuses_json(&statuses),
        "custom_covers_available": covers,
        "log": log,
    }))
}

#[tauri::command]
pub fn open_folder(path: Option<String>, game_data: Option<serde_json::Value>) -> Result<(), String> {
    let dir = path
        .or_else(|| game_data.as_ref().and_then(|g| string_field(g, &["install_dir", "installPath"])))
        .ok_or_else(|| "no install_dir".to_string())?;
    crate::util::open_folder(&dir)
}

#[tauri::command]
pub fn open_game_folder(install_path: String) -> Result<(), String> {
    crate::util::open_folder(&install_path)
}

fn string_field(value: &serde_json::Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(s) = value.get(*key).and_then(|v| v.as_str()) {
            if !s.trim().is_empty() {
                return Some(s.to_string());
            }
        }
    }
    None
}

fn split_args(raw: &str) -> Vec<String> {
    raw.split_whitespace().map(|s| s.to_string()).collect()
}

#[tauri::command]
pub async fn launch_game_with_options(
    game_id: Option<String>,
    game_data: Option<serde_json::Value>,
    app: AppHandle,
) -> Result<serde_json::Value, String> {
    let game = game_data.unwrap_or(serde_json::json!({}));
    let game_id = game_id
        .or_else(|| string_field(&game, &["game_id", "id"]))
        .ok_or_else(|| "no game id".to_string())?;

    let executable = string_field(&game, &["executable", "exe"])
        .or_else(|| crate::db::find_executable(&game_id))
        .ok_or_else(|| "No executable was found for this game — set its folder in Settings".to_string())?;

    if !executable.contains("://") && !std::path::Path::new(&executable).exists() {
        return Err(format!(
            "{} no longer exists — rescan or set the folder again",
            executable
        ));
    }

    let user_args = match game.get("launchArgs").and_then(|v| v.as_str()) {
        Some(raw) => split_args(raw),
        None => Vec::new(),
    };

    // A ROM runs through its emulator: the preset flags come first because they
    // carry the ROM path (and RetroArch's core), and the user's own options are
    // appended. Typing an option used to replace the preset flags, which meant
    // the emulator started with no game loaded.
    let args = crate::scanners::emulators::launch_args_for(
        &executable,
        game.get("romPath").and_then(|v| v.as_str()),
        game.get("platform").and_then(|v| v.as_str()),
        user_args,
    )?;

    let _ = crate::db::save_pending_launch(&game_id);

    // Games that need their working directory (most Unity/Unreal titles do)
    // get the executable's own folder when the caller doesn't specify one.
    let cwd = std::path::Path::new(&executable)
        .parent()
        .filter(|p| p.is_dir())
        .map(|p| p.to_path_buf());

    let pid = crate::util::launch_game(&executable, &args, cwd, &[]).ok_or_else(|| {
        format!("Windows refused to start {executable} — check that the file is still there")
    })?;

    crate::db::mark_game_launched(&game_id);

    // Minimize Lobby once the game is up so it doesn't sit on top of it.
    // The window stays alive (and in the tray) while the game runs.
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.minimize();
    }

    let result = serde_json::json!({
        "success": true,
        "gameId": game_id,
        "pid": pid,
        "executable": executable,
        "args": args,
    });

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("launch-event", result.to_string());
    }
    Ok(result)
}

#[tauri::command]
pub fn get_launch_options(game_data: serde_json::Value) -> Result<LaunchOptions, String> {
    let game_id = string_field(&game_data, &["game_id", "id"]).unwrap_or_else(|| "unknown".into());
    let _ = &game_id;
    let executable = string_field(&game_data, &["executable", "exe"])
        .ok_or_else(|| "no executable".to_string())?;
    let options = crate::set_launch_options::resolve_launch_options(
        std::path::Path::new(&executable),
        &game_id,
    );
    Ok(options)
}

/// The properties dialog sends a single launch-argument line; the stored form
/// is the split argument vector.
#[tauri::command]
pub fn set_launch_options(
    game_id: String,
    launch_args: Option<String>,
    cmd: Option<Vec<String>>,
    args: Option<Vec<String>>,
    cwd: Option<String>,
    env: Option<Vec<(String, String)>>,
) -> Result<(), String> {
    let split = args.unwrap_or_else(|| {
        launch_args
            .as_deref()
            .map(split_args)
            .unwrap_or_default()
    });
    let cmd = cmd.unwrap_or_default();
    let env = env.unwrap_or_default();

    if let Some(exe) = crate::db::find_executable(&game_id) {
        let _ = crate::set_launch_options::persist_launch_options(
            std::path::Path::new(&exe),
            &game_id,
            cmd.clone(),
            split.clone(),
            cwd,
            env,
        );
    }
    crate::db::set_launch_options(&game_id, cmd, split)
}

/// A cover the user picked in the properties dialog. The frontend sends the
/// file as a `data:image/…;base64,…` URL; it is decoded, size-checked and
/// written to `<app data>/images/<game id>.<ext>`. The absolute path is
/// returned so the card can point at it through the asset protocol right away.
#[tauri::command]
pub fn set_custom_cover(game_id: String, image: String) -> Result<String, String> {
    const MAX_BYTES: usize = 12 * 1024 * 1024;

    let (mime, payload) = match image.split_once(",") {
        Some((head, body)) if head.starts_with("data:image/") => (head.to_string(), body.to_string()),
        _ => ("data:image/png".to_string(), image.clone()),
    };
    let ext = match mime.as_str() {
        m if m.contains("jpeg") || m.contains("jpg") => "jpg",
        m if m.contains("webp") => "webp",
        m if m.contains("gif") => "gif",
        m if m.contains("avif") => "avif",
        _ => "png",
    };

    let bytes = base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        payload.trim(),
    )
    .map_err(|e| format!("Couldn't read that image: {e}"))?;

    if bytes.is_empty() {
        return Err("That image file is empty".into());
    }
    if bytes.len() > MAX_BYTES {
        return Err("That image is larger than 12 MB — pick a smaller one".into());
    }

    // Game ids can contain `::`, slashes or spaces depending on the launcher;
    // keep the on-disk name to safe characters so it is a valid file name.
    let safe: String = game_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let safe = if safe.is_empty() { "cover".to_string() } else { safe };

    let base = app_image_dir(&app_dir());
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;

    // Drop any previously chosen cover for this game so extensions can change.
    if let Ok(entries) = std::fs::read_dir(&base) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.file_stem().and_then(|s| s.to_str()) == Some(safe.as_str()) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }

    let dest = base.join(format!("{safe}.{ext}"));
    std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
    Ok(dest.display().to_string())
}

#[tauri::command]
pub fn clear_custom_cover(game_id: String) -> Result<(), String> {
    let safe: String = game_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let base = app_image_dir(&app_dir());
    let Ok(entries) = std::fs::read_dir(&base) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.file_stem().and_then(|s| s.to_str()) == Some(safe.as_str()) {
            let _ = std::fs::remove_file(&path);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn hide_game(game_id: String) -> Result<(), String> {
    crate::db::hide_game(&game_id);
    Ok(())
}

#[tauri::command]
pub fn unhide_game(game_id: String) -> Result<(), String> {
    crate::db::unhide_game(&game_id);
    Ok(())
}

#[tauri::command]
pub fn uninstall_game(game_id: String) -> Result<(), String> {
    // Kept for compatibility with older frontends: removes the entry from the
    // library (hidden on future scans) without touching files on disk.
    crate::db::uninstall_game(&game_id);
    Ok(())
}

#[derive(Serialize)]
pub struct UninstallResult {
    pub ok: bool,
    pub action: String,
    pub message: String,
}

/// Attempt a real uninstall for a game. We never delete files ourselves —
/// store games are handed to their launcher, and other games get their
/// registered uninstaller / install folder opened so the user stays in
/// control. Falls back to opening the install folder when no automatic path
/// is available.
#[tauri::command]
pub fn uninstall_game_action(
    game_id: String,
    game_data: Option<serde_json::Value>,
) -> Result<UninstallResult, String> {
    let data = game_data.unwrap_or(serde_json::json!({}));
    let launcher = string_field(&data, &["launcher"]).unwrap_or_default().to_lowercase();
    let install_dir = string_field(&data, &["installPath", "install_dir", "installDir"]);
    let title = string_field(&data, &["name", "title"]).unwrap_or_else(|| game_id.clone());

    // Store-managed titles: hand off to the platform's own uninstall flow.
    if launcher == "steam" {
        let app_id = steam_app_id(&game_id);
        if !app_id.is_empty() {
            open_uri(&format!("steam://uninstall/{app_id}"))?;
            return Ok(UninstallResult {
                ok: true,
                action: "launcher".into(),
                message: format!("Opened Steam's uninstall flow for {title}."),
            });
        }
    }
    if launcher == "epic" {
        let app_name = epic_app_name(&game_id, &data);
        if !app_name.is_empty() {
            open_uri(&format!(
                "com.epicgames.launcher://apps/{app_name}?action=uninstall"
            ))?;
            return Ok(UninstallResult {
                ok: true,
                action: "launcher".into(),
                message: format!("Opened Epic's uninstall flow for {title}."),
            });
        }
    }
    if launcher == "gog" {
        // GOG Galaxy deep links vary; a local unins*.exe is the reliable path.
        if let Some(dir) = install_dir.as_deref() {
            if let Some(unins) = find_unins_exe(dir) {
                run_uninstaller(&unins)?;
                return Ok(UninstallResult {
                    ok: true,
                    action: "uninstaller".into(),
                    message: format!("Started the uninstaller for {title}."),
                });
            }
        }
    }

    // Registered Windows uninstaller (EA/Ubisoft/Battle.net/others often have
    // one) — match by install location first, then by display name.
    if let Some(cmd) = find_uninstall_string(install_dir.as_deref(), &title) {
        run_uninstall_string(&cmd)?;
        return Ok(UninstallResult {
            ok: true,
            action: "uninstaller".into(),
            message: format!("Started the registered uninstaller for {title}."),
        });
    }

    // Local unins*.exe in the install folder.
    if let Some(dir) = install_dir.as_deref() {
        if let Some(unins) = find_unins_exe(dir) {
            run_uninstaller(&unins)?;
            return Ok(UninstallResult {
                ok: true,
                action: "uninstaller".into(),
                message: format!("Started the uninstaller for {title}."),
            });
        }
        crate::util::open_folder(dir)?;
        return Ok(UninstallResult {
            ok: true,
            action: "folder".into(),
            message: format!(
                "No automatic uninstaller was found — opened the install folder for {title}."
            ),
        });
    }

    Ok(UninstallResult {
        ok: false,
        action: "none".into(),
        message: format!(
            "No install location or uninstaller is known for {title}. You can remove it from the library instead."
        ),
    })
}

fn steam_app_id(game_id: &str) -> String {
    // Steam scanner stores the numeric app id as the game id; tolerate
    // "steam::123" forms defensively.
    let raw = game_id.rsplit("::").next().unwrap_or(game_id).trim();
    if raw.chars().all(|c| c.is_ascii_digit()) && !raw.is_empty() {
        raw.to_string()
    } else {
        String::new()
    }
}

fn epic_app_name(game_id: &str, data: &serde_json::Value) -> String {
    string_field(data, &["appName", "app_name", "executable"])
        .filter(|s| !s.contains("://") && !s.contains('\\'))
        .unwrap_or_else(|| game_id.rsplit("::").next().unwrap_or(game_id).to_string())
}

fn open_uri(uri: &str) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", uri])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn run_uninstaller(path: &str) -> Result<(), String> {
    std::process::Command::new(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn find_unins_exe(dir: &str) -> Option<String> {
    let root = std::path::Path::new(dir);
    if !root.is_dir() {
        return None;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return None;
    };
    let mut best: Option<std::path::PathBuf> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if path.is_file() && name.starts_with("unins") && name.ends_with(".exe") {
            // Prefer unins000.exe over helpers.
            if name == "unins000.exe" {
                return Some(path.display().to_string());
            }
            if best.is_none() {
                best = Some(path);
            }
        }
    }
    best.map(|p| p.display().to_string())
}

fn find_uninstall_string(install_dir: Option<&str>, title: &str) -> Option<String> {
    use winreg::enums::*;
    use winreg::RegKey;

    const ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    let want_dir = install_dir
        .map(|s| s.trim_end_matches(['\\', '/']).to_lowercase())
        .filter(|s| !s.is_empty());
    let want_title = title.trim().to_lowercase();
    let mut name_match: Option<String> = None;

    for (hive, flags) in [
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, KEY_READ),
    ] {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(ROOT, flags) else {
            continue;
        };
        for sub in root.enum_keys().flatten() {
            let Ok(key) = root.open_subkey_with_flags(&sub, flags) else {
                continue;
            };
            let get = |name: &str| key.get_value::<String, _>(name).ok();
            let Some(uninstall) = get("UninstallString")
                .or_else(|| get("QuietUninstallString"))
                .filter(|s| !s.trim().is_empty()) else { continue; };
            let loc = get("InstallLocation").unwrap_or_default();
            let loc_norm = loc.trim_matches('"').trim_end_matches(['\\', '/']).to_lowercase();
            if let Some(ref wd) = want_dir {
                if !loc_norm.is_empty() && (loc_norm == *wd || wd.starts_with(&loc_norm) || loc_norm.starts_with(wd)) {
                    return Some(uninstall);
                }
            }
            let disp = get("DisplayName").unwrap_or_default().trim().to_lowercase();
            if !want_title.is_empty() && !disp.is_empty() && (disp == want_title || disp.contains(&want_title)) {
                name_match.get_or_insert(uninstall);
            }
        }
    }
    name_match
}

fn run_uninstall_string(cmd: &str) -> Result<(), String> {
    let trimmed = cmd.trim().trim_matches('"').to_string();
    let lower = trimmed.to_lowercase();
    // MSI uninstallers work best via msiexec; others can be spawned directly
    // through cmd to preserve their quoting.
    if lower.starts_with("msiexec") {
        return std::process::Command::new("cmd")
            .args(["/C", cmd.trim()])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string());
    }
    std::process::Command::new("cmd")
        .args(["/C", cmd.trim()])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Settings are stored flat (theme, accent, minimizeToTray, gameOptions, …);
/// the frontend spreads this object straight into its state.
#[tauri::command]
pub fn get_settings() -> Result<serde_json::Value, String> {
    let dir = app_dir();
    let mut settings = crate::settings::load_settings(&dir).settings;
    if !settings.is_object() {
        settings = serde_json::json!({});
    }
    let startup = crate::settings::load_startup(&dir);
    if let Some(obj) = settings.as_object_mut() {
        obj.insert("auto_launch".into(), serde_json::json!(startup.auto_launch));
    }
    Ok(settings)
}

#[tauri::command]
pub fn save_settings(settings: serde_json::Value) -> Result<serde_json::Value, String> {
    let dir = app_dir();
    let auto_launch = settings
        .get("auto_launch")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    crate::settings::save_settings(&dir, &settings)?;
    crate::settings::save_startup(&dir, auto_launch)?;
    Ok(settings)
}
