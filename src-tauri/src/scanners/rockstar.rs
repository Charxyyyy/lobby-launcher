use crate::util::{find_main_executable_hinted, get_reg_value, uninstall_entries, Game, LauncherStatus};
use std::collections::HashSet;
use std::path::PathBuf;

/// Rockstar's install data is inconsistent: the launcher can live on any drive,
/// and GTA V / RDR2 entries usually carry `InstallFolder` rather than the
/// `InstallLocation` that Windows' Apps & features list uses. Reading only
/// %ProgramFiles%\Rockstar Games\Launcher therefore missed real installs, so
/// this scanner also reads the launcher's own registry keys, the uninstall
/// list, and the per-game install keys.
const KNOWN_GAMES: &[(&str, &str, &str, i64)] = &[
    ("Grand Theft Auto V", "grand-theft-auto-v", r"SOFTWARE\Rockstar Games\Grand Theft Auto V", 271590),
    ("Red Dead Redemption 2", "red-dead-redemption-2", r"SOFTWARE\Rockstar Games\Red Dead Redemption 2", 1174180),
    ("Grand Theft Auto IV", "grand-theft-auto-iv", r"SOFTWARE\Rockstar Games\Grand Theft Auto IV", 12210),
    ("Max Payne 3", "max-payne-3", r"SOFTWARE\Rockstar Games\Max Payne 3", 204100),
    ("L.A. Noire", "la-noire", r"SOFTWARE\Rockstar Games\L.A. Noire", 110800),
];

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let dir = find_rockstar_dir();
    let running = is_rockstar_running();

    let mut games: Vec<Game> = Vec::new();
    let mut seen_dirs: HashSet<String> = HashSet::new();

    // Apps & features entries first: they carry the display name and size.
    // Rockstar publishes the launcher and Social Club too — those are
    // programs, not games, so they must not turn into library cards.
    for game in crate::util::registry_games("rockstar", &["rockstar games", "rockstar"]) {
        if is_launcher_entry(&game.title) {
            continue;
        }
        let key = normalized_dir(&game);
        if seen_dirs.insert(key) {
            games.push(game);
        }
    }

    // Then the per-title registry keys, which are present even when the
    // uninstall entry has no InstallLocation.
    for (title, slug, key, appid) in KNOWN_GAMES {
        let Some(folder) = install_folder(key) else { continue };
        let game = game_from_dir(title, slug, *appid, folder);
        let dir_key = normalized_dir(&game);
        if seen_dirs.insert(dir_key) {
            games.push(game);
        }
    }

    // A registry hit proves the launcher is installed even if the exe lives
    // outside the folders we guessed.
    let installed = dir.is_some() || !games.is_empty();
    let count = games.len();

    (
        games,
        LauncherStatus {
            name: "Rockstar".into(),
            icon: "icons/rockstar.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

/// "Rockstar Games Launcher", "Rockstar Games Social Club" and similar
/// helper programs are published under the Rockstar name but are not games.
fn is_launcher_entry(title: &str) -> bool {
    let t = title.trim().to_lowercase();
    t.contains("launcher") || t.contains("social club")
}

fn normalized_dir(game: &Game) -> String {
    game.install_dir
        .as_deref()
        .unwrap_or("")
        .trim()
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_lowercase()
}

fn install_folder(key: &str) -> Option<PathBuf> {
    for value in ["InstallFolder", "InstallLocation", "InstallDir", "InstallPath"] {
        if let Some(path) = get_reg_value(key, value) {
            if path.exists() {
                return Some(path);
            }
        }
    }
    None
}

fn game_from_dir(title: &str, slug: &str, appid: i64, dir: PathBuf) -> Game {
    let executable = find_main_executable_hinted(&dir, &[title]);
    Game {
        game_id: format!("rockstar::{slug}"),
        title: title.into(),
        launcher: "rockstar".into(),
        state: "Installed".into(),
        playable: executable.is_some(),
        executable: executable.map(|p| p.display().to_string()),
        install_dir: Some(dir.display().to_string()),
        install_size_bytes: None,
        last_played: None,
        playtime_seconds: None,
        playtime_formatted: String::new(),
        version: None,
        cover: Some(format!(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900.jpg"
        )),
        hidden: false,
        publisher: Some("Rockstar".into()),
        display_launcher: None,
        rom_path: None,
    }
}

fn find_rockstar_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    // The launcher's own keys name the folder even when it is not on C:.
    for key in [
        r"SOFTWARE\Rockstar Games\Launcher",
        r"SOFTWARE\Rockstar Games\Social Club",
    ] {
        for value in ["InstallFolder", "InstallLocation", "InstallDir"] {
            if let Some(path) = get_reg_value(key, value) {
                candidates.push(path);
            }
        }
    }

    // Apps & features: "Rockstar Games Launcher" / "Rockstar Games Social Club".
    for app in uninstall_entries() {
        let name = app.name.to_lowercase();
        if name.contains("rockstar") && (name.contains("launcher") || name.contains("social club")) {
            if let Some(dir) = app.install_dir {
                candidates.push(dir);
            }
        }
    }

    for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        if let Some(root) = std::env::var_os(var).map(PathBuf::from) {
            candidates.push(root.join("Rockstar Games").join("Launcher"));
            candidates.push(root.join("Rockstar Games").join("Social Club"));
        }
    }

    for candidate in candidates {
        if candidate.join("RockstarGamesLauncher.exe").exists()
            || candidate.join("SocialClubHelper.exe").exists()
        {
            return Some(candidate);
        }
    }

    None
}

fn is_rockstar_running() -> bool {
    crate::procs::is_running("RockstarGamesLauncher.exe") || crate::procs::is_running("PlayGTAV.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_and_social_club_are_not_games() {
        assert!(is_launcher_entry("Rockstar Games Launcher"));
        assert!(is_launcher_entry("Rockstar Games Social Club"));
        assert!(is_launcher_entry("Social Club"));
        assert!(!is_launcher_entry("Grand Theft Auto V"));
        assert!(!is_launcher_entry("Grand Theft Auto V Legacy"));
        assert!(!is_launcher_entry("Red Dead Redemption 2"));
        assert!(!is_launcher_entry("L.A. Noire"));
    }
}
