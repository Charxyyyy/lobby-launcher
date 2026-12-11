/* Playtime tracking for launchers that expose no local playtime store
   (Epic, EA). A session is any process running from inside the game's
   install folder — the right anchor because Epic games re-launch themselves
   (FortniteBootstrapper → FortniteClient-Win64-Shipping), so matching one
   exe name would end sessions early. Anti-cheat and elevation can hide a
   process's exe path from us while its image name stays readable, so the
   game's own binary names act as a second signal (see candidate_names).
   Minutes accumulate in settings.json → trackedPlaytime, and the frontend
   adds them on top of the launcher-reported playtime (Epic/EA only, where
   nothing else exists). Every decision is appended to track.log. */

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sysinfo::{ProcessesToUpdate, System};

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Append one diagnostic line; tracking used to fail silently, and the only
/// way to tell "game never started" from "process invisible to us" is a log.
fn log_track(line: &str) {
    let dir = crate::util::appdata_dir();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("track.log");
    let secs = unix_now();
    let _ = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| {
            use std::io::Write;
            writeln!(f, "[{}] {}", secs, line)
        });
}

fn file_name_lower(path: &str) -> Option<String> {
    let name = Path::new(path).file_name()?.to_string_lossy().to_lowercase();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Process image names that mean "this game is running".
///
/// The directory check below is the precise one, but anti-cheat drivers and
/// elevation hide a process's exe *path* from every other program while the
/// image *name* stays readable (Fortnite/EAC is the classic case), so a
/// path-only check silently never sees the game. Reading the game's own
/// binaries once at launch gives us those names up front.
fn candidate_names(install_dir: &str, exe_path: &str) -> HashSet<String> {
    let mut all: HashSet<String> = HashSet::new();
    if let Some(n) = file_name_lower(exe_path) {
        all.insert(n);
    }
    let root = Path::new(install_dir);
    let mut dirs: Vec<PathBuf> = vec![root.to_path_buf()];
    if let Ok(rd) = fs::read_dir(root) {
        for e in rd.flatten().take(40) {
            let p = e.path();
            if p.is_dir() {
                // Unreal layout: <Install>\<Game>\Binaries\Win64\*.exe
                let win64 = p.join("Binaries").join("Win64");
                if win64.is_dir() {
                    dirs.push(win64);
                }
            }
        }
    }
    let engine = root.join("Engine").join("Binaries").join("Win64");
    if engine.is_dir() {
        dirs.push(engine);
    }
    for d in dirs {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten().take(400) {
                if let Some(n) = file_name_lower(&e.path().to_string_lossy()) {
                    if n.ends_with(".exe") {
                        all.insert(n);
                    }
                }
            }
        }
    }
    // Drop helpers that ship with many titles (crash reporters, CEF hosts,
    // installers, anti-cheat bootstrappers): one of those running would
    // otherwise look like this game is running.
    all.retain(|n| {
        const SHARED: [&str; 11] = [
            "crashreportclient",
            "unrealcefsubprocess",
            "unrealfsubprocess",
            "unitycrashhandler",
            "easyanticheat",
            "battleye",
            "eossdk",
            "vc_redist",
            "dxsetup",
            "unins",
            "setup",
        ];
        !SHARED.iter().any(|bad| n.contains(bad))
    });
    all
}

/// True while any process runs from inside `install_dir` (or, when the path
/// is hidden from us by anti-cheat/elevation, bears one of the game's own
/// process names).
fn game_running(sys: &mut System, install_dir: &str, names: &HashSet<String>) -> bool {
    let root = install_dir.replace('/', "\\").to_lowercase();
    let root = root.trim_end_matches('\\').to_string();
    if root.is_empty() && names.is_empty() {
        return false;
    }
    sys.refresh_processes(ProcessesToUpdate::All, true);
    for p in sys.processes().values() {
        if let Some(exe) = p.exe() {
            let path = exe.to_string_lossy().to_lowercase();
            if !root.is_empty() && path.starts_with(&root) {
                return true;
            }
        }
        if !names.is_empty() {
            let name = p.name().to_string_lossy().to_lowercase();
            if names.contains(&name) {
                return true;
            }
        }
    }
    false
}

