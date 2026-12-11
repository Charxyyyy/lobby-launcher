use crate::util::Game;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Instant;

pub mod battle;
pub mod ea;
pub mod emulators;
pub mod epic;
pub mod gog;
pub mod rockstar;
pub mod riot;
pub mod steam;
pub mod ubisoft;
pub mod wargaming;
pub mod xbox;

/// Every launcher is scanned at once.
///
/// The scanners are independent, disk-bound and each one probes a handful of
/// candidate folders, so running them sequentially made a full scan wait for
/// the sum of all of them. Running them on their own threads costs nothing
/// (no shared state) and brings a scan down to roughly the slowest launcher.
///
/// Results are joined in a fixed order — Steam first — because the first
/// scanner to report a game id owns that entry.
fn norm_path(p: &str) -> String {
    p.trim()
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_lowercase()
}

fn merge_game_meta(base: &mut Game, other: &Game) {
    // Keep the richest metadata: covers (Steam CDN is usually best),
    // playtime/last-played, executable, size, version.
    if base.cover.as_deref().unwrap_or("").is_empty() {
        base.cover = other.cover.clone();
    } else if other.cover.as_deref().map(|c| c.contains("steamstatic")).unwrap_or(false)
        && !base.cover.as_deref().unwrap_or("").contains("steamstatic")
    {
        // Prefer Steam's official cover art when available.
        base.cover = other.cover.clone();
    }
    if base.executable.is_none() {
        base.executable = other.executable.clone();
    }
    if base.install_size_bytes.is_none() {
        base.install_size_bytes = other.install_size_bytes;
    }
    if base.version.is_none() {
        base.version = other.version.clone();
    }
    let base_play = base.playtime_seconds.unwrap_or(0);
    let other_play = other.playtime_seconds.unwrap_or(0);
    if other_play > base_play {
        base.playtime_seconds = other.playtime_seconds;
        if !other.playtime_formatted.is_empty() {
            base.playtime_formatted = other.playtime_formatted.clone();
        }
    }
    if base.last_played.is_none() {
        base.last_played = other.last_played.clone();
    }
    if base.publisher.is_none() {
        base.publisher = other.publisher.clone();
    }
}

/// Brand a store-installed game (e.g. bought on Steam) as its publisher's
/// game while keeping the store's artwork/hours and the working install info.
fn apply_publisher_brand(store_game: &mut Game, publisher_game: &Game) {
    let pub_name = match publisher_game.launcher.to_lowercase().as_str() {
        "ea" => "EA",
        "ubisoft" => "Ubisoft",
        "battle" | "battle.net" | "battlenet" => "Blizzard",
        "rockstar" => "Rockstar",
        "gog" => "GOG",
        "wargaming" => "Wargaming.net",
        _ => publisher_game.launcher.as_str(),
    };
    store_game.publisher = Some(pub_name.to_string());
    store_game.display_launcher = Some(launcher_key(&publisher_game.launcher));
    merge_game_meta(store_game, publisher_game);
}

/// Cross-scanner dedup: the same install can be found by a store scanner
/// (Steam/Epic/GOG library) and by a publisher registry scan (EA/Ubisoft/etc).
/// Keeps one entry and, when an EA-published game is bought on Steam, brands
/// it as EA while keeping Steam's artwork, hours and install/launch info.
fn dedup_games(found: Vec<Game>) -> Vec<Game> {
    let mut out: Vec<Game> = Vec::new();
    let mut by_dir: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for game in found {
        // ROMs in one folder share a directory but are separate games, so an
        // emulator entry is never merged by folder.
        let dir_key = if game.launcher == "emulator" {
            None
        } else {
            game.install_dir
                .as_deref()
                .map(norm_path)
                .filter(|s| !s.is_empty())
        };

        if let Some(ref dk) = dir_key {
            if let Some(&idx) = by_dir.get(dk) {
                let existing_is_store = matches!(
                    out[idx].launcher.to_lowercase().as_str(),
                    "steam" | "epic games" | "epic" | "gog"
                );
                let incoming_is_store = matches!(
                    game.launcher.to_lowercase().as_str(),
                    "steam" | "epic games" | "epic" | "gog"
                );
                let existing_is_publisher = matches!(
                    out[idx].launcher.to_lowercase().as_str(),
                    "ea" | "ubisoft" | "battle" | "battle.net" | "rockstar"
                );
                let incoming_is_publisher = matches!(
                    game.launcher.to_lowercase().as_str(),
                    "ea" | "ubisoft" | "battle" | "battle.net" | "rockstar"
                );

                if existing_is_store && incoming_is_publisher {
                    apply_publisher_brand(&mut out[idx], &game);
                } else if incoming_is_store && existing_is_publisher {
                    let mut merged = game;
                    apply_publisher_brand(&mut merged, &out[idx]);
                    merge_game_meta(&mut merged, &out[idx]);
                    out[idx] = merged;
                } else {
                    merge_game_meta(&mut out[idx], &game);
                }
                continue;
            }
        }

        let new_idx = out.len();
        if let Some(dk) = dir_key {
            by_dir.insert(dk, new_idx);
        }
        out.push(game);
    }
    out
}

