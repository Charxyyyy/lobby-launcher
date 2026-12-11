use crate::util::{Game, LauncherStatus};
use std::path::{Path, PathBuf};

/* External console emulators — Phase 1 of the roadmap.

   Lobby ships no emulator and downloads no ROM. It finds the emulators the
   user already installed, catalogs the ROMs under the folders they picked,
   and launches the emulator with its usual full-screen flags plus the ROM.
   Nothing on disk is written except settings.json, which holds the folders. */

pub struct Platform {
    pub id: &'static str,
    pub label: &'static str,
    pub exts: &'static [&'static str],
}

pub const PLATFORMS: &[Platform] = &[
    Platform { id: "ps1", label: "PlayStation", exts: &["chd", "cue", "pbp", "iso", "img", "m3u"] },
    Platform { id: "ps2", label: "PlayStation 2", exts: &["iso", "chd", "cue", "bin"] },
    Platform { id: "ps3", label: "PlayStation 3", exts: &["iso", "pkg"] },
    Platform { id: "ps4", label: "PlayStation 4", exts: &["pkg"] },
    Platform { id: "psp", label: "PSP", exts: &["iso", "cso", "chd", "pbp"] },
    Platform { id: "psvita", label: "PS Vita", exts: &["vpk"] },
    Platform { id: "xbox", label: "Xbox", exts: &["iso", "xiso"] },
    Platform { id: "xbox360", label: "Xbox 360", exts: &["iso", "xex"] },
    Platform { id: "gc", label: "GameCube", exts: &["iso", "gcm", "rvz", "wbfs"] },
    Platform { id: "wii", label: "Wii", exts: &["iso", "wbfs", "rvz", "wad"] },
    Platform { id: "wiiu", label: "Wii U", exts: &["wud", "wux", "rpx", "iso"] },
    Platform { id: "switch", label: "Switch", exts: &["nsp", "xci", "nro"] },
    Platform { id: "nds", label: "Nintendo DS", exts: &["nds"] },
    Platform { id: "3ds", label: "Nintendo 3DS", exts: &["3ds", "cia", "cci"] },
    Platform { id: "gb", label: "Game Boy", exts: &["gb"] },
    Platform { id: "gbc", label: "Game Boy Color", exts: &["gbc"] },
    Platform { id: "gba", label: "Game Boy Advance", exts: &["gba"] },
    Platform { id: "n64", label: "Nintendo 64", exts: &["z64", "n64", "v64"] },
    Platform { id: "nes", label: "NES", exts: &["nes"] },
    Platform { id: "snes", label: "SNES", exts: &["sfc", "smc"] },
    Platform { id: "genesis", label: "Genesis", exts: &["md", "gen", "32x"] },
    Platform { id: "dreamcast", label: "Dreamcast", exts: &["gdi", "cdi", "chd"] },
    Platform { id: "arcade", label: "Arcade", exts: &["zip", "7z"] },
    // ScummVM games are folders of data files, not single ROMs — see
    // `is_folder_platform`.
    Platform { id: "scummvm", label: "ScummVM", exts: &[] },
];

/// Platforms whose "game" is a directory, because the engine reads the whole
/// folder. A folder is one card; its files are not listed separately.
fn is_folder_platform(id: &str) -> bool {
    id == "scummvm"
}

pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    /// Folder names looked for under the usual install roots.
    pub dirs: &'static [&'static str],
    /// Executable names inside that folder (or one level below it).
    pub exes: &'static [&'static str],
    /// Flags handed to the emulator; `%ROM%` is replaced by the ROM path.
    pub args: &'static [&'static str],
    pub platforms: &'static [&'static str],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        id: "duckstation",
        name: "DuckStation",
        dirs: &["DuckStation", "duckstation"],
        exes: &["duckstation-qt-x64-ReleaseLTCG.exe", "duckstation-qt-x64-ReleaseAVX2.exe", "duckstation-qt.exe", "duckstation.exe"],
        args: &["--fullscreen", "%ROM%"],
        platforms: &["ps1"],
    },
    Preset {
        id: "pcsx2",
        name: "PCSX2",
        dirs: &["PCSX2", "pcsx2"],
        exes: &["pcsx2-qt.exe", "pcsx2x64.exe", "pcsx2.exe"],
        args: &["-fullscreen", "--", "%ROM%"],
        platforms: &["ps2"],
    },
    Preset {
        id: "rpcs3",
        name: "RPCS3",
        dirs: &["RPCS3", "rpcs3"],
        exes: &["rpcs3.exe"],
        args: &["--no-gui", "%ROM%"],
        platforms: &["ps3"],
    },
    Preset {
        id: "shadps4",
        name: "shadPS4",
        dirs: &["shadPS4", "shadps4"],
        exes: &["shadPS4.exe"],
        args: &["-g", "%ROM%", "-f"],
        platforms: &["ps4"],
    },
    Preset {
        id: "ppsspp",
        name: "PPSSPP",
        dirs: &["PPSSPP", "ppsspp"],
        exes: &["PPSSPPWindows64.exe", "PPSSPPWindows.exe", "PPSSPPQt.exe"],
        args: &["--fullscreen", "%ROM%"],
        platforms: &["psp"],
    },
    Preset {
        id: "vita3k",
        name: "Vita3K",
        dirs: &["Vita3K", "vita3k"],
        exes: &["Vita3K.exe"],
        args: &["-r", "%ROM%"],
        platforms: &["psvita"],
    },
    Preset {
        id: "xemu",
        name: "xemu",
        dirs: &["xemu"],
        exes: &["xemu.exe"],
        args: &["-full-screen", "-dvd_path", "%ROM%"],
        platforms: &["xbox"],
    },
    Preset {
        id: "xenia",
        name: "Xenia",
        dirs: &["Xenia", "xenia", "Xenia Canary"],
        exes: &["xenia_canary.exe", "xenia.exe"],
        args: &["%ROM%"],
        platforms: &["xbox360"],
    },
    Preset {
        id: "dolphin",
        name: "Dolphin",
        dirs: &["Dolphin", "Dolphin-x64", "dolphin"],
        exes: &["Dolphin.exe", "DolphinQt2.exe"],
        args: &["-b", "-e", "%ROM%"],
        platforms: &["gc", "wii"],
    },
    Preset {
        id: "cemu",
        name: "Cemu",
        dirs: &["Cemu", "cemu"],
        exes: &["Cemu.exe"],
        args: &["-g", "%ROM%", "-f"],
        platforms: &["wiiu"],
    },
    Preset {
        id: "ryujinx",
        name: "Ryujinx",
        dirs: &["Ryujinx", "ryujinx"],
        exes: &["Ryujinx.exe", "Ryujinx.Ava.exe"],
        args: &["%ROM%", "--fullscreen"],
        platforms: &["switch"],
    },
    Preset {
        id: "sudachi",
        name: "Sudachi",
        dirs: &["Sudachi", "sudachi"],
        exes: &["sudachi.exe"],
        args: &["%ROM%", "-f"],
        platforms: &["switch"],
    },
    Preset {
        id: "eden",
        name: "Eden",
        dirs: &["Eden", "eden"],
        exes: &["eden.exe"],
        args: &["%ROM%", "-f"],
        platforms: &["switch"],
    },
    Preset {
        id: "melonds",
        name: "melonDS",
        dirs: &["melonDS", "melonds"],
        exes: &["melonDS.exe"],
        args: &["%ROM%"],
        platforms: &["nds"],
    },
    Preset {
        id: "azahar",
        name: "Azahar",
        dirs: &["Azahar", "azahar"],
        exes: &["azahar.exe"],
        args: &["%ROM%", "-f"],
        platforms: &["3ds"],
    },
    Preset {
        id: "mgba",
        name: "mGBA",
        dirs: &["mGBA", "mgba"],
        exes: &["mGBA.exe"],
        args: &["-f", "%ROM%"],
        platforms: &["gb", "gbc", "gba"],
    },
    Preset {
        id: "project64",
        name: "Project64",
        dirs: &["Project64", "project64"],
        exes: &["Project64.exe"],
        args: &["%ROM%"],
        platforms: &["n64"],
    },
    Preset {
        id: "rmg",
        name: "RMG",
        dirs: &["RMG", "rmg"],
        exes: &["RMG.exe"],
        args: &["%ROM%"],
        platforms: &["n64"],
    },
    Preset {
        id: "retroarch",
        name: "RetroArch",
        dirs: &["RetroArch-Win64", "RetroArch", "retroarch"],
        exes: &["retroarch.exe"],
        args: &["-f", "%ROM%"],
        platforms: &["nes", "snes", "genesis", "arcade"],
    },
    Preset {
        id: "flycast",
        name: "Flycast",
        dirs: &["Flycast", "flycast"],
        exes: &["flycast.exe", "flycast-gui.exe"],
        args: &["-fullscreen=yes", "%ROM%"],
        platforms: &["dreamcast"],
    },
    Preset {
        id: "scummvm",
        name: "ScummVM",
        dirs: &["ScummVM", "scummvm"],
        exes: &["scummvm.exe"],
        // ScummVM reads the folder and starts the first game it detects in it,
        // so a game does not have to be added to its launcher first.
        args: &["--path=%ROM%", "--auto-detect", "--fullscreen"],
        platforms: &["scummvm"],
    },
];

fn platform(id: &str) -> Option<&'static Platform> {
    PLATFORMS.iter().find(|p| p.id == id)
}

fn settings_value() -> serde_json::Value {
    crate::settings::load_settings(&crate::util::app_dir()).settings
}