/// Stamp last-played immediately so Recent/Hero update without a rescan.
pub fn mark_launched(game_id: &str) {
    if let Some(mut lib) = crate::scanners::load_cached_library() {
        let now = unix_now();
        for g in lib.games.iter_mut() {
            if g.id == game_id {
                g.last_played_epoch = Some(now);
                break;
            }
        }
        crate::scanners::save_library(&lib);
    }
}

/// Bank minutes and return the new total for that game.
fn add_tracked_minutes(game_id: &str, minutes: u64) -> u64 {
    let mut settings = crate::util::load_settings();
    let mut total = 0;
    if let Some(obj) = settings.as_object_mut() {
        let slot = obj
            .entry("trackedPlaytime")
            .or_insert_with(|| serde_json::json!({}));
        if let Some(map) = slot.as_object_mut() {
            let prev = map.get(game_id).and_then(|v| v.as_u64()).unwrap_or(0);
            total = prev + minutes;
            map.insert(game_id.to_string(), serde_json::json!(total));
        }
    }
    let _ = crate::util::save_settings_value(&settings);
    total
}

/* ---- crash-safe session marker ----
   A session is tracked in memory, so closing Lobby mid-game used to throw the
   hours away silently. Once the game is seen running we persist {gameId,
   start, lastSeen}; the marker is updated on every poll, removed when the
   session is banked, and any marker left behind by a closed Lobby is banked
   on the next start — using lastSeen, so idle time after the close isn't
   counted. */

fn marker_path() -> PathBuf {
    crate::util::appdata_dir().join("session.json")
}

fn write_marker(game_id: &str, start: i64, last_seen: i64) {
    let _ = fs::create_dir_all(crate::util::appdata_dir());
    let v = serde_json::json!({ "gameId": game_id, "start": start, "lastSeen": last_seen });
    let _ = fs::write(marker_path(), v.to_string());
}

fn clear_marker() {
    let _ = fs::remove_file(marker_path());
}

/// Bank a session left over from a previous run of Lobby, if any.
pub fn recover_stale_session() {
    let Ok(text) = fs::read_to_string(marker_path()) else {
        return;
    };
    clear_marker();
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    let (Some(id), Some(start), Some(last)) = (
        v.get("gameId").and_then(|x| x.as_str()),
        v.get("start").and_then(|x| x.as_i64()),
        v.get("lastSeen").and_then(|x| x.as_i64()),
    ) else {
        return;
    };
    // 12h cap, same as a live session; never count backwards
    let secs = (last - start).clamp(0, 12 * 3600) as u64;
    let minutes = secs / 60;
    if minutes == 0 {
        log_track(&format!("{}: leftover session under a minute — dropped", id));
        return;
    }
    let total = add_tracked_minutes(id, minutes);
    log_track(&format!(
        "{}: recovered {}m from a session that outlived Lobby, total {}m",
        id, minutes, total
    ));
}

