use crate::util::{get_reg_value, Game, LauncherStatus};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/* Steam: one install can own several libraries (steamapps folders) on other
   drives — this machine keeps 13 games in E:\SteamLibrary while Steam itself
   sits in Program Files (x86). libraryfolders.vdf is the only place that
   lists them, so scanning just <steam>\steamapps finds almost nothing.
   App ids 228980 (Steamworks Common Redistributables) and the Proton/runtime
   entries are tools, not games, and are skipped. */

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let Some(root) = find_steam_paths() else {
        return (
            vec![],
            LauncherStatus {
                name: "Steam".into(),
                icon: "icons/steam.png".into(),
                running: is_steam_running(),
                installed: false,
                games_count: 0,
                color: None,
                icon_color: None,
            },
        );
    };

    let running = is_steam_running();
    let mut games: Vec<Game> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for library in steam_libraries(&root) {
        let steamapps = library.join("steamapps");
        let Ok(entries) = std::fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(true, |e| e != "acf") {
                continue;
            }
            if let Some(game) = parse_appmanifest(&path, &library) {
                if seen.insert(game.game_id.clone()) {
                    games.push(game);
                }
            }
        }
    }

    let count = games.len();
    (
        games,
        LauncherStatus {
            name: "Steam".into(),
            icon: "icons/steam.png".into(),
            running,
            installed: root.exists(),
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

pub(crate) fn find_steam_paths() -> Option<PathBuf> {
    if let Some(p) = get_reg_value("Software\\Valve\\Steam", "SteamPath") {
        let exe = p.join("Steam.exe");
        if exe.exists() {
            return Some(p);
        }
    }
    if let Some(p) = get_reg_value("Software\\Valve\\Steam", "InstallPath") {
        if p.join("Steam.exe").exists() {
            return Some(p);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(base) = std::env::var_os(var).map(PathBuf::from) {
            candidates.push(base.join("Steam"));
            candidates.push(base.join("valve").join("steam"));
        }
    }
    // Steam is sometimes installed on another drive before being moved.
    for drive in 'C'..='Z' {
        candidates.push(PathBuf::from(format!("{}:\\Steam", drive)));
        candidates.push(PathBuf::from(format!("{}:\\Program Files (x86)\\Steam", drive)));
    }
    candidates.into_iter().find(|p| p.join("Steam.exe").exists())
}

/// `<steam>` plus every library listed in steamapps/libraryfolders.vdf.
pub(crate) fn steam_libraries(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.to_path_buf()];
    let vdf = root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = std::fs::read_to_string(vdf) {
        for line in text.lines() {
            let line = line.trim();
            if !line.starts_with("\"path\"") {
                continue;
            }
            if let Some(value) = quoted_value(line, "path") {
                let p = PathBuf::from(value.replace("\\\\", "\\"));
                if p.join("steamapps").is_dir() && !out.iter().any(|e| e == &p) {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn quoted_value(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let rest = line.split_once(&needle)?.1;
    let start = rest.find('"')? + 1;
    let end = start + rest[start..].find('"')?;
    Some(rest[start..end].to_string())
}

fn is_steam_running() -> bool {
    crate::procs::is_running("steam.exe")
}

fn parse_appmanifest(path: &Path, library: &Path) -> Option<Game> {
    let content = std::fs::read_to_string(path).ok()?;

    let app_id = extract_string(&content, "appid")?;
    // Tools and runtimes are not games.
    const NON_GAMES: [&str; 4] = ["228980", "1070560", "1391110", "1628350"];
    if NON_GAMES.contains(&app_id.as_str()) {
        return None;
    }

    let folder = extract_string(&content, "installdir")?;
    let title = extract_string(&content, "name").unwrap_or_else(|| folder.clone());
    let install_dir = library.join("steamapps").join("common").join(&folder);
    if !install_dir.is_dir() {
        return None;
    }

    let executable = crate::util::find_main_executable_hinted(&install_dir, &[&title, &folder])
        .map(|p| p.display().to_string());

    let size = extract_u64(&content, "SizeOnDisk");
    let last_played = extract_i64(&content, "LastPlayed");

    Some(Game {
        game_id: app_id.clone(),
        title,
        launcher: "Steam".into(),
        state: "Installed".into(),
        playable: executable.is_some(),
        executable,
        install_dir: Some(install_dir.display().to_string()),
        install_size_bytes: size,
        last_played: last_played.map(|t| t.to_string()),
        playtime_seconds: None,
        playtime_formatted: String::new(),
        version: extract_string(&content, "buildid"),
        cover: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900.jpg",
            app_id
        )),
        hidden: false,
            publisher: None,
            display_launcher: None,
            rom_path: None,
    })
}

fn extract_string(content: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let pos = content.find(&pattern)?;
    let rest = &content[pos + pattern.len()..];
    let quote_pos = rest.find('"')?;
    let end_pos = rest[quote_pos + 1..].find('"')?;
    Some(rest[quote_pos + 1..quote_pos + 1 + end_pos].to_string())
}

fn extract_u64(content: &str, key: &str) -> Option<u64> {
    extract_string(content, key).and_then(|s| s.trim().parse().ok())
}

fn extract_i64(content: &str, key: &str) -> Option<i64> {
    extract_string(content, key).and_then(|s| s.trim().parse().ok())
}
