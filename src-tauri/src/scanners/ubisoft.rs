use crate::util::{Game, LauncherStatus};
use std::path::PathBuf;
use std::collections::HashSet;

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let installed = find_ubisoft_dir().is_some();
    let running = is_ubisoft_running();

    let dir = match find_ubisoft_dir() {
        Some(d) => d,
        None => {
            return (
                vec![],
                LauncherStatus {
                    name: "Ubisoft".into(),
                    icon: "icons/ubisoft.png".into(),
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

    if let Some(found) = scan_ubisoft_games(&dir) {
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
            name: "Ubisoft".into(),
            icon: "icons/ubisoft.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn find_ubisoft_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf_x86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);

    let candidates: Vec<PathBuf> = [
        pf.clone().map(|p| p.join("Ubisoft").join("Ubisoft Game Launcher")),
        pf_x86.clone().map(|p| p.join("Ubisoft").join("Ubisoft Game Launcher")),
        pf.clone().map(|p| p.join("Ubisoft").join("Launcher")),
        pf_x86.map(|p| p.join("Ubisoft").join("Launcher")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for c in candidates {
        if c.join("UbisoftGameLauncher.exe").exists() {
            return Some(c);
        }
    }

    None
}

fn is_ubisoft_running() -> bool {
    crate::procs::is_running("UbisoftGameLauncher.exe")
}

fn scan_ubisoft_games(_dir: &PathBuf) -> Option<Vec<Game>> {
    Some(crate::util::registry_games("ubisoft", &["Ubisoft"]))
}