pub fn scan() -> (Vec<Game>, Vec<crate::util::LauncherStatus>, String) {
    type ScanFn = fn() -> (Vec<Game>, crate::util::LauncherStatus);
    let scanners: [ScanFn; 11] = [
        steam::scan,
        epic::scan,
        xbox::scan,
        battle::scan,
        ubisoft::scan,
        ea::scan,
        rockstar::scan,
        wargaming::scan,
        gog::scan,
        riot::scan,
        emulators::scan,
    ];

    let handles: Vec<_> = scanners
        .into_iter()
        .map(|scan_fn| {
            std::thread::spawn(move || {
                let started = Instant::now();
                let result = scan_fn();
                (result, started.elapsed())
            })
        })
        .collect();

    let mut found_all: Vec<Game> = Vec::new();
    let mut statuses: Vec<crate::util::LauncherStatus> = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut log_lines: Vec<String> = Vec::new();
    let scan_started = Instant::now();

    for handle in handles {
        let Ok(((found, status), elapsed)) = handle.join() else {
            log_lines.push("[scanner] a launcher scanner panicked and was skipped".to_string());
            continue;
        };
        let name = status.name.clone();
        let installed = status.installed;
        let running = status.running;
        let count = found.len();
        log_lines.push(format!(
            "[{name}] {} · {} game{} · {} ms{}",
            if installed { "installed" } else { "not found" },
            count,
            if count == 1 { "" } else { "s" },
            elapsed.as_millis(),
            if running { " · running" } else { "" },
        ));
        statuses.push(status);
        for game in found {
            if seen_ids.insert(game.game_id.clone()) {
                found_all.push(game);
            }
        }
    }

    let before_dedup = found_all.len();
    let mut games = dedup_games(found_all);
    let merged = before_dedup.saturating_sub(games.len());
    // Enrich installed games with synced Steam playtime/last-played so hours
    // show for Steam installs (and Steam-bought games branded as other pubs).
    crate::integrations::enrich_steam_playtime(&mut games);

    log_lines.sort();
    if merged > 0 {
        log_lines.push(format!("[merge] {merged} duplicate install{} merged", if merged == 1 { "" } else { "s" }));
    }
    let total_ms = scan_started.elapsed().as_millis();
    log_lines.push(format!(
        "[total] {} unique games from {} launchers · {} ms",
        games.len(),
        statuses.len(),
        total_ms
    ));
    let log = log_lines.join("\n");

    (games, statuses, log)
}

/// Launcher id used by the UI (brand icons, filter chips). Scanner modules use
/// display names internally, so map those onto the lowercase keys.
pub fn launcher_key(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "battle.net" | "battlenet" | "blizzard" => "battle".to_string(),
        "epic games" | "epicgames" => "epic".to_string(),
        "riot games" => "riot".to_string(),
        other => other.to_string(),
    }
}

