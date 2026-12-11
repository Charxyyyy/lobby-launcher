use std::path::PathBuf;
use serde::{Deserialize, Serialize};

pub use self::status_info::{StatusInfo, LauncherStatus};

pub fn app_dir() -> PathBuf {
    const APP_DIR: &str = "lobby_data";
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .map(|d| d.join(APP_DIR))
        .unwrap_or_else(|| PathBuf::from(APP_DIR))
}

pub fn app_image_dir(app_dir: &PathBuf) -> PathBuf {
    app_dir.join("images")
}

/// Per-user data folder (%APPDATA%\Lobby on Windows).
pub fn appdata_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Lobby")
}

/// Reveal a folder in Explorer.
pub fn open_folder(path: &str) -> Result<(), String> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Err("folder does not exist".into());
    }
    std::process::Command::new("explorer")
        .arg("/select,")
        .arg(p)
        .status()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Read a REG_SZ value from HKLM (64-bit and 32-bit views) then HKCU.
pub fn get_reg_value(key: &str, value: &str) -> Option<PathBuf> {
    use winreg::enums::*;
    use winreg::RegKey;

    // 32-bit view first: Valve only writes the WOW6432Node key, even on x64.
    for flags in [KEY_READ | KEY_WOW64_32KEY, KEY_READ | KEY_WOW64_64KEY] {
        if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(key, flags) {
            if let Ok(v) = k.get_value::<String, _>(value) {
                if !v.trim().is_empty() {
                    return Some(PathBuf::from(v.replace('/', "\\")));
                }
            }
        }
    }
    if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(key) {
        if let Ok(v) = k.get_value::<String, _>(value) {
            if !v.trim().is_empty() {
                return Some(PathBuf::from(v.replace('/', "\\")));
            }
        }
    }
    None
}

/// One program from the Windows "Apps & features" list.
pub struct InstalledApp {
    pub name: String,
    pub publisher: String,
    pub install_dir: Option<PathBuf>,
    pub icon: Option<PathBuf>,
    pub version: Option<String>,
    pub size_bytes: Option<u64>,
}

/// Every entry in the uninstall registry (machine + user, both views).
/// Launcher scanners that have no machine-readable library file of their own
/// (EA, Ubisoft, Rockstar, Blizzard, GOG, Wargaming) use this and filter by
/// publisher.
pub fn uninstall_entries() -> Vec<InstalledApp> {
    use winreg::enums::*;
    use winreg::RegKey;

    const ROOT: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
    let mut out: Vec<InstalledApp> = Vec::new();

    for (hive, flags) in [
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, KEY_READ),
    ] {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(ROOT, flags) else {
            continue;
        };
        for sub in root.enum_keys().flatten() {
            let Ok(key) = root.open_subkey_with_flags(&sub, flags) else {
                continue;
            };
            let get = |name: &str| key.get_value::<String, _>(name).ok();
            let Some(name) = get("DisplayName") else { continue };
            if name.trim().is_empty() {
                continue;
            }
            let install_dir = get("InstallLocation")
                .map(|s| s.trim_matches('"').to_string())
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from)
                .filter(|p| p.exists());
            let icon = get("DisplayIcon")
                .map(|s| s.split(',').next().unwrap_or("").trim_matches('"').to_string())
                .filter(|s| !s.is_empty() && std::path::Path::new(s).exists())
                .map(PathBuf::from);
            let size_bytes = key
                .get_value::<u32, _>("EstimatedSize")
                .ok()
                .map(|kb| kb as u64 * 1024);
            out.push(InstalledApp {
                name,
                publisher: get("Publisher").unwrap_or_default(),
                install_dir,
                icon,
                version: get("DisplayVersion"),
                size_bytes,
            });
        }
    }
    out
}

