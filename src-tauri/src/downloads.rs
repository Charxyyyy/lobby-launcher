/* Downloads: the installs the user started from Lobby.

   Lobby never downloads game files itself — Steam does. What it CAN do is
   track the install it handed off: the request is remembered in
   lobby_data/installs.json, and the live progress is read from Steam's own
   appmanifest_<appid>.acf. That is the same source the Steam client uses, so
   the percentage, byte counts and "installed" transition are real rather
   than a guess. Deleting the game in Steam simply makes the manifest
   disappear, which shows the row as queued instead of pretending. */

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::scanners::steam;
use crate::util::app_dir;

const INSTALLS_FILE: &str = "installs.json";
/// StateFlags bit Steam sets once a title is fully installed locally.
const STATE_FULLY_INSTALLED: u64 = 4;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct InstallRequest {
    app_id: String,
    title: String,
    requested_at: u64,
}

fn installs_path() -> PathBuf {
    app_dir().join(INSTALLS_FILE)
}

fn read_requests() -> Vec<InstallRequest> {
    std::fs::read_to_string(installs_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_requests(list: &[InstallRequest]) {
    if let Ok(text) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(installs_path(), text);
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn digits(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_digit()).collect()
}

/// Every Steam library root that currently holds a manifest for `app_id`'s
/// app. The same title can live in more than one library; the first readable
/// manifest wins.
fn find_manifest(app_id: &str) -> Option<String> {
    let root = steam::find_steam_paths()?;
    for library in steam::steam_libraries(&root) {
        let manifest = library
            .join("steamapps")
            .join(format!("appmanifest_{app_id}.acf"));
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            return Some(text);
        }
    }
    None
}

/// Flat key/value pairs from an ACF (Valve's quoted-key data format).
fn acf_fields(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('"') {
            continue;
        }
        // `"key"		"value"` splits into ["", key, "\t\t", value, ""].
        let mut parts = line.split('"').skip(1);
        let Some(key) = parts.next() else { continue };
        let Some(_separator) = parts.next() else { continue };
        let Some(value) = parts.next() else { continue };
        map.entry(key.to_string()).or_insert_with(|| value.to_string());
    }
    map
}

fn number(map: &HashMap<String, String>, key: &str) -> u64 {
    map.get(key)
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

/// Open Steam's own install prompt for an appid and remember the request so
/// the Downloads tab can follow it.
#[tauri::command]
pub fn steam_request_install(app_id: String, title: String) -> Result<Value, String> {
    let id = digits(&app_id);
    if id.is_empty() {
        return Err("invalid app id".into());
    }
    let mut list = read_requests();
    if !list.iter().any(|r| r.app_id == id) {
        list.push(InstallRequest {
            app_id: id.clone(),
            title: if title.trim().is_empty() {
                format!("Steam app {id}")
            } else {
                title.trim().to_string()
            },
            requested_at: now(),
        });
        write_requests(&list);
    }
    crate::integrations::steam_install(id.clone())?;
    Ok(json!({ "ok": true, "appId": id }))
}

/// Current state of every install Lobby started, for the Downloads tab.
/// `status` is "queued" (Steam has not written a manifest yet),
/// "downloading" (bytes still moving) or "installed".
#[tauri::command]
pub fn get_downloads() -> Result<Value, String> {
    let mut items = Vec::new();
    for request in read_requests() {
        let manifest = find_manifest(&request.app_id);
        let fields = manifest.as_deref().map(acf_fields).unwrap_or_default();
        let state_flags = number(&fields, "StateFlags");
        let bytes_downloaded = number(&fields, "BytesDownloaded");
        let bytes_to_download = number(&fields, "BytesToDownload");
        let size_on_disk = number(&fields, "SizeOnDisk");

        let installed = manifest.is_some()
            && (state_flags & STATE_FULLY_INSTALLED != 0
                || (bytes_to_download > 0 && bytes_downloaded >= bytes_to_download));
        let percent = if installed {
            100
        } else if bytes_to_download > 0 {
            ((bytes_downloaded.saturating_mul(100)) / bytes_to_download).min(99) as u32
        } else {
            0
        };
        let status = if installed {
            "installed"
        } else if manifest.is_some() {
            "downloading"
        } else {
            "queued"
        };

        items.push(json!({
            "appId": request.app_id,
            "title": request.title,
            "status": status,
            "percent": percent,
            "bytesDownloaded": bytes_downloaded,
            "bytesToDownload": bytes_to_download,
            "sizeOnDisk": size_on_disk,
            "requestedAt": request.requested_at,
        }));
    }
    // Newest first so a fresh click lands at the top of the tab.
    items.sort_by(|a, b| {
        b.get("requestedAt")
            .and_then(|v| v.as_u64())
            .cmp(&a.get("requestedAt").and_then(|v| v.as_u64()))
    });
    Ok(json!({ "items": items }))
}

/// Forget a finished (or cancelled) install row. Steam keeps the game.
#[tauri::command]
pub fn dismiss_download(app_id: String) -> Result<(), String> {
    let id = digits(&app_id);
    let kept: Vec<InstallRequest> = read_requests()
        .into_iter()
        .filter(|r| r.app_id != id)
        .collect();
    write_requests(&kept);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
"AppState"
{
	"appid"		"4465480"
	"StateFlags"		"1026"
	"BytesDownloaded"		"500"
	"BytesToDownload"		"2000"
	"SizeOnDisk"		"0"
}
"#;

    #[test]
    fn manifest_fields_and_progress_are_read_from_the_acf() {
        let fields = acf_fields(SAMPLE);
        assert_eq!(number(&fields, "StateFlags"), 1026);
        assert_eq!(number(&fields, "BytesToDownload"), 2000);
        let percent = number(&fields, "BytesDownloaded") * 100 / number(&fields, "BytesToDownload");
        assert_eq!(percent, 25);
    }

    #[test]
    fn fully_installed_flag_is_detected() {
        let fields = acf_fields("\"StateFlags\"\t\t\"4\"");
        assert_eq!(number(&fields, "StateFlags") & STATE_FULLY_INSTALLED, 4);
    }
}
