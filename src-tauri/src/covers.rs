/* Cover-art resolver for cards that have no art from their scanner or from
   the classic Steam CDN path.

   Two real cases drove this:
   - Counter-Strike:Global Offensive is a store-only legacy app (appid
     4465480). Every legacy CDN path (/steam/apps/<id>/library_600x900.jpg,
     header.jpg, capsule*) returns 404 for it, and the store search does not
     list it at all. Its art only exists under Steam's newer store asset CDN,
     which the appdetails payload points at (header_image).
   - Rockstar/Riot games are installed locally with no store id, so they
     have no art either until a title lookup finds one.

   The webview can't call Steam's JSON endpoints (no CORS headers), so the
   lookup happens here and is cached in lobby_data/covers.json: one request
   per title, ever. The caller still keeps its typographic fallback for when
   this returns nothing. */

use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::util::app_dir;

const COVERS_FILE: &str = "covers.json";

fn cache_path() -> PathBuf {
    app_dir().join(COVERS_FILE)
}

fn read_cache() -> HashMap<String, String> {
    std::fs::read_to_string(cache_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_cache(map: &HashMap<String, String>) {
    if let Ok(text) = serde_json::to_string_pretty(map) {
        let _ = std::fs::write(cache_path(), text);
    }
}

fn normalize(title: &str) -> String {
    title
        .to_lowercase()
        .replace([':', '-', '\u{2013}', '\u{2122}', '\u{ae}'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Titles whose Steam appid a store search cannot find (delisted page or a
/// different store edition) but whose library art should still show.
fn known_appid(title: &str) -> Option<&'static str> {
    match normalize(title).as_str() {
        "grand theft auto v" | "grand theft auto v legacy" => Some("271590"),
        "grand theft auto v enhanced" => Some("3240220"),
        "red dead redemption 2" => Some("1174180"),
        _ => None,
    }
}

fn client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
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

/// Portrait library art still lives on the classic CDN path even when the
/// store payload does not list it (GTA V Legacy, appid 271590), so probe it
/// first: a portrait fills the 2:3 card, a header has to be letterboxed.
fn cdn_portrait(app_id: &str) -> Option<String> {
    let url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/library_600x900.jpg");
    let res = client()?.head(&url).send().ok()?;
    if res.status().is_success() {
        Some(url)
    } else {
        None
    }
}

/// Best art Steam's store knows for an app: portrait library art when the app
/// has it, otherwise the wide header (the card letterboxes wide art).
fn store_art(app_id: &str) -> Option<String> {
    if let Some(art) = cdn_portrait(app_id) {
        return Some(art);
    }
    let url = format!(
        "https://store.steampowered.com/api/appdetails?appids={app_id}&l=en&filters=basic"
    );
    let res = client()?.get(url).send().ok()?;
    if !res.status().is_success() {
        return None;
    }
    let json: Value = serde_json::from_str(&res.text().ok()?).ok()?;
    let data = json.get(app_id)?.get("data")?;
    for key in [
        "library_600x900",
        "header_image",
        "capsule_imagev5",
        "capsule_image",
    ] {
        if let Some(art) = data.get(key).and_then(|v| v.as_str()) {
            if !art.is_empty() {
                return Some(art.to_string());
            }
        }
    }
    None
}

/// Store search by title, used for launchers that expose no store id.
/// Only accepts a confident name match, so "Grand Theft Auto V" never picks
/// up an unrelated game that merely shares a word.
fn search_appid(title: &str) -> Option<String> {
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&cc=us&l=en",
        percent_encode(title)
    );
    let res = client()?.get(url).send().ok()?;
    if !res.status().is_success() {
        return None;
    }
    let json: Value = serde_json::from_str(&res.text().ok()?).ok()?;
    let wanted = normalize(title);
    let items = json.get("items")?.as_array()?;
    for item in items {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or_default();
        let found = normalize(name);
        let confident = found == wanted
            || (found.contains(&wanted) || wanted.contains(&found))
                && found.len().min(wanted.len()) * 2 >= found.len().max(wanted.len());
        if confident {
            return item.get("id").map(|id| id.to_string().trim_matches('"').to_string());
        }
    }
    None
}

/// Resolve a cover URL for a game the scanner could not dress. `app_id` is
/// the store id when the source provides one (Steam entries always do).
#[tauri::command]
pub fn resolve_cover(title: String, app_id: Option<String>) -> Result<String, String> {
    let key = match app_id.as_deref().filter(|a| !a.trim().is_empty()) {
        Some(id) => format!("app:{}", id.trim()),
        None => format!("title:{}", normalize(&title)),
    };

    let mut cache = read_cache();
    if let Some(hit) = cache.get(&key) {
        return Ok(hit.clone());
    }

    let mut candidates: Vec<String> = Vec::new();
    if let Some(id) = app_id.as_deref().map(str::trim).filter(|a| !a.is_empty()) {
        candidates.push(id.to_string());
    }
    if let Some(id) = known_appid(&title) {
        candidates.push(id.to_string());
    }
    if let Some(id) = search_appid(&title) {
        candidates.push(id);
    }

    for id in candidates {
        if let Some(art) = store_art(&id) {
            cache.insert(key, art.clone());
            write_cache(&cache);
            return Ok(art);
        }
    }
    Err(format!("No store art found for {title}"))
}