/// Watch one launch in the background: wait for the game to appear, then
/// until it exits, then bank the elapsed minutes and tell the UI, so the
/// new hours appear without restarting Lobby.
pub fn track_session(
    app: tauri::AppHandle,
    game_id: String,
    install_dir: String,
    exe_path: String,
) {
    if install_dir.trim().is_empty() {
        log_track(&format!("{}: no install dir — not tracking", game_id));
        return;
    }
    std::thread::spawn(move || {
        let names = candidate_names(&install_dir, &exe_path);
        log_track(&format!(
            "{}: watching {} ({} process names)",
            game_id, install_dir, names.len()
        ));
        let mut sys = System::new();
        // give the launcher/update shims up to 3 minutes to reach the game
        let wait_start = Instant::now();
        let mut appeared = false;
        while wait_start.elapsed() < Duration::from_secs(180) {
            if game_running(&mut sys, &install_dir, &names) {
                appeared = true;
                break;
            }
            std::thread::sleep(Duration::from_secs(5));
        }
        if !appeared {
            log_track(&format!(
                "{}: no game process seen within {}s — nothing banked",
                game_id, 180
            ));
            return;
        }
        log_track(&format!(
            "{}: game running after {}s",
            game_id,
            wait_start.elapsed().as_secs()
        ));
        let play_start = Instant::now();
        let started_at = unix_now();
        write_marker(&game_id, started_at, started_at);
        loop {
            std::thread::sleep(Duration::from_secs(20));
            let alive = game_running(&mut sys, &install_dir, &names);
            write_marker(&game_id, started_at, unix_now());
            if !alive {
                break;
            }
            // 12h cap: a game left open overnight shouldn't count forever
            if play_start.elapsed() > Duration::from_secs(12 * 3600) {
                break;
            }
        }
        let minutes = play_start.elapsed().as_secs() / 60;
        clear_marker();
        if minutes == 0 {
            log_track(&format!(
                "{}: session under a minute — nothing banked",
                game_id
            ));
            return;
        }
        let total = add_tracked_minutes(&game_id, minutes);
        log_track(&format!(
            "{}: banked {}m, total {}m",
            game_id, minutes, total
        ));
        let _ = app.emit(
            "playtime-updated",
            serde_json::json!({
                "gameId": game_id,
                "minutes": total,
                "sessionMinutes": minutes
            }),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn child_ping() -> std::process::Child {
        let child = std::process::Command::new("ping")
            .args(["-n", "20", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("spawn ping");
        std::thread::sleep(Duration::from_millis(1200));
        child
    }

    #[test]
    fn detects_process_running_from_dir() {
        // A long-running process rooted in System32 stands in for a game.
        let mut child = child_ping();
        let mut sys = System::new();
        let found = game_running(&mut sys, "C:\\Windows\\System32", &HashSet::new());
        let _ = child.kill();
        assert!(found, "expected a process under System32 to be detected");
    }

    #[test]
    fn detects_by_process_name_when_path_is_hidden() {
        // Anti-cheat hides the exe path but not the image name, so the name
        // fallback must still see the game (this is the Fortnite case).
        let mut child = child_ping();
        let names: HashSet<String> = ["ping.exe".to_string()].into_iter().collect();
        let mut sys = System::new();
        let found = game_running(&mut sys, "C:\\definitely\\not\\a\\game", &names);
        let _ = child.kill();
        assert!(found, "expected the process name fallback to detect ping");
    }

    #[test]
    fn missing_dir_is_never_running() {
        let mut sys = System::new();
        assert!(!game_running(&mut sys, "C:\\definitely\\not\\a\\game", &HashSet::new()));
        assert!(!game_running(&mut sys, "", &HashSet::new()));
    }

    #[test]
    fn candidate_names_pick_up_unreal_client_binaries() {
        // Build a fake Fortnite-shaped install and check the client process
        // name is among the candidates, while a shared helper is not.
        let root = std::env::temp_dir().join("lobby_track_test").join("Fortnite");
        let bin = root.join("FortniteGame").join("Binaries").join("Win64");
        fs::create_dir_all(&bin).unwrap();
        for f in [
            "FortniteClient-Win64-Shipping.exe",
            "FortniteLauncher.exe",
            "CrashReportClient.exe",
        ] {
            fs::write(bin.join(f), b"").unwrap();
        }
        let names = candidate_names(
            &root.to_string_lossy(),
            &bin.join("FortniteBootstrapper.exe").to_string_lossy(),
        );
        let _ = fs::remove_dir_all(&root);
        assert!(names.contains("fortniteclient-win64-shipping.exe"), "got {:?}", names);
        assert!(names.contains("fortnitebootstrapper.exe"));
        assert!(!names.contains("crashreportclient.exe"), "shared helper leaked in: {:?}", names);
    }
}
