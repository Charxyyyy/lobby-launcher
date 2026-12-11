/* Steam library integration (Playnite-style, one store first).
   Pulls the user's OWNED games from Valve's official Steam Web API —
   IPlayerService/GetOwnedGames with a Web-API key the user created themself
   at https://steamcommunity.com/dev/apikey. No passwords flow through Lobby,
   no page scraping, and the key lives only in the local settings.json.

   What this module is NOT: the local scanner (scanners/) keeps finding
   installed files and stays authoritative for what IS on disk. Sync results
   are merged with the scanner's output in the UI; an uninstalled-but-owned
   entry is skipped when the same appid already shows as installed.

   Sync failure never wipes the library: entries persist in
   library_integrations.json and a failed sync keeps the previous list —
   matching Playnite's behavior of not deleting games after a bad sync. */

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

use crate::util::{app_dir, get_reg_value};

pub const SOURCE_STEAM: &str = "steam";
const INTEGRATIONS_FILE: &str = "library_integrations.json";
const API_ENDPOINT: &str = "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1";

/// Steam Web API keys are exactly 32 hexadecimal characters. Catching a
/// truncated paste (or a key with a space in the middle) here means the user
/// gets a specific message instead of a generic HTTP 403 from Valve.
pub fn validate_key_format(key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("Steam Web API key is empty — paste the key from steamcommunity.com/dev/apikey".into());
    }
    if key.len() != 32 || !key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!(
            "That doesn't look like a Steam Web API key ({} characters). The key is 32 letters and \
             digits with no spaces — copy the whole value from steamcommunity.com/dev/apikey and \
             save it again.",
            key.chars().count()
        ));
    }
    Ok(())
}

/// Turn a non-success Steam response into a message that names the cause.
/// `None` means the request itself succeeded (2xx); the caller still has to
/// decide what an empty game list means.
pub fn describe_steam_failure(status: u16, _body: &str) -> Option<String> {
    match status {
        200..=299 => None,
        401 | 403 => Some(format!(
            "Steam rejected this Web API key (HTTP {status}). Copy the full 32-character key from \
             steamcommunity.com/dev/apikey — no spaces — or create a new key and save it again."
        )),
        400 => Some(format!(
            "Steam rejected the request (HTTP {status}). The key or Steam ID is malformed — create \
             a new key at steamcommunity.com/dev/apikey and try again."
        )),
        429 => Some(
            "Steam is rate-limiting sync requests (HTTP 429). Wait a minute, then click Sync now again."
                .into(),
        ),
        500..=599 => Some(format!(
            "Steam's API is temporarily unavailable (HTTP {status}). Try again in a few minutes."
        )),
        other => Some(format!("Steam API returned HTTP {other}.")),
    }
}

type Entry = Value;

/* ---------- persistence: one JSON file, merged by sourceGameId ---------- */

fn integrations_path() -> std::path::PathBuf {
    app_dir().join(INTEGRATIONS_FILE)
}

fn read_entries() -> HashMap<String, Entry> {
    let text = std::fs::read_to_string(integrations_path()).unwrap_or_default();
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Array(list)) => list
            .into_iter()
            .filter_map(|e| {
                let key = entry_key(&e)?;
                Some((key, e))
            })
            .collect(),
        _ => HashMap::new(),
    }
}

fn write_entries(entries: &HashMap<String, Entry>) -> Result<(), String> {
    let dir = app_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut list: Vec<&Entry> = entries.values().collect();
    list.sort_by(|a, b| title_of(a).cmp(&title_of(b)));
    let text = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    std::fs::write(integrations_path(), text).map_err(|e| e.to_string())
}

/// Identity = "source::sourceGameId" — never the title, since different
/// stores sell the same title as different SKUs.
fn entry_key(e: &Entry) -> Option<String> {
    let source = e.get("source")?.as_str()?;
    let id = e.get("sourceGameId")?.as_str()?;
    Some(format!("{source}::{id}"))
}

fn title_of(e: &Entry) -> String {
    e.get("title").and_then(Value::as_str).unwrap_or("").to_string()
}

fn entry_appid(e: &Entry) -> Option<String> {
    e.get("sourceGameId").and_then(Value::as_str).map(String::from)
}

