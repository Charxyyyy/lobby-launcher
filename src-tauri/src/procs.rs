/* One `tasklist` run serves every scanner. ten scanners each spawning
   tasklist cost ~1 s apiece and made a scan take 13+ s — with the cache a
   full scan finishes in well under a second and the "running" dots stay
   accurate for 30 s. */

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static CACHE: Mutex<Option<(Instant, HashSet<String>)>> = Mutex::new(None);
const TTL: Duration = Duration::from_secs(30);

fn snapshot() -> Option<HashSet<String>> {
    let mut guard = CACHE.lock().ok()?;

    if let Some((at, set)) = guard.as_ref() {
        if at.elapsed() < TTL {
            return Some(set.clone());
        }
    }

    let mut cmd = std::process::Command::new("tasklist");
    cmd.args(["/FO", "CSV", "/NH"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let out = cmd.output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);

    let mut set = HashSet::new();
    for line in text.lines() {
        // CSV row: "name.exe","pid",...
        if let Some(first) = line.split(',').next() {
            let name = first.trim().trim_matches('"').to_lowercase();
            if !name.is_empty() {
                set.insert(name);
            }
        }
    }

    *guard = Some((Instant::now(), set.clone()));
    Some(set)
}

pub fn is_running(image: &str) -> bool {
    snapshot()
        .map(|s| s.contains(&image.trim().to_lowercase()))
        .unwrap_or(false)
}
