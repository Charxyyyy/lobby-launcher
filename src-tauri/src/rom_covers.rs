/* Automatic box art for console games.

   ROMs ship no art, so a scanned shelf used to be all generated gradients.
   libretro's thumbnail server publishes box art for every platform it supports
   under a plain directory index:

       https://thumbnails.libretro.com/<System>/Named_Boxarts/<Game>.png

   It needs no account or API key, and its file names follow the No-Intro
   naming the scrapers use ("Crash Bandicoot (USA)"). The webview can't read
   that index itself (no CORS headers, and it is megabytes of HTML), so the
   lookup happens here: one index download per console, cached on disk, then a
   title match per ROM. Everything is best-effort — no art, no error, and the
   card keeps its local file art or its gradient. */

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::util::app_dir;

const INDEX_TTL: Duration = Duration::from_secs(60 * 60 * 24 * 30);
const CACHE_FILE: &str = "rom_covers.json";

/// Platform id (scanners/emulators.rs) → libretro system folder. Switch has no
/// folder on the server (404), so it is deliberately absent.
const SYSTEMS: &[(&str, &str)] = &[
    ("ps1", "Sony - PlayStation"),
    ("ps2", "Sony - PlayStation 2"),
    ("ps3", "Sony - PlayStation 3"),
    ("psp", "Sony - PlayStation Portable"),
    ("psvita", "Sony - PlayStation Vita"),
    ("xbox", "Microsoft - Xbox"),
    ("xbox360", "Microsoft - Xbox 360"),
    ("gc", "Nintendo - GameCube"),
    ("wii", "Nintendo - Wii"),
    ("wiiu", "Nintendo - Wii U"),
    ("nds", "Nintendo - Nintendo DS"),
    ("3ds", "Nintendo - Nintendo 3DS"),
    ("gb", "Nintendo - Game Boy"),
    ("gbc", "Nintendo - Game Boy Color"),
    ("gba", "Nintendo - Game Boy Advance"),
    ("n64", "Nintendo - Nintendo 64"),
    ("nes", "Nintendo - Nintendo Entertainment System"),
    ("snes", "Nintendo - Super Nintendo Entertainment System"),
    ("genesis", "Sega - Mega Drive - Genesis"),
    ("dreamcast", "Sega - Dreamcast"),
    ("arcade", "MAME"),
    ("scummvm", "ScummVM"),
];

fn client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Lobby/1.3.1 (+local launcher)")
        .build()
        .ok()
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// A title as lowercased words, with region / revision tags ("(USA)", "[!]")
/// removed. Order is kept, for the prefix match below.
fn clean_words(title: &str) -> Vec<String> {
    let mut cleaned = String::new();
    let mut depth = 0usize;
    for ch in title.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => cleaned.push(ch),
            _ => {}
        }
    }
    cleaned
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(|w| w.to_string())
        .collect()
}

/// Word order ignored, so "The Legend of Zelda" and "Legend of Zelda, The
/// (USA)" compare equal.
fn title_key(title: &str) -> Vec<String> {
    let mut words = clean_words(title);
    words.sort();
    words
}