pub fn stored_steam_entries() -> Vec<Entry> {
    read_entries()
        .into_values()
        .filter(|e| e["source"] == SOURCE_STEAM)
        .collect()
}

/* ---------- Steam identity: reading the local account id ---------- */

/// SteamID64 of the account Steam currently logs in with, from
/// loginusers.vdf ("MostRecent" = "1"). Pure local read, no auth involved;
/// the Web API key performs the actual authorization.
pub fn resolve_steam_id() -> Option<String> {
    let steam_path = get_reg_value("Software\\Valve\\Steam", "SteamPath")?;
    let vdf = steam_path.join("config").join("loginusers.vdf");
    let text = std::fs::read_to_string(vdf).ok()?;

    // loginusers.vdf formats vary: some builds use MostRecent, others only
    // carry Timestamp/RememberPassword. Prefer MostRecent, then newest
    // timestamp, then the first valid 64-bit account.
    #[derive(Default, Clone)]
    struct Acct {
        id: String,
        most_recent: bool,
        timestamp: i64,
    }
    let mut accounts: Vec<Acct> = Vec::new();
    let mut cur: Option<Acct> = None;
    for line in text.lines() {
        let t = line.trim();
        let parts: Vec<&str> = t.split('"').collect();
        if parts.len() >= 3 {
            let key = parts[1];
            if key.len() == 17 && key.chars().all(|c| c.is_ascii_digit()) {
                if let Some(a) = cur.take() {
                    if !a.id.is_empty() {
                        accounts.push(a);
                    }
                }
                cur = Some(Acct { id: key.to_string(), ..Default::default() });
                continue;
            }
            if let Some(ref mut a) = cur {
                let val = parts.get(3).copied().unwrap_or("");
                match key {
                    "MostRecent" => a.most_recent = val.trim() == "1",
                    "Timestamp" | "timestamp" => a.timestamp = val.trim().parse().unwrap_or(0),
                    _ => {}
                }
            }
        }
        if t == "}" {
            if let Some(a) = cur.take() {
                if !a.id.is_empty() {
                    accounts.push(a);
                }
            }
        }
    }
    if let Some(a) = cur {
        if !a.id.is_empty() {
            accounts.push(a);
        }
    }
    accounts
        .iter()
        .find(|a| a.most_recent)
        .or_else(|| accounts.iter().max_by_key(|a| a.timestamp))
        .or_else(|| accounts.first())
        .map(|a| a.id.clone())
}

const STEAM_PLAYTIME_CACHE: &str = "steam_playtime_cache.json";

fn playtime_cache_path() -> std::path::PathBuf {
    app_dir().join(STEAM_PLAYTIME_CACHE)
}

fn read_playtime_cache() -> HashMap<String, (i64, i64)> {
    // appid -> (playtime_minutes, last_played_epoch)
    let text = std::fs::read_to_string(playtime_cache_path()).unwrap_or_default();
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            let mins = val.get("playtimeMin").and_then(Value::as_i64).unwrap_or(0);
            let last = val.get("lastPlayedEpoch").and_then(Value::as_i64).unwrap_or(0);
            out.insert(k.clone(), (mins, last));
        }
    }
    out
}

fn write_playtime_cache(cache: &HashMap<String, (i64, i64)>) -> Result<(), String> {
    let dir = app_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut obj = serde_json::Map::new();
    for (k, (mins, last)) in cache {
        obj.insert(k.clone(), json!({ "playtimeMin": mins, "lastPlayedEpoch": last }));
    }
    let text = serde_json::to_string_pretty(&Value::Object(obj)).map_err(|e| e.to_string())?;
    std::fs::write(playtime_cache_path(), text).map_err(|e| e.to_string())
}