/// The JSON shape the frontend consumes. The Rust Game struct uses snake_case
/// names (game_id/title/cover); the UI reads id/name/coverArt, so both the
/// Tauri command and the dev bridge go through here.
pub fn games_json(games: &[Game]) -> serde_json::Value {
    serde_json::Value::Array(
        games
            .iter()
            .map(|g| {
                let minutes = g.playtime_seconds.map(|s| s / 60).unwrap_or(0);
                let epoch = g
                    .last_played
                    .as_deref()
                    .and_then(|s| s.parse::<i64>().ok());
                serde_json::json!({
                    "id": g.game_id,
                    "game_id": g.game_id,
                    "name": g.title,
                    "title": g.title,
                    "launcher": launcher_key(&g.launcher),
                    "publisher": g.publisher,
                    "displayLauncher": g.display_launcher,
                    "state": g.state,
                    "playable": g.playable,
                    "executable": g.executable,
                    "installPath": g.install_dir,
                    "install_dir": g.install_dir,
                    "installSizeBytes": g.install_size_bytes,
                    "lastPlayed": g.last_played,
                    "lastPlayedEpoch": epoch,
                    "playtimeMin": minutes,
                    "playtime": g.playtime_formatted,
                    "version": g.version,
                    "coverArt": g.cover,
                    "platform": g.display_launcher,
                    "romPath": g.rom_path,
                    "hidden": g.hidden,
                })
            })
            .collect(),
    )
}

/// Scan output with the user's library choices applied.
///
/// The scanners cannot know that a game was removed or hidden — the files are
/// still on disk — so the flag comes from settings here. Everything that shows
/// a library (the Tauri command and the dev bridge) must go through this, or a
/// deleted game reappears on the next scan.
pub fn games_json_with_hidden(games: &[Game]) -> serde_json::Value {
    let mut value = games_json(games);
    let hidden = crate::db::hidden_games();
    if let Some(list) = value.as_array_mut() {
        for game in list.iter_mut() {
            let is_hidden = game
                .get("id")
                .and_then(|v| v.as_str())
                .map(|id| hidden.contains(id))
                .unwrap_or(false);
            game["hidden"] = serde_json::json!(is_hidden);
        }
    }
    value
}

pub fn statuses_json(statuses: &[crate::util::LauncherStatus]) -> serde_json::Value {
    serde_json::Value::Array(
        statuses
            .iter()
            .map(|s| {
                serde_json::json!({
                    "launcher": launcher_key(&s.name),
                    "name": s.name,
                    "icon": s.icon,
                    "installed": s.installed,
                    "running": s.running,
                    "count": s.games_count,
                    "games_count": s.games_count,
                    "error": "",
                })
            })
            .collect(),
    )
}

/// Full scan result in the shape the frontend + dev bridge expect.
pub fn run_scan(_force: Option<&str>) -> serde_json::Value {
    let (games, statuses, log) = scan();
    let covers = list_custom_covers(&crate::util::app_image_dir(&crate::util::app_dir()));
    serde_json::json!({
        "games": games_json_with_hidden(&games),
        "launcherStatuses": statuses_json(&statuses),
        "launcher_statuses": statuses_json(&statuses),
        // the Tauri command's key, so the dev bridge reports the same shape
        "statuses": statuses_json(&statuses),
        "customCoversAvailable": covers,
        "log": log,
    })
}

/// Launch a scanned game by id (used by the dev bridge).
pub fn launch_by_id(id: &str) -> Result<(), String> {
    let (games, _, _) = scan();
    let game = games
        .into_iter()
        .find(|g| g.game_id == id)
        .ok_or_else(|| format!("game {} not found", id))?;
    let exe = game
        .executable
        .ok_or_else(|| "no executable for this game".to_string())?;
    crate::util::launch_game(&exe, &[], None, &[])
        .map(|_| ())
        .ok_or_else(|| "launch failed".to_string())
}

pub fn list_custom_covers(dir: &PathBuf) -> Vec<String> {
    let mut out = Vec::new();
    if dir.exists() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file()
                    && path.extension().map_or(false, |ext| ext == "png" || ext == "jpg")
                {
                    if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                        out.push(name.to_string());
                    }
                }
            }
        }
    }
    out
}
