use crate::util::{Game, LauncherStatus};
use std::collections::HashSet;
use std::path::PathBuf;

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let desktop_path = find_ea_desktop();
    let legacy_dir = find_legacy_ea_dir();
    let installed = desktop_path.is_some() || legacy_dir.is_some() || ea_registry_present();
    let running = crate::procs::is_running("EADesktop.exe")
        || crate::procs::is_running("EALaunchHelper.exe")
        || crate::procs::is_running("EABackgroundService.exe")
        || crate::procs::is_running("EAGamesLauncher.exe");

    let mut games: Vec<Game> = Vec::new();
    let mut seen = HashSet::new();

    // EA Desktop / Origin games usually register under the Windows uninstall
    // list with an "Electronic Arts" publisher. This is the most reliable
    // source for modern installs (EA Desktop manifests in ProgramData are
    // stored in an internal format we don't parse).
    for g in crate::util::registry_games("ea", &["Electronic Arts", "EA Swiss", "EA Mobile"]) {
        if is_ea_launcher_entry(&g.title) {
            continue;
        }
        if seen.insert(g.game_id.clone()) {
            games.push(g);
        }
    }

    // Legacy "EA Games" folders (Origin-era installs that may lack clean
    // uninstall metadata). Only pick folders that look like actual games.
    if let Some(dir) = legacy_dir {
        for g in scan_legacy_dir(&dir) {
            if seen.insert(g.game_id.clone()) {
                games.push(g);
            }
        }
    }

    let count = games.len();
    (
        games,
        LauncherStatus {
            name: "EA".into(),
            icon: "icons/ea.png".into(),
            running,
            installed,
            games_count: count,
            color: None,
            icon_color: None,
        },
    )
}

fn is_ea_launcher_entry(title: &str) -> bool {
    let t = title.trim().to_lowercase();
    matches!(
        t.as_str(),
        "ea app"
            | "ea desktop"
            | "ea"
            | "ea background service"
            | "ea anticheat"
            | "ea anti-cheat"
            | "electronic arts"
            | "origin"
            | "origin (thin setup)"
    ) || t.starts_with("ea app")
        || t.starts_with("ea desktop")
        || t.starts_with("ea background")
        || t.starts_with("ea anticheat")
        || t.starts_with("ea anti-cheat")
        || t == "ealaunchhelper"
}

fn find_ea_desktop() -> Option<PathBuf> {
    // Registry path written by the EA Desktop installer (what we see on this
    // machine): HKLM\SOFTWARE\Electronic Arts\EA Desktop\InstallLocation /
    // ClientPath.
    if let Some(p) = crate::util::get_reg_value(r"SOFTWARE\Electronic Arts\EA Desktop", "ClientPath") {
        if p.exists() {
            return Some(p);
        }
    }
    if let Some(p) = crate::util::get_reg_value(r"SOFTWARE\Electronic Arts\EA Desktop", "InstallLocation") {
        let exe = p.join("EA Desktop").join("EADesktop.exe");
        if exe.exists() {
            return Some(exe);
        }
        if p.exists() {
            return Some(p);
        }
    }
    for c in [
        r"C:\Program Files\Electronic Arts\EA Desktop\EA Desktop\EADesktop.exe",
        r"C:\Program Files (x86)\Electronic Arts\EA Desktop\EA Desktop\EADesktop.exe",
    ] {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn find_legacy_ea_dir() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from);
    let pf_x86 = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from);

    let candidates: Vec<PathBuf> = [
        pf.clone().map(|p| p.join("EA Games")),
        pf_x86.clone().map(|p| p.join("EA Games")),
        pf.clone().map(|p| p.join("Electronic Arts").join("EA Games")),
        pf_x86.clone().map(|p| p.join("Electronic Arts").join("EA Games")),
        pf.map(|p| p.join("Origin Games")),
        pf_x86.map(|p| p.join("Origin Games")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for c in candidates {
        if c.is_dir() {
            return Some(c);
        }
    }
    None
}

fn ea_registry_present() -> bool {
    crate::util::get_reg_value(r"SOFTWARE\Electronic Arts\EA Desktop", "InstallSuccessful").is_some()
        || crate::util::get_reg_value(r"SOFTWARE\EA Games", "").is_some()
}

fn scan_legacy_dir(dir: &PathBuf) -> Vec<Game> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() || is_ea_launcher_entry(&name) {
            continue;
        }
        let exe = crate::util::find_main_executable_hinted(&path, &[&name]);
        let id = format!(
            "ea::{}",
            name.to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .trim_matches('-')
        );
        out.push(Game {
            game_id: id,
            title: name,
            launcher: "ea".to_string(),
            state: "Installed".into(),
            playable: exe.is_some(),
            executable: exe.map(|p| p.display().to_string()),
            install_dir: Some(path.display().to_string()),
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
    out
}