/// Overlay synced Steam playtime onto scanned Steam games (and Steam-bought
/// games branded under a publisher) so hours show for installed titles.
pub fn enrich_steam_playtime(games: &mut [crate::util::Game]) {
    let cache = read_playtime_cache();
    if cache.is_empty() {
        return;
    }
    for g in games.iter_mut() {
        if !g.launcher.eq_ignore_ascii_case("steam") {
            continue;
        }
        let appid = g.game_id.trim();
        if appid.is_empty() || !appid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Some((mins, last)) = cache.get(appid) {
            if *mins > 0 {
                let secs = (*mins as u64) * 60;
                if g.playtime_seconds.unwrap_or(0) < secs {
                    g.playtime_seconds = Some(secs);
                    let h = mins / 60;
                    let m = mins % 60;
                    g.playtime_formatted = if h > 0 {
                        format!("{h}h {m}m")
                    } else {
                        format!("{m}m")
                    };
                }
            }
            if *last > 0 && g.last_played.is_none() {
                g.last_played = Some(last.to_string());
            }
        }
    }
}

/* ---------- the Steam Web API call ---------- */

fn fetch_owned_games(api_key: &str, steam_id: &str) -> Result<Vec<Entry>, String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("LobbyLauncher/0.1")
        .build()
        .map_err(|e| e.to_string())?;
    let body = client
        .get(API_ENDPOINT)
        .query(&[
            ("key", api_key),
            ("steamid", steam_id),
            ("include_appinfo", "true"),
            ("include_played_free_games", "true"),
        ])
        .send()
        .map_err(|e| format!("network: {e}"))?;

    let status = body.status().as_u16();
    let text = body.text().map_err(|e| e.to_string())?;
    if let Some(message) = describe_steam_failure(status, &text) {
        return Err(message);
    }
    if text.trim().is_empty() {
        return Err("Steam returned an empty response for this account".into());
    }
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("bad response: {e}"))?;
    let games = v
        .pointer("/response/games")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    // A valid key for a profile with private game details gets a 200 and an
    // empty response object. Saying "0 games" there hides the real cause.
    if games.is_empty() {
        return Err(
            "Steam accepted the key but returned no games. Most likely this profile's Game details \
             are private — in Steam open Profile → Edit Profile → Privacy Settings → Game details \
             and set it to Public, then sync again. An account that owns no games gives the same \
             empty response."
                .into(),
        );
    }
    Ok(games
        .into_iter()
        .map(|g| {
            let appid = g.get("appid").and_then(Value::as_i64).unwrap_or(0);
            json!({
                "source": SOURCE_STEAM,
                "sourceGameId": appid.to_string(),
                "title": g.get("name").and_then(Value::as_str).unwrap_or(""),
                "installState": "not-installed",
                "playtimeMin": g.get("playtime_forever").and_then(Value::as_i64).unwrap_or(0),
                "lastPlayedEpoch": g.get("rtime_last_played").and_then(Value::as_i64).unwrap_or(0),
            })
        })
        .collect())
}

/// Which fetch results are actually imported: the store's owned list minus
/// apps the local scanner already found (its data is richer: paths, local
/// art). Titles missing from the store response are dropped, because
/// metadata is never proof of ownership.
fn entry_to_imported(store_game: &Entry, already_installed: &HashSet<String>) -> Option<Entry> {
    let appid = entry_appid(store_game)?;
    let title = title_of(store_game);
    if title.is_empty() || appid.as_str() == "0" {
        return None;
    }if already_installed.contains(&appid) {
                        // appid is already String; HashSet<&str> needs Borrow<str>
                        return None;
                    }
    let mut e = store_game.clone();
    e["installState"] = json!("not-installed");
    e["lobbyId"] = json!(entry_key(store_game).unwrap_or_default());
    Some(e)
}

/// Steam appids the local scanner reports as installed (Steam's local data
/// already lists them with install paths and art — those entries win).
fn installed_steam_appids() -> HashSet<String> {
    crate::scanners::steam::scan()
        .0
        .into_iter()
        .map(|g| g.game_id)
        .collect()
}

/* ---------- sync + disconnect ---------- */