/// Games of a launcher that keeps no readable library file, found through the
/// uninstall registry. `publishers` are substrings matched case-insensitively
/// against the Publisher field ("Electronic Arts", "Ubisoft", …).
pub fn registry_games(launcher: &str, publishers: &[&str]) -> Vec<Game> {
    let mut out: Vec<Game> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for app in uninstall_entries() {
        let publisher = app.publisher.to_lowercase();
        if !publishers
            .iter()
            .any(|needle| publisher.contains(&needle.to_lowercase()))
        {
            continue;
        }
        let Some(dir) = app.install_dir else { continue };
        let id = format!(
            "{}::{}",
            launcher,
            app.name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .trim_matches('-')
                .to_string()
        );
        if !seen.insert(id.clone()) {
            continue;
        }
        let executable = find_main_executable(&dir).or(app.icon.as_ref().filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case("exe"))).cloned());
        out.push(Game {
            game_id: id,
            title: app.name,
            launcher: launcher.to_string(),
            state: "Installed".into(),
            playable: executable.is_some(),
            executable: executable.map(|p| p.display().to_string()),
            install_dir: Some(dir.display().to_string()),
            install_size_bytes: app.size_bytes,
            last_played: None,
            playtime_seconds: None,
            playtime_formatted: String::new(),
            version: app.version,
            cover: None,
            hidden: false,
            publisher: None,
            display_launcher: None,
            rom_path: None,
        });
    }
    out
}

/// Main executable inside a game folder.
///
/// Picking the biggest .exe is wrong often enough to matter: CS2's folder
/// holds a larger vconsole2.exe, NFS ships a 22 MB x360ce.exe, and source
/// games carry srcds. Instead every candidate is scored against the game's
/// title and folder name, and known dev/server/tool binaries are penalised.
/// Results of the executable search, memoised for the life of the process.
///
/// Finding a game's main .exe walks its install folder (up to four levels and
/// a few hundred files) for every title — with a dozen Steam games that is the
/// single most expensive part of a scan. A rescan in the same session looks at
/// the same folders, so the answer is cached. New installs use new folders and
/// therefore miss the cache naturally; the map is capped to keep it bounded.
fn exe_cache() -> &'static std::sync::Mutex<std::collections::HashMap<String, Option<PathBuf>>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Option<PathBuf>>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

pub fn find_main_executable_hinted(dir: &std::path::Path, hints: &[&str]) -> Option<PathBuf> {
    let key = format!("{}|{}", dir.display(), hints.join("\u{1f}"));
    if let Ok(cache) = exe_cache().lock() {
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
    }

    let found = find_main_executable_uncached(dir, hints);

    if let Ok(mut cache) = exe_cache().lock() {
        if cache.len() > 512 {
            cache.clear();
        }
        cache.insert(key, found.clone());
    }
    found
}

fn find_main_executable_uncached(dir: &std::path::Path, hints: &[&str]) -> Option<PathBuf> {
    fn walk(dir: &std::path::Path, depth: usize, out: &mut Vec<(u64, PathBuf)>) {
        if depth == 0 || out.len() > 400 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten().take(200) {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, depth - 1, out);
                continue;
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if name.ends_with(".exe") {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                out.push((size, path));
            }
        }
    }

    fn normalize(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    }

    let hints: Vec<String> = hints.iter().map(|h| normalize(h)).filter(|h| !h.is_empty()).collect();
    let mut candidates: Vec<(u64, PathBuf)> = Vec::new();
    walk(dir, 4, &mut candidates);

    let mut best: Option<(i32, u64, PathBuf)> = None;
    for (size, path) in candidates {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let stem = normalize(file.trim_end_matches(".exe").trim_end_matches(".EXE"));
        if stem.is_empty() {
            continue;
        }

        const BAD: [&str; 14] = [
            "unins", "crash", "report", "setup", "vcredist", "dxsetup", "unitycrash",
            "easyanticheat", "console", "srcds", "server", "x360ce", "benchmark", "installer",
        ];
        let mut score: i32 = 0;
        if BAD.iter().any(|bad| stem.contains(bad)) {
            score -= 30;
        }
        for hint in &hints {
            if stem == *hint {
                score += 30;
            } else if hint.len() >= 4 && (stem.starts_with(hint.as_str()) || hint.starts_with(&stem)) {
                score += 14;
            }
        }
        // Initials of the title: "Need for Speed Most Wanted" → nfsmw, so NFS13.exe hits.
        if let Some(first) = hints.first() {
            let initials: String = first
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .filter_map(|w| w.chars().next())
                .collect();
            if initials.len() >= 2 && stem.starts_with(&initials) {
                score += 12;
            }
        }
        if size > 3 * 1024 * 1024 {
            score += 3;
        }

        let better = match &best {
            None => true,
            Some((bs, bsize, _)) => score > *bs || (score == *bs && size > *bsize),
        };
        if better {
            best = Some((score, size, path));
        }
    }

    best.map(|(_, _, p)| p)
}

