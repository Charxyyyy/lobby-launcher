//! Dev-only bridge (never ships in the app): tiny HTTP server on 127.0.0.1:1421
//! exposing the same operations as the Tauri commands so the browser-based
//! preview can show REAL scan data from this PC. Run: cargo run --example devbridge

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

use serde_json::{json, Value};

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

fn parse_query(qs: &str) -> HashMap<String, String> {
    qs.split('&')
        .filter(|s| !s.is_empty())
        .filter_map(|pair| {
            let mut it = pair.splitn(2, '=');
            let k = percent_decode(it.next()?);
            let v = percent_decode(it.next().unwrap_or(""));
            Some((k, v))
        })
        .collect()
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

fn read_body_json(head_and_body: &str) -> Option<Value> {
    let (_, body) = head_and_body.split_once("\r\n\r\n")?;
    serde_json::from_str(body).ok()
}

fn json_response(v: Value) -> (String, String, Vec<u8>) {
    (
        "200 OK".into(),
        "application/json".into(),
        serde_json::to_vec(&v).unwrap_or_default(),
    )
}

fn handle(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let mut buf = vec![0u8; 65536];
    let n = stream.read(&mut buf).unwrap_or(0);
    let text = String::from_utf8_lossy(&buf[..n]).to_string();
    let head = text.split("\r\n\r\n").next().unwrap_or("").to_string();
    let Some(req_line) = head.split("\r\n").next() else { return };
    let mut it = req_line.split_whitespace();
    let method = it.next().unwrap_or("");
    let path_qs = it.next().unwrap_or("");
    let (path, qs) = match path_qs.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (path_qs.to_string(), String::new()),
    };

    // CORS for the dev preview origin
    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: content-type\r\n";

    let (status, ctype, body) = if method == "OPTIONS" {
        ("204 No Content".to_string(), "text/plain".into(), Vec::new())
    } else if path == "/art" {
        serve_art(&parse_query(&qs))
    } else if let Some(route) = path.strip_prefix("/api/") {
        serve_api(route, &text)
    } else {
        ("404 Not Found".into(), "text/plain".into(), b"not found".to_vec())
    };

    let resp = format!(
        "HTTP/1.1 {}\r\n{}Content-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        cors,
        ctype,
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
}

fn serve_art(q: &HashMap<String, String>) -> (String, String, Vec<u8>) {
    let Some(p) = q.get("path").map(|s| s.trim_start_matches("art::")) else {
        return ("400 Bad Request".into(), "text/plain".into(), b"missing path".to_vec());
    };
    // read-only allowlist: steam librarycache, the Lobby appdata dir (art
    // cache), and box art inside a ROM folder the user picked
    let path = Path::new(p);
    let in_rom_folder = lobby::scanners::emulators::rom_folders()
        .iter()
        .any(|root| path.starts_with(root));
    let ok = p.contains("\\appcache\\librarycache\\")
        || p.contains("\\steamapps\\librarycache\\")
        || p.contains("\\AppData\\Roaming\\Lobby\\")
        || in_rom_folder;
    if !ok || !path.is_file() {
        return ("404 Not Found".into(), "text/plain".into(), b"art not found".to_vec());
    }
    match fs::read(p) {
        Ok(data) => ("200 OK".into(), content_type(Path::new(p)).into(), data),
        Err(e) => ("500 Internal Server Error".into(), "text/plain".into(), format!("read error: {}", e).into_bytes()),
    }
}

fn serve_api(route: &str, text: &str) -> (String, String, Vec<u8>) {
    match route {
        "scan_games" => {
            let force = read_body_json(text)
                .and_then(|v| v.get("forceLauncher").and_then(|x| x.as_str()).map(|s| s.to_string()));
            let lib = lobby::scanners::run_scan(force.as_deref());
            json_response(serde_json::to_value(&lib).unwrap_or(Value::Null))
        }
        "launch_game" => match read_body_json(text) {
            Some(v) if v.get("id").and_then(|x| x.as_str()).is_some() => {
                match lobby::scanners::launch_by_id(v["id"].as_str().unwrap()) {
                    Ok(()) => json_response(json!({ "ok": true })),
                    Err(e) => json_response(json!({ "ok": false, "error": e })),
                }
            }
            _ => json_response(json!({ "ok": false, "error": "bad body" })),
        },
        "open_folder" => match read_body_json(text).and_then(|v| v.get("path").and_then(|x| x.as_str()).map(|s| s.to_string())) {
            Some(p) => {
                let res = lobby::util::open_folder(&p);
                json_response(if res.is_ok() { json!({ "ok": true }) } else { json!({ "ok": false }) })
            }
            None => json_response(json!({ "ok": false, "error": "bad body" })),
        },
        // Library actions, so the browser preview can exercise the same code
        // paths the desktop app calls (hide/remove + custom covers).
        "hide_game" | "unhide_game" | "uninstall_game" => {
            let Some(id) = read_body_json(text)
                .and_then(|v| v.get("gameId").or_else(|| v.get("id")).and_then(|x| x.as_str()).map(|s| s.to_string()))
            else {
                return json_response(json!({ "ok": false, "error": "bad body" }));
            };
            match route {
                "hide_game" => lobby::db::hide_game(&id),
                "unhide_game" => lobby::db::unhide_game(&id),
                _ => lobby::db::uninstall_game(&id),
            }
            json_response(json!({ "ok": true, "hidden": lobby::db::hidden_games().contains(&id) }))
        }
        "set_custom_cover" => {
            let body = read_body_json(text).unwrap_or(json!({}));
            let game_id = body.get("gameId").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let image = body.get("image").and_then(|x| x.as_str()).unwrap_or("").to_string();
            match lobby::commands::set_custom_cover(game_id, image) {
                Ok(path) => json_response(json!({ "ok": true, "path": path })),
                Err(e) => json_response(json!({ "ok": false, "error": e })),
            }
        }
        "clear_custom_cover" => {
            let game_id = read_body_json(text)
                .and_then(|v| v.get("gameId").and_then(|x| x.as_str()).map(|s| s.to_string()))
                .unwrap_or_default();
            match lobby::commands::clear_custom_cover(game_id) {
                Ok(()) => json_response(json!({ "ok": true })),
                Err(e) => json_response(json!({ "ok": false, "error": e })),
            }
        }
        "list_custom_covers" => {
            let dir = lobby::util::app_image_dir(&lobby::util::app_dir());
            json_response(json!({ "covers": lobby::scanners::list_custom_covers(&dir) }))
        }
        // Same file the scanners read (app_dir), so the preview shows exactly
        // what a scan would see — a save followed by a rescan behaves like the
        // real app instead of reading a second copy.
        "get_settings" => {
            let p = lobby::util::app_dir().join("settings.json");
            let v = fs::read_to_string(p)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .unwrap_or(json!({ "theme": "void-purple" }));
            json_response(v)
        }
        "save_settings" => {
            if let Some(v) = read_body_json(text) {
                let dir = lobby::util::app_dir();
                let _ = fs::create_dir_all(&dir);
                let _ = fs::write(
                    dir.join("settings.json"),
                    serde_json::to_string_pretty(v.get("settings").unwrap_or(&Value::Null)).unwrap_or_default(),
                );
            }
            json_response(json!({ "ok": true }))
        }
        // The native folder dialog cannot open in a browser, so the preview
        // takes the folder from LOBBY_DEV_PICK_FOLDER.
        "pick_folder" => json_response(json!(
            std::env::var("LOBBY_DEV_PICK_FOLDER").unwrap_or_default()
        )),
        // Settings → Emulators leans on this in the browser preview, and the
        // Play button goes through the same launch path the app uses.
        "emulator_status" => json_response(lobby::scanners::emulators::status_json()),
        // Box art for ROM cards, looked up on libretro's thumbnail server.
        "resolve_rom_cover" => {
            let body = read_body_json(text).unwrap_or(json!({}));
            let title = body.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let platform = body.get("platform").and_then(|v| v.as_str());
            match lobby::rom_covers::resolve_rom_cover_blocking(
                title.to_string(),
                platform.map(str::to_string),
            ) {
                Ok(url) => json_response(json!({ "ok": true, "url": url })),
                Err(e) => json_response(json!({ "ok": false, "error": e })),
            }
        }
        "launch_game_with_options" => {
            let body = read_body_json(text).unwrap_or(json!({}));
            let game = body.get("gameData").cloned().unwrap_or(json!({}));
            let game_id = body
                .get("gameId")
                .and_then(|x| x.as_str())
                .or_else(|| game.get("id").and_then(|x| x.as_str()))
                .unwrap_or("")
                .to_string();
            let exe = game
                .get("executable")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if exe.is_empty() {
                return json_response(json!({ "success": false, "error": "no executable" }));
            }
            let user_args: Vec<String> = game
                .get("launchArgs")
                .and_then(|x| x.as_str())
                .map(|raw| raw.split_whitespace().map(|s| s.to_string()).collect())
                .unwrap_or_default();
            // Same merge as the real launch path: preset flags, then the
            // user's own options — never instead of them.
            let args = match lobby::scanners::emulators::launch_args_for(
                &exe,
                game.get("romPath").and_then(|x| x.as_str()),
                game.get("platform").and_then(|x| x.as_str()),
                user_args,
            ) {
                Ok(args) => args,
                Err(e) => return json_response(json!({ "success": false, "error": e })),
            };
            let cwd = Path::new(&exe)
                .parent()
                .filter(|p| p.is_dir())
                .map(|p| p.to_path_buf());
            match lobby::util::launch_game(&exe, &args, cwd, &[]) {
                Some(pid) => json_response(json!({
                    "success": true,
                    "gameId": game_id,
                    "pid": pid,
                    "executable": exe,
                    "args": args,
                })),
                None => json_response(json!({ "success": false, "error": "launch failed" })),
            }
        }
        other => json_response(json!({ "ok": false, "error": format!("unknown route {}", other) })),
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:1421").expect("bind 127.0.0.1:1421");
    eprintln!("devbridge listening on http://127.0.0.1:1421");
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s));
        }
    }
}