/// The ROM folders saved in settings. The dev bridge uses these to decide
/// which box-art paths it is allowed to serve; the desktop build reads the
/// same files through the asset protocol.
pub fn rom_folders() -> Vec<PathBuf> {
    settings_value()
        .get("emulators")
        .and_then(|e| e.get("romFolders"))
        .and_then(|v| v.as_array())
        .map(|folders| {
            folders
                .iter()
                .filter_map(|folder| folder.get("path").and_then(|v| v.as_str()))
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}

/// Where an emulator usually lives: the two Program Files views, the per-user
/// Programs folder (where most emulators' installers land) and an Emulators
/// folder next to the user profile. A path configured in Settings wins.
fn install_roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(value) = std::env::var_os(var) {
            out.push(PathBuf::from(value));
        }
    }
    if let Some(value) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(value);
        out.push(base.clone());
        out.push(base.join("Programs"));
    }
    if let Some(value) = std::env::var_os("USERPROFILE") {
        out.push(PathBuf::from(value).join("Emulators"));
    }
    out
}

fn find_in_roots(preset: &Preset, roots: &[PathBuf]) -> Option<PathBuf> {
    for root in roots {
        for dir in preset.dirs {
            let base = root.join(dir);
            if !base.is_dir() {
                continue;
            }
            for exe in preset.exes {
                let candidate = base.join(exe);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            // Zips unpack into a versioned folder (Cemu_2.0, RPCS3 0.0.34…),
            // so the newest subfolder is checked too.
            if let Ok(entries) = std::fs::read_dir(&base) {
                let mut children: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir())
                    .collect();
                children.sort();
                children.reverse();
                for child in children {
                    for exe in preset.exes {
                        let candidate = child.join(exe);
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Emulators installed outside the usual roots (the ScummVM installer happily
/// writes to `E:\...`). The Apps & Features registry entry records where it
/// went, so a name match there finds it without the user setting a path.
fn find_via_registry(preset: &Preset, installed: &[crate::util::InstalledApp]) -> Option<PathBuf> {
    let wanted = preset.name.to_lowercase();
    for entry in installed {
        if !entry.name.to_lowercase().contains(&wanted) {
            continue;
        }
        if let Some(dir) = entry.install_dir.as_ref() {
            for exe in preset.exes {
                let candidate = dir.join(exe);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        if let Some(icon) = entry.icon.as_ref().filter(|path| path.is_file()) {
            let matches = icon
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| preset.exes.iter().any(|exe| exe.eq_ignore_ascii_case(name)))
                .unwrap_or(false);
            if matches {
                return Some(icon.clone());
            }
        }
    }
    None
}

/// Every preset whose emulator was found, with the executable to launch.
pub fn detect() -> Vec<(&'static Preset, PathBuf)> {
    let settings = settings_value();
    let configured = settings.get("emulators").and_then(|e| e.get("paths"));
    let roots = install_roots();
    // One registry walk for the whole scan: enumerating Apps & Features costs
    // more than every preset check put together.
    let installed = crate::util::uninstall_entries();
    let mut out: Vec<(&'static Preset, PathBuf)> = Vec::new();

    for preset in PRESETS {
        let from_settings = configured
            .and_then(|paths| paths.get(preset.id))
            .and_then(|value| value.as_str())
            .map(PathBuf::from)
            .filter(|path| path.is_file());
        if let Some(path) = from_settings {
            out.push((preset, path));
            continue;
        }
        if let Some(path) = find_in_roots(preset, &roots) {
            out.push((preset, path));
            continue;
        }
        if let Some(path) = find_via_registry(preset, &installed) {
            out.push((preset, path));
        }
    }
    out
}

fn collect_roms(dir: &Path, target: &Platform, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if depth > 0 {
                collect_roms(&path, target, depth - 1, out);
            }
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        if target.exts.iter().any(|known| *known == ext) {
            out.push(path);
        }
    }
}

/// Every game folder inside `dir` (one level), for engines that read a whole
/// directory rather than one file.
fn collect_game_folders(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let has_files = std::fs::read_dir(&path)
            .map(|inner| inner.flatten().any(|e| e.path().is_file()))
            .unwrap_or(false);
        if has_files {
            out.push(path);
        }
    }
}

/// Size of a game folder, two levels deep — enough for a data folder without
/// walking an entire library.
fn folder_size(dir: &Path) -> u64 {
    let mut total = 0;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            total += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        } else if path.is_dir() {
            if let Ok(inner) = std::fs::read_dir(&path) {
                for child in inner.flatten() {
                    let child_path = child.path();
                    if child_path.is_file() {
                        total += std::fs::metadata(&child_path).map(|m| m.len()).unwrap_or(0);
                    }
                }
            }
        }
    }
    total
}

/// Folder names that say nothing about which game it is: a ScummVM collection
/// is very often `E:\games\neverhood\data`, where only the parent names it.
const GENERIC_FOLDER_NAMES: &[&str] = &["data", "game", "games", "files", "content", "bin", "assets"];

fn is_generic_folder(name: &str) -> bool {
    GENERIC_FOLDER_NAMES.iter().any(|known| name.eq_ignore_ascii_case(known))
}

/// `neverhood` -> `Neverhood`, `the neverhood` -> `The Neverhood`. Only applied
/// when the name has no capitals of its own, so folder names like `iSPY` or
/// `TheNeverhood` keep their own spelling.
fn prettify(name: &str) -> String {
    if name.chars().any(|c| c.is_uppercase()) {
        return name.to_string();
    }
    name.split([' ', '_', '-'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Title of a folder-based game: its own folder, unless that folder is a
/// generic `data`/`game` container — then the parent is the game's name.
fn folder_title(rom: &Path) -> String {
    let name = rom.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if !name.is_empty() && !is_generic_folder(name) {
        return prettify(name);
    }
    rom.parent()
        .and_then(|parent| parent.file_name())
        .and_then(|s| s.to_str())
        .filter(|parent| !parent.is_empty() && !is_generic_folder(parent))
        .map(prettify)
        .unwrap_or_else(|| {
            if name.is_empty() {
                "Unknown game".to_string()
            } else {
                prettify(name)
            }
        })
}

/// "Legend_of_Zelda (USA) [!].iso" -> "Legend of Zelda".
fn clean_title(stem: &str) -> String {
    let mut text = stem.replace(['_', '.'], " ");
    if let Some(cut) = text.find(" (") {
        text.truncate(cut);
    }
    if let Some(cut) = text.find(" [") {
        text.truncate(cut);
    }
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        stem.to_string()
    } else {
        collapsed
    }
}

const COVER_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp"];

/// Where front-ends keep box art: beside the ROM itself, or in one of these
/// folders under it (`media/box2d` is EmulationStation's layout, which
/// Skyscraper and most scrapers write).
const COVER_DIRS: &[&str] = &[
    "",
    "media",
    "media/box2d",
    "media/boxart",
    "media/covers",
    "media/images",
    "covers",
    "cover",
    "boxart",
    "artwork",
    "art",
    "images",
];

fn art_url(path: &Path) -> String {
    format!("art::{}", path.display())
}

/// One directory listing per art folder, reused for every ROM in that folder.
/// Without this a 500-ROM shelf would cost ~48k `is_file()` stats; with it, one
/// `read_dir` per distinct folder.
#[derive(Default)]
struct ArtIndex {
    dirs: std::collections::HashMap<PathBuf, std::collections::HashMap<String, PathBuf>>,
}

impl ArtIndex {
    fn dir(&mut self, dir: &Path) -> &std::collections::HashMap<String, PathBuf> {
        self.dirs.entry(dir.to_path_buf()).or_insert_with(|| {
            let mut found: std::collections::HashMap<String, PathBuf> = Default::default();
            let Ok(entries) = std::fs::read_dir(dir) else {
                return found;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_lowercase())
                    .unwrap_or_default();
                if COVER_EXTS.contains(&ext.as_str()) {
                    found.entry(stem.to_lowercase()).or_insert(path);
                }
            }
            found
        })
    }
}

/// Box art the user already has on disk: `<rom>.png` next to the ROM, or the
/// same name inside one of `COVER_DIRS`. ScummVM games are folders, so their
/// art is looked for inside the folder as well. `None` means the card keeps its
/// generated gradient, which is what a ROM with no art has always shown.
fn find_cover(rom: &Path, folder_game: bool, art: &mut ArtIndex) -> Option<String> {
    let stem = if folder_game { rom.file_name() } else { rom.file_stem() }
        .and_then(|s| s.to_str())?
        .to_lowercase();

    let parent = rom.parent()?;
    // A folder game's own directory first; for a `data` container the art
    // normally sits next to it, named after the parent folder.
    let base_dirs: Vec<PathBuf> = if folder_game {
        let mut dirs = vec![rom.to_path_buf()];
        if parent != rom {
            dirs.push(parent.to_path_buf());
        }
        dirs
    } else {
        vec![parent.to_path_buf()]
    };

    // Disc sets are often named after their folder ("Final Fantasy VII/"), so
    // an image named after the directory counts as this game's art too.
    let mut names = vec![stem];
    if let Some(dir_name) = parent.file_name().and_then(|s| s.to_str()) {
        let lowered = dir_name.to_lowercase();
        if !lowered.is_empty() && lowered != names[0] {
            names.push(lowered);
        }
    }

    for base_dir in &base_dirs {
        for dir in COVER_DIRS {
            // joined per component so nested entries ("media/box2d") come out
            // as a native path instead of mixing separators on Windows
            let base = dir
                .split('/')
                .fold(base_dir.clone(), |acc, part| acc.join(part));
            let found = art.dir(&base);
            for name in &names {
                if let Some(path) = found.get(name) {
                    return Some(art_url(path));
                }
            }
        }
    }
    None
}

/// Stable id per ROM file: the path lowercased through FNV-1a, so the same
/// file keeps its card (and its tags/favorites) between scans.
fn rom_id(platform_id: &str, path: &Path) -> String {
    let key = path.display().to_string().to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("emu::{platform_id}::{hash:016x}")
}

pub fn scan() -> (Vec<Game>, LauncherStatus) {
    let detected = detect();
    let settings = settings_value();
    let folders = settings
        .get("emulators")
        .and_then(|e| e.get("romFolders"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut games: Vec<Game> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut art_index = ArtIndex::default();

    for folder in folders {
        let Some(path) = folder.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(platform_id) = folder.get("platform").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(target) = platform(platform_id) else {
            continue;
        };
        let root = PathBuf::from(path);
        if !root.is_dir() {
            continue;
        }

        // The emulator that claims this console, if one is installed.
        let emulator = detected
            .iter()
            .find(|(preset, _)| preset.platforms.contains(&platform_id));

        let mut roms: Vec<PathBuf> = Vec::new();
        if is_folder_platform(platform_id) {
            collect_game_folders(&root, &mut roms);
        } else {
            collect_roms(&root, target, 1, &mut roms);
        }
        roms.sort();

        for rom in roms {
            let id = rom_id(platform_id, &rom);
            if !seen.insert(id.clone()) {
                continue;
            }
            let folder_game = is_folder_platform(platform_id);
            let title = if folder_game {
                folder_title(&rom)
            } else {
                rom.file_stem()
                    .and_then(|s| s.to_str())
                    .map(clean_title)
                    .unwrap_or_else(|| "Unknown ROM".to_string())
            };
            let size = if folder_game {
                Some(folder_size(&rom)).filter(|bytes| *bytes > 0)
            } else {
                std::fs::metadata(&rom).ok().map(|m| m.len())
            };

            games.push(Game {
                game_id: id,
                title,
                launcher: "emulator".into(),
                state: "Installed".into(),
                playable: emulator.is_some(),
                executable: emulator.map(|(_, exe)| exe.display().to_string()),
                install_dir: rom.parent().map(|p| p.display().to_string()),
                install_size_bytes: size,
                last_played: None,
                playtime_seconds: None,
                playtime_formatted: String::new(),
                version: emulator.map(|(preset, _)| preset.name.to_string()),
                cover: find_cover(&rom, folder_game, &mut art_index),
                hidden: false,
                publisher: emulator.map(|(preset, _)| preset.name.to_string()),
                display_launcher: Some(target.id.to_string()),
                rom_path: Some(rom.display().to_string()),
            });
        }
    }

    let status = LauncherStatus {
        name: "Emulators".into(),
        icon: String::new(),
        running: false,
        installed: !detected.is_empty(),
        games_count: games.len(),
        color: None,
        icon_color: None,
    };
    (games, status)
}

fn preset_for_exe(exe: &str) -> Option<&'static Preset> {
    let name = Path::new(exe)
        .file_name()
        .and_then(|s| s.to_str())?
        .to_lowercase();
    PRESETS
        .iter()
        .find(|preset| preset.exes.iter().any(|known| known.to_lowercase() == name))
}

/// RetroArch cores that can run each console, best first. These are the stems
/// RetroArch's own online updater writes into `cores/<stem>_libretro.dll`.
/// RetroArch cannot infer a core from the ROM, so without one it opens its menu
/// instead of the game — which is why the launch path resolves this first.
fn retroarch_core_names(platform_id: &str) -> &'static [&'static str] {
    match platform_id {
        "nes" => &["mesen", "fceumm", "nestopia"],
        "snes" => &["snes9x", "bsnes", "mesen-s", "snes9x2010"],
        "n64" => &["mupen64plus_next", "parallel_n64", "mupen64plus"],
        "gb" | "gbc" => &["gambatte", "sameboy", "gearboy"],
        "gba" => &["mgba", "vbam", "gpsp"],
        "genesis" => &["genesis_plus_gx", "picodrive"],
        "ps1" => &["mednafen_psx_hw", "mednafen_psx", "swanstation", "pcsx_rearmed"],
        "ps2" => &["pcsx2"],
        "psp" => &["ppsspp"],
        "nds" => &["melonds", "desmume", "desmume2015"],
        "3ds" => &["citra"],
        "dreamcast" => &["flycast"],
        "gc" | "wii" => &["dolphin"],
        "saturn" => &["mednafen_saturn", "kronos", "yabause"],
        "arcade" => &["fbneo", "mame2003_plus", "mame"],
        "scummvm" => &["scummvm"],
        _ => &[],
    }
}

/// RetroArch keeps its cores next to retroarch.exe.
fn retroarch_cores_dir(exe: &str) -> PathBuf {
    Path::new(exe)
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("cores")
}

/// The core file RetroArch should load for this console, if one is installed.
pub fn retroarch_core_for(exe: &str, platform_id: &str) -> Option<PathBuf> {
    let dir = retroarch_cores_dir(exe);
    retroarch_core_names(platform_id)
        .iter()
        .map(|name| dir.join(format!("{name}_libretro.dll")))
        .find(|candidate| candidate.is_file())
}

fn platform_label(id: &str) -> &'static str {
    PLATFORMS
        .iter()
        .find(|platform| platform.id == id)
        .map(|platform| platform.label)
        .unwrap_or("this console")
}

/// Flags that start a ROM in the emulator `exe`.
///
/// - `Ok(Some(args))` — the preset's own flags, with `%ROM%` filled in.
/// - `Ok(None)` — `exe` is not a known emulator, so there is nothing to add.
/// - `Err(reason)` — the preset is known but cannot open a ROM as-is; the
///   message is shown to the user (today: RetroArch with no matching core).
pub fn args_for_rom(
    exe: &str,
    rom: &str,
    platform_id: Option<&str>,
) -> Result<Option<Vec<String>>, String> {
    let Some(preset) = preset_for_exe(exe) else {
        return Ok(None);
    };
    // The placeholder can be a whole argument or part of one ("--path=%ROM%").
    let mut args: Vec<String> = preset
        .args
        .iter()
        .map(|arg| arg.replace("%ROM%", rom))
        .collect();

    if preset.id == "retroarch" {
        let cores = platform_id
            .and_then(|id| retroarch_core_for(exe, id))
            .ok_or_else(|| {
                let wanted: Vec<String> = platform_id
                    .map(|id| {
                        retroarch_core_names(id)
                            .iter()
                            .map(|name| format!("{name}_libretro.dll"))
                            .collect()
                    })
                    .unwrap_or_default();
                format!(
                    "RetroArch needs a {} core before it can play this — {}. Install it in RetroArch's core downloader, or point this console at the standalone emulator.",
                    platform_id.map(platform_label).unwrap_or("console"),
                    if wanted.is_empty() {
                        format!("no core is mapped for this console, cores live in {}", retroarch_cores_dir(exe).display())
                    } else {
                        format!("none of {} were found in {}", wanted.join(", "), retroarch_cores_dir(exe).display())
                    }
                )
            })?;
        // `-L <core>` goes immediately before the content argument, which is
        // where RetroArch expects it.
        let at = args
            .iter()
            .position(|arg| arg == rom)
            .unwrap_or(args.len());
        args.insert(at, "-L".to_string());
        args.insert(at + 1, cores.display().to_string());
    }

    Ok(Some(args))
}

/// Everything passed to the emulator on launch: the preset flags first (they
/// carry the ROM path, and the core for RetroArch), then the user's own launch
/// options. Appending instead of replacing matters for ROM cards — a custom
/// option used to replace the preset flags outright, which dropped the ROM and
/// started the emulator with nothing loaded.
pub fn launch_args_for(
    exe: &str,
    rom: Option<&str>,
    platform_id: Option<&str>,
    user_args: Vec<String>,
) -> Result<Vec<String>, String> {
    match rom {
        Some(rom) => match args_for_rom(exe, rom, platform_id)? {
            Some(mut args) => {
                args.extend(user_args);
                Ok(args)
            }
            // Unknown emulator: the user's own options are all we can pass.
            None => Ok(user_args),
        },
        None => Ok(user_args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_follow_the_preset() {
        let args = args_for_rom(
            "D:\\emu\\DuckStation\\duckstation-qt-x64-ReleaseLTCG.exe",
            "D:\\roms\\Crash Bandicoot.chd",
            Some("ps1"),
        )
        .expect("duckstation preset")
        .expect("preset args");
        assert_eq!(args, vec!["--fullscreen", "D:\\roms\\Crash Bandicoot.chd"]);
    }

    #[test]
    fn unknown_executable_has_no_preset() {
        assert_eq!(
            args_for_rom("C:\\Games\\game.exe", "rom.iso", Some("ps1")),
            Ok(None)
        );
    }

    /// A RetroArch install with one core, ready for launch tests.
    fn retroarch_scratch(name: &str, cores: &[&str]) -> (PathBuf, PathBuf) {
        let dir = scratch(name);
        let exe = dir.join("retroarch.exe");
        touch(&exe);
        let cores_dir = dir.join("cores");
        std::fs::create_dir_all(&cores_dir).expect("mkdir cores");
        for core in cores {
            touch(&cores_dir.join(format!("{core}_libretro.dll")));
        }
        (dir, exe)
    }

    #[test]
    fn retroarch_gets_its_core_on_the_command_line() {
        let (_dir, exe) = retroarch_scratch("ra-core", &["mednafen_psx_hw"]);
        let rom = "D:\\roms\\Crash Bandicoot.chd";
        let args = args_for_rom(&exe.display().to_string(), rom, Some("ps1"))
            .expect("retroarch preset")
            .expect("args with a core");
        let core = exe
            .parent()
            .expect("parent")
            .join("cores")
            .join("mednafen_psx_hw_libretro.dll");
        // -L comes immediately before the content, which is where RetroArch
        // reads it; without it the window opens on the menu instead of the ROM.
        assert_eq!(
            args,
            vec!["-f".to_string(), "-L".to_string(), core.display().to_string(), rom.to_string()]
        );
    }

    #[test]
    fn retroarch_picks_the_first_installed_core_in_preference_order() {
        let (_dir, exe) = retroarch_scratch("ra-pref", &["bsnes", "snes9x"]);
        let args = args_for_rom(&exe.display().to_string(), "D:\\roms\\Zelda.sfc", Some("snes"))
            .expect("retroarch preset")
            .expect("args");
        assert!(
            args[2].ends_with("snes9x_libretro.dll"),
            "expected snes9x to win over bsnes, got {:?}",
            args[2]
        );

        let (_dir2, exe2) = retroarch_scratch("ra-fallback", &["bsnes"]);
        let only = args_for_rom(&exe2.display().to_string(), "D:\\roms\\Zelda.sfc", Some("snes"))
            .expect("retroarch preset")
            .expect("args");
        assert!(only[2].ends_with("bsnes_libretro.dll"));
    }

    #[test]
    fn retroarch_without_a_core_explains_what_is_missing() {
        let (_dir, exe) = retroarch_scratch("ra-empty", &[]);
        let err = args_for_rom(&exe.display().to_string(), "D:\\roms\\Crash Bandicoot.chd", Some("ps1"))
            .expect_err("no core means no launch");
        assert!(err.contains("RetroArch needs a PlayStation core"), "got: {err}");
        assert!(err.contains("mednafen_psx_hw_libretro.dll"), "got: {err}");
        // and the failure survives the merge, so Play reports it instead of
        // opening RetroArch with nothing loaded
        let merged = launch_args_for(
            &exe.display().to_string(),
            Some("D:\\roms\\Crash Bandicoot.chd"),
            Some("ps1"),
            vec!["-v".to_string()],
        );
        assert!(merged.is_err());
    }

    #[test]
    fn launch_options_append_to_the_preset_args_instead_of_replacing_them() {
        let rom = "D:\\roms\\Crash Bandicoot.chd";
        let merged = launch_args_for(
            "D:\\emu\\DuckStation\\duckstation-qt-x64-ReleaseLTCG.exe",
            Some(rom),
            Some("ps1"),
            vec!["-nogui".to_string(), "-slowboot".to_string()],
        )
        .expect("duckstation preset");
        // the ROM path (from the preset) is still there, and the user's own
        // switches come after it
        assert_eq!(merged, vec!["--fullscreen", rom, "-nogui", "-slowboot"]);
    }

    #[test]
    fn launch_options_are_still_passed_for_games_without_a_preset() {
        let merged = launch_args_for(
            "C:\\Games\\some-game.exe",
            None,
            None,
            vec!["-windowed".to_string()],
        )
        .expect("no preset needed");
        assert_eq!(merged, vec!["-windowed"]);
    }

    #[test]
    fn retroarch_launch_options_come_after_the_rom() {
        let (_dir, exe) = retroarch_scratch("ra-user-args", &["genesis_plus_gx"]);
        let rom = "D:\\roms\\Sonic.md";
        let merged = launch_args_for(
            &exe.display().to_string(),
            Some(rom),
            Some("genesis"),
            vec!["-v".to_string()],
        )
        .expect("retroarch preset");
        assert_eq!(merged.len(), 5);
        assert_eq!(merged[1], "-L");
        assert!(merged[2].ends_with("genesis_plus_gx_libretro.dll"));
        assert_eq!(merged[3], rom);
        assert_eq!(merged[4], "-v");
    }

    #[test]
    fn titles_lose_region_tags() {
        assert_eq!(clean_title("Legend_of_Zelda (USA) [!]"), "Legend of Zelda");
        assert_eq!(clean_title("Crash.Bandicoot.2"), "Crash Bandicoot 2");
    }

    #[test]
    fn rom_ids_are_stable_and_path_specific() {
        let a = rom_id("ps2", Path::new("D:\\roms\\A.iso"));
        assert_eq!(a, rom_id("ps2", Path::new("d:\\roms\\a.iso")));
        assert_ne!(a, rom_id("ps2", Path::new("D:\\roms\\B.iso")));
        assert_ne!(a, rom_id("ps1", Path::new("D:\\roms\\A.iso")));
    }

    #[test]
    fn every_platform_has_known_extensions() {
        for platform in PLATFORMS {
            assert!(
                !platform.exts.is_empty() || is_folder_platform(platform.id),
                "{} has no extensions",
                platform.id
            );
        }
        for preset in PRESETS {
            for id in preset.platforms {
                assert!(platform(id).is_some(), "{} names unknown platform {id}", preset.id);
            }
            assert!(
                preset.args.iter().any(|arg| arg.contains("%ROM%")),
                "{} never receives the ROM",
                preset.id
            );
        }
    }

    #[test]
    fn scummvm_reads_folders_as_games() {
        let args = args_for_rom(
            "C:\\Program Files\\ScummVM\\scummvm.exe",
            "D:\\games\\The Neverhood",
            Some("scummvm"),
        )
        .expect("scummvm preset")
        .expect("preset args");
        assert_eq!(
            args,
            vec!["--path=D:\\games\\The Neverhood", "--auto-detect", "--fullscreen"]
        );
        assert!(is_folder_platform("scummvm"));
        assert!(!is_folder_platform("ps2"));
    }

    #[test]
    fn scan_runs_with_default_settings() {
        let (games, status) = scan();
        assert_eq!(status.name, "Emulators");
        assert!(games.iter().all(|g| g.game_id.starts_with("emu::")));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lobby-cover-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    fn touch(path: &Path) {
        std::fs::write(path, b"x").expect("write file");
    }

    #[test]
    fn cover_beside_the_rom_is_found() {
        let dir = scratch("beside");
        let rom = dir.join("Crash Bandicoot.chd");
        touch(&rom);
        let art = dir.join("Crash Bandicoot.png");
        touch(&art);
        assert_eq!(
            find_cover(&rom, false, &mut ArtIndex::default()),
            Some(art_url(&art))
        );
    }

    #[test]
    fn cover_in_a_media_folder_is_found() {
        let dir = scratch("media");
        let rom = dir.join("Metal Gear Solid.cue");
        touch(&rom);
        let art = dir.join("media").join("box2d").join("Metal Gear Solid.webp");
        std::fs::create_dir_all(art.parent().expect("media dir")).expect("mkdir media");
        touch(&art);
        assert_eq!(
            find_cover(&rom, false, &mut ArtIndex::default()),
            Some(art_url(&art))
        );
    }

    #[test]
    fn folder_games_look_inside_their_folder() {
        let dir = scratch("folder");
        let game = dir.join("The Neverhood");
        std::fs::create_dir_all(&game).expect("mkdir game");
        touch(&game.join("data.bin"));
        let art = game.join("The Neverhood.jpg");
        touch(&art);
        assert_eq!(
            find_cover(&game, true, &mut ArtIndex::default()),
            Some(art_url(&art))
        );
    }

    #[test]
    fn art_listings_are_shared_between_roms() {
        let dir = scratch("shared");
        let mut index = ArtIndex::default();
        let rom = dir.join("Loom.iso");
        touch(&rom);
        assert_eq!(find_cover(&rom, false, &mut index), None);
        // the folder was listed once and reused for the second lookup
        let art = dir.join("Loom.png");
        touch(&art);
        assert_eq!(find_cover(&rom, false, &mut index), None, "cached listing");
        assert_eq!(
            find_cover(&rom, false, &mut ArtIndex::default()),
            Some(art_url(&art)),
            "a fresh listing finds the new file"
        );
    }

    #[test]
    fn data_folders_take_the_parent_name() {
        assert_eq!(
            folder_title(Path::new("E:\\games\\neverhood\\data")),
            "Neverhood"
        );
        assert_eq!(folder_title(Path::new("E:\\games\\The Neverhood\\game")), "The Neverhood");
    }

    #[test]
    fn non_generic_folders_keep_their_own_name() {
        assert_eq!(folder_title(Path::new("E:\\games\\The Neverhood")), "The Neverhood");
        assert_eq!(folder_title(Path::new("E:\\games\\the neverhood")), "The Neverhood");
        assert_eq!(folder_title(Path::new("E:\\games\\iSPY")), "iSPY");
    }

    #[test]
    fn data_folder_game_finds_art_beside_it() {
        let dir = scratch("datafolder");
        let game = dir.join("neverhood");
        let data = game.join("data");
        std::fs::create_dir_all(&data).expect("mkdir data");
        touch(&data.join("monkey1.000"));
        let art = game.join("neverhood.png");
        touch(&art);
        assert_eq!(
            find_cover(&data, true, &mut ArtIndex::default()),
            Some(art_url(&art))
        );
    }

    #[test]
    fn no_art_keeps_the_gradient() {
        let dir = scratch("none");
        let rom = dir.join("Loom.iso");
        touch(&rom);
        assert_eq!(find_cover(&rom, false, &mut ArtIndex::default()), None);
    }
}

/// What Settings → Emulators shows: which emulators were found, and the ROM
/// folders the user picked.
pub fn status_json() -> serde_json::Value {
    let detected = detect();
    let settings = settings_value();
    let rom_folders = settings
        .get("emulators")
        .and_then(|e| e.get("romFolders"))
        .cloned()
        .unwrap_or_else(|| serde_json::json!([]));

    let presets: Vec<serde_json::Value> = PRESETS
        .iter()
        .map(|preset| {
            let found = detected
                .iter()
                .find(|(candidate, _)| candidate.id == preset.id)
                .map(|(_, path)| path.display().to_string());
            let labels: Vec<&str> = preset
                .platforms
                .iter()
                .filter_map(|id| platform(id).map(|p| p.label))
                .collect();
            serde_json::json!({
                "id": preset.id,
                "name": preset.name,
                "platforms": preset.platforms,
                "platformLabels": labels,
                "path": found,
                "found": found.is_some(),
            })
        })
        .collect();

    serde_json::json!({

        "presets": presets,
        "platforms": PLATFORMS
            .iter()
            .map(|p| serde_json::json!({ "id": p.id, "label": p.label }))
            .collect::<Vec<_>>(),
        "romFolders": rom_folders,
        "detectedCount": detected.len(),
    })
}
