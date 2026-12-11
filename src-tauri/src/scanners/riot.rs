use crate::util::{Game, LauncherStatus};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/* Riot installs TO <drive>:\Riot Games by default, but accepts any custom
   install directory — on this machine the real root is E:\Hry\Riot Games
   (Riot Client + VALORANT live side by side) while E:\Riot Games exists as a
   stray client-only leftover.

   Discovery runs in three passes, cheapest first:

     1. Riot's own metadata. %ProgramData%\Riot Games\Metadata\*.yaml records
        `product_install_full_path` for every installed Riot product. This is
        the authoritative answer, works for custom install folders and needs
        no drive walking.
     2. Cheap candidates: Program Files and <drive>:\Riot Games, checking for
        Riot Client\RiotClientServices.exe or a game folder at the root.
     3. A shallow walk of every drive, only when 1 and 2 found nothing. It is
        memoised for the life of the process — a rescan in the same session
        must not pay for it twice. */

/// (game id, display title, path of the real executable inside the game folder)
const GAMES: [(&str, &str, &str); 2] = [
    ("valorant", "VALORANT", "VALORANT\\live\\VALORANT.exe"),
    (
        "league_of_legends",
        "League of Legends",
        "League of Legends\\Game\\League of Legends.exe",
    ),
];

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let running = check_riot_running();
    let mut seen: HashSet<String> = HashSet::new();
    let mut games: Vec<Game> = Vec::new();
    let mut roots: Vec<PathBuf> = Vec::new();

    // 1. Riot's metadata is the fastest and most reliable source.
    for (root, install_dir) in metadata_installs() {
        push_unique(&mut roots, root.clone());
        collect_from_install_dir(&root, &install_dir, &mut seen, &mut games);
    }

    // 2. Known locations on every drive.
    for root in find_riot_roots_cheap() {
        push_unique(&mut roots, root.clone());
        collect_games(&root, &mut seen, &mut games);
    }

    // 3. Custom install dirs — only if nothing turned up yet.
    if games.is_empty() {
        for root in find_riot_roots_shallow_cached() {
            push_unique(&mut roots, root.clone());
            collect_games(&root, &mut seen, &mut games);
        }
    }

    let count = games.len();
    (
        games,
        LauncherStatus {
            name: "Riot Games".into(),
            icon: "icons/riot.png".into(),
            running,
            installed: !roots.is_empty(),
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn push_unique(list: &mut Vec<PathBuf>, value: PathBuf) {
    if !list.iter().any(|existing| existing == &value) {
        list.push(value);
    }
}

fn game_for_folder(folder: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let name = folder.trim().to_lowercase();
    GAMES
        .iter()
        .copied()
        .find(|(_, title, _)| title.to_lowercase() == name)
}

/// Adds every installed game under `root` (the "Riot Games" folder).
fn collect_games(root: &Path, seen: &mut HashSet<String>, out: &mut Vec<Game>) {
    for (id, title, rel) in GAMES {
        let dir = root.join(title);
        if !dir.is_dir() {
            continue;
        }
        push_game(id, title, root, &dir, rel, seen, out);
    }
}

/// Adds a single game found through Riot's metadata, where the install folder
/// is known directly (it may sit outside any "Riot Games" root).
fn collect_from_install_dir(
    root: &Path,
    install_dir: &Path,
    seen: &mut HashSet<String>,
    out: &mut Vec<Game>,
) {
    let folder = install_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let Some((id, title, rel)) = game_for_folder(&folder) else {
        return;
    };

    push_game(id, title, root, install_dir, rel, seen, out);
}

fn push_game(
    id: &str,
    title: &str,
    root: &Path,
    dir: &Path,
    rel: &str,
    seen: &mut HashSet<String>,
    out: &mut Vec<Game>,
) {
    if !seen.insert(id.to_string()) {
        return;
    }

    let direct = root.join(rel);
    let in_dir = dir.join(rel);
    let executable = [direct, in_dir]
        .into_iter()
        .find(|candidate| candidate.exists())
        .or_else(|| crate::util::find_main_executable(dir))
        .map(|path| path.display().to_string());

    out.push(Game {
        game_id: id.to_string(),
        title: title.to_string(),
        launcher: "Riot".into(),
        state: "Installed".into(),
        playable: executable.is_some(),
        executable,
        install_dir: Some(dir.display().to_string()),
        install_size_bytes: None,
        last_played: None,
        playtime_seconds: None,
        playtime_formatted: String::new(),
        version: None,
        cover: None,
        hidden: false,
            publisher: None,
            display_launcher: None,
            rom_path: None,
    });
}

/* ---------- pass 1: Riot metadata ---------- */

fn metadata_dir() -> Option<PathBuf> {
    std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .map(|base| base.join("Riot Games").join("Metadata"))
        .filter(|dir| dir.is_dir())
}

/// (install root, install folder) pairs from `product_install_*` lines.
fn metadata_installs() -> Vec<(PathBuf, PathBuf)> {
    let Some(dir) = metadata_dir() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut out: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map_or(true, |ext| ext != "yaml") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };

        let mut full_path: Option<PathBuf> = None;
        let mut install_root: Option<PathBuf> = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(value) = yaml_path_value(trimmed, "product_install_full_path") {
                full_path = Some(value);
            } else if let Some(value) = yaml_path_value(trimmed, "product_install_root") {
                install_root = Some(value);
            }
        }

        let Some(full) = full_path.filter(|p| p.is_dir()) else {
            continue;
        };
        let root = install_root
            .filter(|p| p.is_dir())
            .or_else(|| full.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| full.clone());
        out.push((root, full));
    }
    out
}

