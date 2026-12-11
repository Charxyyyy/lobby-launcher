use crate::util::{Game, LauncherStatus};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/* Epic keeps one JSON manifest per installed app in
   %PROGRAMDATA%\Epic\EpicGamesLauncher\Data\Manifests\*.item. Fields we need:
   DisplayName, InstallLocation, LaunchExecutable, AppName, InstallSize.
   AppName is what the com.epicgames.launcher:// URI takes, so games whose
   exe isn't where the manifest says can still be started through the
   launcher. */

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let running = is_epic_running();
    let dir = find_manifest_dir();

    let Some(dir) = dir else {
        return (
            vec![],
            LauncherStatus {
                name: "Epic Games".into(),
                icon: "icons/epic.png".into(),
                running,
                installed: false,
                games_count: 0,
                color: None,
                icon_color: None,
            },
        );
    };

    let mut games: Vec<Game> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(true, |e| e != "item") {
                continue;
            }
            if let Some(game) = parse_manifest(&path) {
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
            name: "Epic Games".into(),
            icon: "icons/epic.png".into(),
            running,
            installed: true,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn find_manifest_dir() -> Option<PathBuf> {
    let program_data = std::env::var_os("PROGRAMDATA").map(PathBuf::from)?;
    let dir = program_data
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
    if dir.is_dir() {
        Some(dir)
    } else {
        None
    }
}

fn is_epic_running() -> bool {
    crate::procs::is_running("EpicGamesLauncher.exe")
}

fn parse_manifest(path: &Path) -> Option<Game> {
    let text = std::fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;

    let get = |key: &str| json.get(key).and_then(|v| v.as_str()).map(|s| s.to_string());

    // Incomplete downloads and DLC-ish entries shouldn't show up as games.
    if json.get("bIsIncompleteInstall").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    if let Some(kind) = get("AppCategories") {
        let _ = kind;
    }

    let app_name = get("AppName")?;
    let title = get("DisplayName").unwrap_or_else(|| app_name.clone());
    let install_dir = get("InstallLocation").map(PathBuf::from);
    let launch_exe = get("LaunchExecutable");

    let (executable, install_path) = match install_dir {
        Some(dir) => {
            let exe_from_manifest = launch_exe
                .as_ref()
                .map(|rel| dir.join(rel.replace('/', "\\")))
                .filter(|p| p.exists());
            let exe = exe_from_manifest.or_else(|| crate::util::find_main_executable(&dir));
            let uri = format!(
                "com.epicgames.launcher://apps/{}?action=launch&silent=true",
                app_name
            );
            (
                Some(exe.map(|p| p.display().to_string()).unwrap_or(uri)),
                Some(dir.display().to_string()),
            )
        }
        None => (
            Some(format!(
                "com.epicgames.launcher://apps/{}?action=launch&silent=true",
                app_name
            )),
            None,
        ),
    };

    let size = json.get("InstallSize").and_then(|v| v.as_u64());

    Some(Game {
        game_id: app_name,
        title,
        launcher: "Epic".into(),
        state: "Installed".into(),
        playable: executable.is_some(),
        executable,
        install_dir: install_path,
        install_size_bytes: size,
        last_played: None,
        playtime_seconds: None,
        playtime_formatted: String::new(),
        version: get("AppVersionString"),
        cover: None,
        hidden: false,
            publisher: None,
            display_launcher: None,
            rom_path: None,
    })
}