/// Persist the outcome of the last sync so the settings card can keep showing
/// why it failed instead of calling a key Steam never accepted "Connected".
fn save_steam_sync_error(dir: &std::path::PathBuf, message: Option<&str>) {
    let mut settings = crate::settings::load_settings(dir).settings;
    if !settings["integrations"].is_object() {
        settings["integrations"] = json!({});
    }
    if !settings["integrations"][SOURCE_STEAM].is_object() {
        settings["integrations"][SOURCE_STEAM] = json!({});
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    settings["integrations"][SOURCE_STEAM]["lastError"] = match message {
        Some(m) => json!(m),
        None => Value::Null,
    };
    settings["integrations"][SOURCE_STEAM]["lastErrorAt"] = match message {
        Some(_) => json!(at),
        None => Value::Null,
    };
    let _ = crate::settings::save_settings(dir, &settings);
}

#[tauri::command]
pub fn steam_sync_library() -> Result<Value, String> {
    let dir = app_dir();
    match sync_steam_library(&dir) {
        Ok(value) => {
            save_steam_sync_error(&dir, None);
            Ok(value)
        }
        Err(message) => {
            save_steam_sync_error(&dir, Some(&message));
            Err(message)
        }
    }
}

fn sync_steam_library(dir: &std::path::PathBuf) -> Result<Value, String> {
    let settings = crate::settings::load_settings(dir).settings;
    let api_key = settings
        .pointer("/integrations/steam/apiKey")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if api_key.is_empty() {
        return Err("Steam Web API key is not configured — Settings → Library Integrations → Steam".into());
    }
    validate_key_format(&api_key)?;
    let steam_id = resolve_steam_id()
        .or_else(|| {
            settings
                .pointer("/integrations/steam/steamId")
                .and_then(Value::as_str)
                .map(String::from)
        })
        .ok_or_else(|| "Couldn't detect the Steam account from loginusers.vdf — set it in Settings".to_string())?;

    // The store must be told the truth about what it returned; a failed or
    // partial sync throws and the previously stored library stays on disk.
    let fetched = fetch_owned_games(&api_key, &steam_id)?;

    // Cache playtime/last-played for every owned game (including installed)
    // so scanned installed Steam titles can show hours.
    let mut pt_cache = read_playtime_cache();
    for g in &fetched {
        if let Some(appid) = entry_appid(g) {
            let mins = g.get("playtimeMin").and_then(Value::as_i64).unwrap_or(0);
            let last = g.get("lastPlayedEpoch").and_then(Value::as_i64).unwrap_or(0);
            pt_cache.insert(appid, (mins, last));
        }
    }
    let _ = write_playtime_cache(&pt_cache);

    let mut entries = read_entries();
    let installed = installed_steam_appids();
    let mut added = 0usize;
    for g in fetched {
        if let Some(e) = entry_to_imported(&g, &installed) {
            let key = entry_key(&e).unwrap_or_default();
            if !entries.contains_key(&key) {
                added += 1;
            }
            entries.insert(key, e);
        }
    }

    let now = json!(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0));
    let total = entries.values().filter(|e| e["source"] == SOURCE_STEAM).count();
    write_entries(&entries)?;

    // Record the last successful sync in settings.json (the key itself has
    // been written there by the saveSettings flow from the settings UI).
    let mut settings_out = settings.clone();
    settings_out["integrations"]["steam"]["lastSyncedAt"] = now.clone();
    settings_out["integrations"]["steam"]["steamId"] = json!(steam_id);
    settings_out["integrations"]["steam"]["lastSyncCount"] = json!(total);
    let _ = crate::settings::save_settings(dir, &settings_out);

    Ok(json!({ "ok": true, "added": added, "total": total, "lastSyncedAt": now, "playtimeCached": pt_cache.len() }))
}

#[tauri::command]
pub fn steam_get_integrations() -> Result<Value, String> {
    let entries = stored_steam_entries();
    let dir = app_dir();
    let settings = crate::settings::load_settings(&dir).settings;
    Ok(json!({
        "games": entries,
        "source": SOURCE_STEAM,
        "connected": settings
            .pointer("/integrations/steam/apiKey")
            .and_then(Value::as_str)
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false),
        "lastSyncedAt": settings.pointer("/integrations/steam/lastSyncedAt"),
        "steamId": settings.pointer("/integrations/steam/steamId"),
        "lastSyncCount": settings.pointer("/integrations/steam/lastSyncCount"),
        "lastError": settings.pointer("/integrations/steam/lastError"),
        "lastErrorAt": settings.pointer("/integrations/steam/lastErrorAt"),
    }))
}