/// A numbered sequel marker. Used to refuse the loose (prefix) match, so a
/// library with only "Doom II" never dresses "Doom" with the wrong box.
fn is_sequel_number(word: &str) -> bool {
    matches!(
        word,
        "ii" | "iii" | "iv" | "v" | "vi" | "vii" | "viii" | "ix" | "x"
    ) || word.chars().all(|c| c.is_ascii_digit())
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// Sequel markers in a title (digits and roman numerals). Two names only
/// compare as a typo of each other when these agree, so "Tekken 3" is never
/// treated as a misspelling of "Tekken".
fn sequel_tokens(words: &[String]) -> Vec<String> {
    words
        .iter()
        .filter(|word| is_sequel_number(word))
        .cloned()
        .collect()
}

/// Articles carry no meaning for matching, and their absence is the most
/// common difference between a folder name and a database title.
fn without_articles(words: &[String]) -> String {
    words
        .iter()
        .filter(|word| !matches!(word.as_str(), "the" | "a" | "an"))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
}

/// How many single-character mistakes a title of this length may have. Kept
/// tight on purpose: a folder called `Neverhoood` should still find The
/// Neverhood, but `Doom` must never be dressed as `Doom II`.
fn typo_budget(len: usize) -> usize {
    if len >= 10 {
        2
    } else if len >= 6 {
        1
    } else {
        0
    }
}

/// Region preference for equal title matches: USA, then World, then Europe,
/// then anything else, then Japan-only releases.
fn region_rank(name: &str) -> u8 {
    let lower = name.to_lowercase();
    if lower.contains("(usa") {
        0
    } else if lower.contains("(world") {
        1
    } else if lower.contains("(europe") {
        2
    } else if lower.contains("(japan") {
        4
    } else {
        3
    }
}

/// Best thumbnail name for a title out of one system's box-art listing.
fn pick_match<'a>(names: &'a [String], title: &str) -> Option<&'a String> {
    let wanted = title_key(title);
    if wanted.is_empty() {
        return None;
    }
    if let Some(best) = names
        .iter()
        .filter(|name| title_key(name.trim_end_matches(".png")) == wanted)
        .min_by_key(|name| (region_rank(name), name.len()))
    {
        return Some(best);
    }

    // Loose match: the database name starts with the whole title, as in
    // "Monkey Island 2" vs "Monkey Island 2 - LeChuck's Revenge (USA)".
    let ordered = clean_words(title);
    if let Some(best) = names
        .iter()
        .filter(|name| {
            let words = clean_words(name.trim_end_matches(".png"));
            words.len() > ordered.len()
                && words.starts_with(&ordered)
                && !is_sequel_number(&words[ordered.len()])
        })
        .min_by_key(|name| (region_rank(name), name.len()))
    {
        return Some(best);
    }

    // Typo tolerance: ROM folders are named by hand, so `Neverhoood` should
    // still find The Neverhood. Whole-title near-misses only, with sequel
    // markers required to agree, so unrelated titles stay unmatched.
    let wanted_plain = without_articles(&ordered);
    let wanted_sequels = sequel_tokens(&ordered);
    let budget = typo_budget(wanted_plain.chars().count());
    if budget == 0 {
        return None;
    }
    names
        .iter()
        .filter_map(|name| {
            let words = clean_words(name.trim_end_matches(".png"));
            if sequel_tokens(&words) != wanted_sequels {
                return None;
            }
            let candidate = without_articles(&words);
            let distance = levenshtein(&wanted_plain, &candidate);
            let budget = typo_budget(wanted_plain.chars().count().max(candidate.chars().count()));
            (distance > 0 && distance <= budget)
                .then_some((distance, region_rank(name), name.len(), name))
        })
        .min_by_key(|(distance, region, len, _)| (*distance, *region, *len))
        .map(|(_, _, _, name)| name)
}

fn listings_dir() -> PathBuf {
    app_dir().join("romcovers")
}

fn index_path(system: &str) -> PathBuf {
    let safe: String = system
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    listings_dir().join(format!("{safe}.txt"))
}

fn read_listing(system: &str) -> Option<Vec<String>> {
    let path = index_path(system);
    let meta = std::fs::metadata(&path).ok()?;
    let fresh = meta
        .modified()
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .map(|age| age < INDEX_TTL)
        .unwrap_or(false);
    if !fresh {
        return None;
    }
    let text = std::fs::read_to_string(&path).ok()?;
    Some(text.lines().map(|line| line.to_string()).collect())
}

fn write_listing(system: &str, names: &[String]) {
    let dir = listings_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = std::fs::write(index_path(system), names.join("\n"));
}

/// Download one system's box-art index and remember just the file names.
fn fetch_listing(system: &str) -> Option<Vec<String>> {
    let url = format!(
        "https://thumbnails.libretro.com/{}/Named_Boxarts/",
        percent_encode(system)
    );
    let res = client()?.get(url).send().ok()?;
    if !res.status().is_success() {
        return None;
    }
    let html = res.text().ok()?;
    let mut names: Vec<String> = Vec::new();
    let mut rest = html.as_str();
    while let Some(start) = rest.find("href=\"") {
        rest = &rest[start + 6..];
        let Some(end) = rest.find('"') else { break };
        let href = &rest[..end];
        rest = &rest[end..];
        if !href.to_lowercase().ends_with(".png") {
            continue;
        }
        let name = percent_decode(href.rsplit('/').next().unwrap_or(href));
        if !name.is_empty() {
            names.push(name);
        }
    }
    if names.is_empty() {
        return None;
    }
    names.sort();
    write_listing(system, &names);
    Some(names)
}

fn listing(system: &str) -> Option<Vec<String>> {
    read_listing(system).or_else(|| fetch_listing(system))
}