pub fn find_main_executable(dir: &std::path::Path) -> Option<PathBuf> {
    let folder = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    find_main_executable_hinted(dir, &[&folder])
}

pub fn game_from_values(_values: &[(String, String)]) -> Option<Game> {
    None
}

/// Start a game and return its process id.
///
/// `exe` is normally an .exe path, but Steam/Epic entries can be URIs
/// (`steam://rungameid/…`); those go through the shell so the launcher picks
/// them up instead of us trying to exec a protocol handler path.
pub fn launch_game(
    exe: &str,
    args: &[String],
    cwd: Option<PathBuf>,
    env: &[(String, String)],
) -> Option<u32> {
    use std::process::{Command, Stdio};

    let is_uri = exe.contains("://") && !exe.to_lowercase().ends_with(".exe");

    let mut cmd = if is_uri {
        let mut c = Command::new("cmd");
        c.arg("/C").arg("start").arg("").arg(exe);
        c
    } else {
        if !std::path::Path::new(exe).exists() {
            return None;
        }
        let mut c = Command::new(exe);
        c.args(args);
        c
    };

    // Games almost always resolve their own data files relative to the working
    // directory, so start them in their own folder unless the caller asked for
    // something else. Without this, a game launched from Lobby can start in
    // Lobby's directory and immediately fail to find its assets.
    let implicit_cwd = if is_uri {
        None
    } else {
        std::path::Path::new(exe)
            .parent()
            .filter(|dir| dir.is_dir())
            .map(|dir| dir.to_path_buf())
    };

    if let Some(dir) = cwd.or(implicit_cwd) {
        if dir.is_dir() {
            cmd.current_dir(dir);
        }
    }
    for (k, v) in env {
        cmd.env(k, v);
    }

    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    Some(child.id())
}

pub fn shell_exec_with_parent(_hwnd: i64, _path: &str) {
    let _ = true;
}

pub fn shell_exec_folder_with_parent(_hwnd: i64, _path: &str) {
    let _ = true;
}

pub fn bound_http_port() -> Option<u16> {
    None
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Game {
    pub game_id: String,
    pub title: String,
    pub launcher: String,
    pub state: String,
    pub playable: bool,
    pub executable: Option<String>,
    pub install_dir: Option<String>,
    pub install_size_bytes: Option<u64>,
    pub last_played: Option<String>,
    pub playtime_seconds: Option<u64>,
    pub playtime_formatted: String,
    pub version: Option<String>,
    pub cover: Option<String>,
    pub hidden: bool,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default)]
    pub display_launcher: Option<String>,
    /// ROM a game boots through an external emulator (scanners/emulators.rs).
    #[serde(default)]
    pub rom_path: Option<String>,
}

pub mod status_info {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct StatusInfo {
        pub name: String,
        pub icon: String,
        pub running: bool,
        pub installed: bool,
        pub games_count: usize,
        pub color: Option<String>,
        pub icon_color: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct LauncherStatus {
        pub name: String,
        pub icon: String,
        pub running: bool,
        pub installed: bool,
        pub games_count: usize,
        pub color: Option<String>,
        pub icon_color: Option<String>,
    }

    impl From<StatusInfo> for LauncherStatus {
        fn from(info: StatusInfo) -> Self {
            LauncherStatus {
                name: info.name,
                icon: info.icon,
                running: info.running,
                installed: info.installed,
                games_count: info.games_count,
                color: info.color,
                icon_color: info.icon_color,
            }
        }
    }
}