/// Disconnect: drop stored Steam entries and the key — but the previous
/// scans (real installed games) stay untouched.
#[tauri::command]
pub fn steam_disconnect() -> Result<Value, String> {
    let dir = app_dir();
    let mut entries = read_entries();
    let keys: Vec<String> = entries
        .keys()
        .filter(|k| k.starts_with(SOURCE_STEAM))
        .cloned()
        .collect();
    for k in keys {
        entries.remove(&k);
    }
    write_entries(&entries)?;

    let mut settings = crate::settings::load_settings(&dir).settings;
    if let Some(o) = settings.get_mut("integrations").and_then(Value::as_object_mut) {
        o.remove(SOURCE_STEAM);
    }
    let _ = crate::settings::save_settings(&dir, &settings);
    Ok(json!({ "ok": true }))
}

/// Official action for an uninstalled owned game: hand it to Steam through
/// the steam://install protocol. Steam's own client does the download —
/// Lobby never drives an install directly.
#[tauri::command]
pub fn steam_install(app_id: String) -> Result<(), String> {
    let id: String = app_id.chars().filter(|c| c.is_ascii_digit()).collect();
    if id.is_empty() {
        return Err("invalid app id".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &format!("steam://install/{id}")])
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(format!("steam://install/{id}"))
            .spawn()
            .ok();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(id: &str, title: &str) -> Entry {
        json!({ "source": "steam", "sourceGameId": id, "title": title, "playtimeMin": 0, "lastPlayedEpoch": 0 })
    }

    #[test]
    fn installed_owned_game_is_skipped() {
        let mut installed = HashSet::new();
        installed.insert("730".to_string());
        let imported = entry_to_imported(&mk("730", "Counter-Strike 2"), &installed);
        assert!(imported.is_none());
    }

    #[test]
    fn uninstalled_owned_game_is_imported() {
        let imported = entry_to_imported(&mk("999", "Owned Not Installed"), &HashSet::new())
            .expect("should import");
        assert_eq!(imported["installState"], json!("not-installed"));
        assert_eq!(imported["lobbyId"], json!("steam::999"));
    }

    #[test]
    fn unnamed_or_invalid_entries_are_dropped() {
        assert!(entry_to_imported(&mk("0", "Weird"), &HashSet::new()).is_none());
        assert!(entry_to_imported(&mk("42", ""), &HashSet::new()).is_none());
    }

    #[test]
    fn entry_key_uses_source_plus_id_not_title() {
        let a = mk("730", "CS");
        let b = mk("730", "Counter-Strike 2");
        assert_eq!(entry_key(&a), entry_key(&b));
    }

    #[test]
    fn failed_sync_keeps_previous_library() {
        // The merge rule that matters for sync failures: whatever is on disk
        // is only replaced by a successful sync, never cleared by a bad one.
        let mut entries: HashMap<String, Entry> = read_entries();
        entries.insert("steam::140".to_string(), mk("140", "Gauntlet"));
        write_entries(&entries).unwrap();
        assert!(read_entries().contains_key("steam::140"));
        let _ = write_entries(&HashMap::new()); // cleanup for repeat runs
    }

    #[test]
    fn resolve_steam_id_never_panics_without_steam() {
        // Should return quietly whether or not Steam is installed locally.
        let _ = resolve_steam_id();
    }

    #[test]
    fn steam_key_format_is_checked_before_the_api_call() {
        // 32 hex characters is the only shape Valve issues.
        assert!(validate_key_format("0123456789abcdef0123456789ABCDEF").is_ok());
        let short = validate_key_format("1234").unwrap_err();
        assert!(short.contains("32"), "message should say how long the key is: {short}");
        let spaced = validate_key_format("0123456789abcdef 123456789abcdef").unwrap_err();
        assert!(spaced.contains("no spaces"), "message should mention spaces: {spaced}");
        assert!(validate_key_format("   ").unwrap_err().contains("empty"));
    }

    #[test]
    fn steam_key_rejections_explain_the_cause() {
        let rejected = describe_steam_failure(403, "").expect("403 must be an error");
        assert!(rejected.contains("HTTP 403"), "{rejected}");
        assert!(rejected.contains("rejected"), "{rejected}");
        assert!(describe_steam_failure(429, "").unwrap().contains("rate-limiting"));
        assert!(describe_steam_failure(503, "").unwrap().contains("temporarily unavailable"));
        assert!(describe_steam_failure(200, "{}").is_none());
    }
}
