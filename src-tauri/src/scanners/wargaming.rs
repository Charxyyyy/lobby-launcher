use crate::util::{Game, LauncherStatus};
use std::path::PathBuf;
use std::collections::HashSet;

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let installed = find_wargaming_dir().is_some();
    let running = is_wargaming_running();

    let dir = match find_wargaming_dir() {
        Some(d) => d,
        None => {
            return (
                vec![],
                LauncherStatus {
                    name: "Wargaming".into(),
                    icon: "icons/wargaming.png".into(),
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

    if let Some(found) = scan_wargaming_games(&dir) {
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
            name: "Wargaming".into(),
            icon: "icons/wargaming.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn find_wargaming_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf_x86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);

    let candidates: Vec<PathBuf> = [
        pf.clone().map(|p| p.join("Wargaming").join("Wargaming.net")),
        pf_x86.clone().map(|p| p.join("Wargaming").join("Wargaming.net")),
        pf.clone().map(|p| p.join("Wargaming").join("WC3")),
        pf_x86.map(|p| p.join("Wargaming").join("WC3")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for c in candidates {
        if c.join("WargamingLauncher.exe").exists() {
            return Some(c);
        }
    }

    None
}

fn is_wargaming_running() -> bool {
    crate::procs::is_running("WargamingLauncher.exe")
}

fn scan_wargaming_games(_dir: &PathBuf) -> Option<Vec<Game>> {
    Some(crate::util::registry_games("wargaming", &["Wargaming"]))
}