/// `product_install_root: 'E:/Riot Games'` → PathBuf("E:\Riot Games").
fn yaml_path_value(line: &str, key: &str) -> Option<PathBuf> {
    let rest = line.strip_prefix(key)?.trim_start().strip_prefix(':')?.trim();
    let rest = rest.trim_matches(|c| c == '\'' || c == '"');
    if rest.is_empty() {
        return None;
    }
    Some(PathBuf::from(rest.replace('/', "\\")))
}

/* ---------- pass 2: known locations ---------- */

/// Cheap candidates: Program Files and <drive>:\Riot Games on every drive.
/// A root only counts when it holds the client or at least one game folder.
fn find_riot_roots_cheap() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(base) = std::env::var_os(var).map(PathBuf::from) {
            candidates.push(base.join("Riot Games"));
        }
    }
    for drive in 'C'..='Z' {
        candidates.push(PathBuf::from(format!("{}:\\Riot Games", drive)));
    }

    candidates
        .into_iter()
        .filter(|base| {
            if !base.is_dir() {
                return false;
            }
            let has_client = base
                .join("Riot Client")
                .join("RiotClientServices.exe")
                .exists();
            let has_games = base.join("VALORANT").is_dir()
                || base.join("League of Legends").is_dir()
                || base.join("Riot Client").is_dir();
            has_client || has_games
        })
        .collect()
}

/* ---------- pass 3: custom installs (memoised) ---------- */

fn find_riot_roots_shallow_cached() -> Vec<PathBuf> {
    static CACHE: OnceLock<Vec<PathBuf>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let mut out = Vec::new();
            for drive in 'C'..='Z' {
                let drive_root = PathBuf::from(format!("{}:\\", drive));
                if !drive_root.is_dir() {
                    continue;
                }
                for dir in walk_dirs(&drive_root, 2) {
                    if dir
                        .join("Riot Client")
                        .join("RiotClientServices.exe")
                        .exists()
                    {
                        push_unique(&mut out, dir);
                    }
                }
                if let Ok(entries) = std::fs::read_dir(&drive_root) {
                    for entry in entries.flatten() {
                        if entry.path().file_name().map_or(false, |n| n == "Riot Games") {
                            push_unique(&mut out, entry.path());
                        }
                    }
                }
            }
            out
        })
        .clone()
}

fn walk_dirs(dir: &Path, depth: u32) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if depth == 0 {
        return out;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            out.push(entry.path());
            out.extend(walk_dirs(&entry.path(), depth - 1));
        }
    }
    out
}

fn check_riot_running() -> bool {
    crate::procs::is_running("RiotClientServices.exe")
}