fn read_cache() -> HashMap<String, String> {
    std::fs::read_to_string(app_dir().join(CACHE_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_cache(map: &HashMap<String, String>) {
    let dir = app_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(text) = serde_json::to_string_pretty(map) {
        let _ = std::fs::write(dir.join(CACHE_FILE), text);
    }
}

fn system_for(platform: &str) -> Option<&'static str> {
    SYSTEMS
        .iter()
        .find(|(id, _)| *id == platform)
        .map(|(_, system)| *system)
}

/// The lookup itself. Blocking on purpose: the index download is up to a few
/// megabytes of HTML, so it must never run on the UI thread — the Tauri
/// command below moves it onto a worker. `Err` simply means the card keeps
/// its gradient.
pub fn resolve_rom_cover_blocking(
    title: String,
    platform: Option<String>,
) -> Result<String, String> {
    let Some(platform) = platform.as_deref().filter(|p| !p.is_empty()) else {
        return Err("No console for this ROM".into());
    };
    let Some(system) = system_for(platform) else {
        return Err(format!("No box-art database for {platform}"));
    };
    let key = format!("{platform}::{}", title_key(&title).join(" "));

    let mut cache = read_cache();
    if let Some(hit) = cache.get(&key) {
        return Ok(hit.clone());
    }

    let names = listing(system).ok_or_else(|| format!("No box-art index for {system}"))?;
    let name = pick_match(&names, &title).ok_or_else(|| format!("No box art for {title}"))?;

    let url = format!(
        "https://thumbnails.libretro.com/{}/Named_Boxarts/{}",
        percent_encode(system),
        percent_encode(name)
    );
    cache.insert(key, url.clone());
    write_cache(&cache);
    Ok(url)
}

/// Box-art URL for a console game, looked up by title on libretro's thumbnail
/// server. Awaited off the UI thread, since the first lookup for a console
/// downloads that console's whole index.
#[tauri::command]
pub async fn resolve_rom_cover(
    title: String,
    platform: Option<String>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || resolve_rom_cover_blocking(title, platform))
        .await
        .map_err(|e| format!("Box-art lookup failed: {e}"))?
}

/// What the UI shows before/without art: which consoles have a database.
pub fn has_database(platform: &str) -> bool {
    system_for(platform).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn exact_title_matches_through_region_tags() {
        let listing = names(&[
            "Crash Bandicoot (Europe).png",
            "Crash Bandicoot (USA).png",
            "Crash Bandicoot 2 - Cortex Strikes Back (USA).png",
        ]);
        assert_eq!(
            pick_match(&listing, "Crash Bandicoot").map(String::as_str),
            Some("Crash Bandicoot (USA).png")
        );
    }

    #[test]
    fn region_preference_is_usa_then_world_then_europe() {
        let listing = names(&[
            "Loom (Japan).png",
            "Loom (Europe).png",
            "Loom (World).png",
            "Loom (USA).png",
        ]);
        assert_eq!(
            pick_match(&listing, "Loom").map(String::as_str),
            Some("Loom (USA).png")
        );
    }

    #[test]
    fn articles_and_punctuation_do_not_matter() {
        let listing = names(&["Legend of Zelda, The (USA).png", "Legend of Zelda II (USA).png"]);
        assert_eq!(
            pick_match(&listing, "The Legend of Zelda").map(String::as_str),
            Some("Legend of Zelda, The (USA).png")
        );
        assert_eq!(
            pick_match(&listing, "Spyro: Year of the Dragon").map(String::as_str),
            None
        );
    }

    #[test]
    fn subtitle_names_still_match_but_numbered_sequels_do_not() {
        let listing = names(&[
            "Monkey Island 2 - LeChuck's Revenge (USA).png",
            "Doom II (USA).png",
        ]);
        assert_eq!(
            pick_match(&listing, "Monkey Island 2").map(String::as_str),
            Some("Monkey Island 2 - LeChuck's Revenge (USA).png")
        );
        // "Doom" must not borrow Doom II's box
        assert_eq!(pick_match(&listing, "Doom"), None);
    }

    #[test]
    fn typo_in_the_folder_name_still_finds_the_game() {
        let listing = names(&["The Neverhood.png", "Neverhood, The (USA).png"]);
        // the folder in the report was literally called "Neverhoood"
        assert_eq!(
            pick_match(&names(&["The Neverhood.png"]), "Neverhoood").map(String::as_str),
            Some("The Neverhood.png")
        );
        assert_eq!(
            pick_match(&listing, "Crash Bandicot"),
            None,
            "a missing character in a different family must not match"
        );
        let ps1 = names(&["Crash Bandicoot (USA).png", "Crash Bandicoot 2 (USA).png"]);
        assert_eq!(
            pick_match(&ps1, "Crash Bandicot").map(String::as_str),
            Some("Crash Bandicoot (USA).png")
        );
    }

    #[test]
    fn sequel_titles_are_not_confused_with_the_first_game() {
        let listing = names(&["Tekken (USA).png", "Tekken 2 (USA).png"]);
        assert_eq!(
            pick_match(&listing, "Tekken 2").map(String::as_str),
            Some("Tekken 2 (USA).png")
        );
        assert_eq!(pick_match(&listing, "Tekken 3"), None);
    }

    #[test]
    fn url_encodes_spaces_and_brackets() {
        assert_eq!(
            percent_encode("Sega - Dreamcast"),
            "Sega%20-%20Dreamcast"
        );
        assert_eq!(
            percent_encode("Sonic Adventure (USA).png"),
            "Sonic%20Adventure%20%28USA%29.png"
        );
        assert_eq!(
            percent_decode("Sonic%20Adventure%20%28USA%29.png"),
            "Sonic Adventure (USA).png"
        );
    }

    #[test]
    fn platforms_map_to_real_server_folders() {
        assert_eq!(system_for("ps2"), Some("Sony - PlayStation 2"));
        assert_eq!(system_for("scummvm"), Some("ScummVM"));
        // Switch has no thumbnail folder on the server.
        assert_eq!(system_for("switch"), None);
        assert!(!has_database("switch"));
    }
}
