use crate::util::{Game, LauncherStatus};
use std::path::PathBuf;
use std::collections::HashSet;

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let installed = find_xbox_dir().is_some();
    let running = is_xbox_running();

    let dir = match find_xbox_dir() {
        Some(d) => d,
        None => {
            return (
                vec![],
                LauncherStatus {
                    name: "Xbox".into(),
                    icon: "icons/xbox.png".into(),
                    running,
                    installed,
                    games_count: 0,
                    color: None,
                    icon_color: None,
                },
            );
        }
    };

    let mut games: Vec<Game> = Vec::new();
    let mut seen = HashSet::new();

    if let Some(found) = scan_xbox_games(&dir) {
        for g in found {
            if !seen.contains(&g.game_id) {
                seen.insert(g.game_id.clone());
                games.push(g);
            }
        }
    }

    let count = games.len();
    (
        games,
        LauncherStatus {
            name: "Xbox".into(),
            icon: "icons/xbox.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn find_xbox_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf_x86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);

    let candidates: Vec<PathBuf> = [
        pf.clone().map(|p| p.join("WindowsApps").join("Xbox")),
        pf_x86.clone().map(|p| p.join("WindowsApps").join("Xbox")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for c in candidates {
        if c.join("Xbox.Game.Shell").exists() || c.join("Xbox.Them.)elcomeScreen").exists() {
            return Some(c);
        }
    }

    None
}

fn is_xbox_running() -> bool {
    crate::procs::is_running("Xbox.exe")
}

fn scan_xbox_games(_dir: &PathBuf) -> Option<Vec<Game>> {
    // Xbox games live in WindowsApps and are listed by the Store, not the
    // uninstall registry — nothing to find here yet.
    Some(Vec::new())
}
