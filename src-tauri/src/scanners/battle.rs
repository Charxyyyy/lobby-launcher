use crate::util::{Game, LauncherStatus};
use std::path::PathBuf;
use std::collections::HashSet;

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let installed = find_battle_dir().is_some();
    let running = is_battle_running();

    let dir = match find_battle_dir() {
        Some(d) => d,
        None => {
            return (
                vec![],
                LauncherStatus {
                    name: "Battle.net".into(),
                    icon: "icons/battlenet.png".into(),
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

    if let Some(found) = scan_battle_games(&dir) {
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
            name: "Battle.net".into(),
            icon: "icons/battlenet.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn find_battle_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf_x86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);

    let candidates: Vec<PathBuf> = [
        pf.clone().map(|p| p.join("Battle.net")),
        pf_x86.clone().map(|p| p.join("Battle.net")),
        pf.clone().map(|p| p.join("Blizzard Entertainment").join("Battle.net")),
        pf_x86.map(|p| p.join("Blizzard Entertainment").join("Battle.net")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for c in candidates {
        if c.join("Battle.net.exe").exists() {
            return Some(c);
        }
    }

    None
}

fn is_battle_running() -> bool {
    crate::procs::is_running("Battle.net.exe")
}

fn scan_battle_games(_dir: &PathBuf) -> Option<Vec<Game>> {
    Some(crate::util::registry_games("battle", &["Blizzard Entertainment", "Blizzard"]))
}
