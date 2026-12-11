/* Unified backend bridge.
   In the Tauri window, uses invoke(). In a plain browser (dev preview),
   falls back to a local dev HTTP bridge on :1421 so the preview shows REAL
   scan data from this PC. */

const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function invokeViaTauri(name, args) {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke(name, args);
}

async function invokeViaBridge(name, args) {
  const res = await fetch(`http://localhost:1421/api/${name}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args ?? {}),
  });
  if (!res.ok) throw new Error(`bridge ${name}: ${res.status}`);
  return res.json();
}

function call(name, args) {
  return isTauri ? invokeViaTauri(name, args) : invokeViaBridge(name, args);
}

/* Cover art: in Tauri, `art::C:\path` is served by the asset protocol.
   In the browser preview, rewrite it to the dev bridge's read-only /art route. */
export function coverSrc(coverArt) {
  if (!coverArt) return null;
  if (coverArt.startsWith("art::")) {
    if (isTauri) {
      // Tauri's own convertFileSrc logic: on Windows/WebView2 the asset
      // protocol lives at http://asset.localhost/<encoded path> — the
      // asset://localhost form only works on macOS/Linux thumbnails and
      // silently 404s here (covers fell back to initials because of this).
      const enc = encodeURIComponent(coverArt.slice(5));
      const isWin = typeof navigator !== "undefined" && navigator.userAgent.includes("Windows");
      return isWin ? `http://asset.localhost/${enc}` : `asset://localhost/${enc}`;
    }
    return `http://127.0.0.1:1421/art?path=${encodeURIComponent(coverArt)}`;
  }
  return coverArt;
}

import mwcCover from "../assets/covers/my-winter-car.jpg";
import valorantCover from "../assets/logos/valorant-cover.webp";

/* Known CDN key art for games the scanners can't get covers for locally
   (Epic keeps no local art and its store API is CORS-blocked in the webview).
   My Winter Car (appid 4164420) ships NO artwork on ANY Steam CDN path
   (404 across library_/header/capsule — verified), so its library banner is
   bundled with the app instead. Keys are matched against game.id first.
   Used only when a scan returns no coverArt; the image's onError still
   degrades to the typographic gradient if the URL ever rots. */
export const COVER_FALLBACKS = {
  "epic::Fortnite":
    "https://cdn2.unrealengine.com/en-fn-og-42-10-c1sx-egs-launcher-blade-1200x1600-1200x1600-6e74a083a5cd.jpg",
  "4164420": mwcCover,
  // Riot ships no local box art and exposes no public art API, so the scanner
  // returns no cover for VALORANT — this bundled key art fills the card.
  valorant: valorantCover,
  "riot::VALORANT": valorantCover,
};

/**
 * Cover URL candidates for a Steam game, tried in order by the Cover
 * component's onError chain. The first URL that loads wins; if none do,
 * the typographic gradient fallback is shown.
 *
 * Steam serves library portrait art from its CDN at a few stable paths.
 * We try the canonical library_600x900 first, then the capsule, then the
 * square header, so a missing size at one path still resolves at another.
 */
export function steamCoverUrls(appid) {
  const base = `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}`;
  return [
    `${base}/library_600x900.jpg`,
    `${base}/library_600x900_2x.jpg`,
    `${base}/library_capsule_600x900.jpg`,
    `${base}/library_hero.jpg`,
    `${base}/header.jpg`,
  ];
}

/**
 * Pick the best available cover URL for a Steam game id.
 * Returns a single URL string, or null if nothing is known.
 */
export function steamCoverUrl(appid) {
  if (!appid) return null;
  return `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}/library_600x900.jpg`;
}

/**
 * Derive a human-readable "played X ago" string from a Unix epoch seconds
 * timestamp. Returns null when the timestamp is missing or zero so the
 * caller can fall back to playtime-based wording instead.
 */
export function playedLastFromEpoch(epoch) {
  if (!epoch) return null;
  const secs = Math.max(0, Number(epoch));
  const now = Date.now() / 1000;
  const diff = now - secs;
  if (diff < 0) return "just now";
  const mins = diff / 60;
  if (mins < 1) return "just now";
  if (mins < 60) return `${Math.floor(mins)} minutes ago`;
  const hrs = mins / 60;
  if (hrs < 24) return `${Math.floor(hrs)} hours ago`;
  const days = hrs / 24;
  if (days < 7) return `${Math.floor(days)} days ago`;
  const weeks = days / 7;
  if (weeks < 5) return `${Math.floor(weeks)} weeks ago`;
  const months = days / 30;
  if (months < 12) return `${Math.floor(months)} months ago`;
  return `${Math.floor(months / 12)} years ago`;
}

export const api = {
  isTauri,
  scanGames: (forceLauncher) => call("scan_games", { forceLauncher: forceLauncher ?? null }),
  launchGame: (id) => call("launch_game", { id }),
  // Pass the whole game object when we have it: the backend launches from its
  // `executable` and minimizes Lobby afterwards.
  launchGameWithOptions: (game) =>
    call(
      "launch_game_with_options",
      typeof game === "string"
        ? { gameId: game }
        : { gameId: game?.id, gameData: game }
    ),
  setLaunchOptions: (gameId, launchArgs) => call("set_launch_options", { gameId, launchArgs }),
  /* `image` is a data URL (the file the user picked in Properties). The Rust
     side decodes it and returns the absolute path it was written to. */
  setCustomCover: (gameId, image) => call("set_custom_cover", { gameId, image }),
  clearCustomCover: (gameId) => call("clear_custom_cover", { gameId }),
  hideGame: (gameId) => call("hide_game", { gameId }),
  unhideGame: (gameId) => call("unhide_game", { gameId }),
  // Removes the entry from the library (reversible via Settings) without
  // touching files on disk.
  removeGame: (gameId) => call("uninstall_game", { gameId }),
  // Back-compat alias — prefer removeGame for the "remove entry" action.
  uninstallGame: (gameId) => call("uninstall_game", { gameId }),
  // Attempts a real uninstall (Steam/Epic flow, registered uninstaller, or
  // opens the install folder). Returns { ok, action, message }.
  uninstallGameAction: (gameId, gameData) =>
    call("uninstall_game_action", { gameId, gameData }),
  openFolder: (path) => call("open_folder", { path }),
  openGameFolder: (installPath) => call("open_game_folder", { installPath }),
  pickFolder: () => call("pick_folder"),
  /* Single-file picker: used by "Add a game" to choose the .exe. */
  pickFile: () => call("pick_file"),
  /* Writes a PNG data URL to a path the user picks (Stats → save recap). */
  savePng: (dataUrl, fileName) => call("save_png", { dataUrl, fileName }),
  /* Settings → Emulators: detected emulators, platforms and ROM folders. */
  emulatorStatus: () => call("emulator_status", {}),
  getSettings: () => call("get_settings", {}),
  saveSettings: (settings) => call("save_settings", { settings }),
  /* ---- library integrations (store sync) ---- */
  steamSyncLibrary: () => call("steam_sync_library", {}),
  steamGetIntegrations: () => call("steam_get_integrations", {}),
  steamInstall: (appId) => call("steam_install", { appId }),
  /* Hand the install to Steam AND remember it, so the Downloads tab can
     follow the real progress from Steam's appmanifest. */
  steamRequestInstall: (appId, title) => call("steam_request_install", { appId, title }),
  getDownloads: () => call("get_downloads", {}),
  dismissDownload: (appId) => call("dismiss_download", { appId }),
  /* Last-resort cover art lookup, done in Rust because Steam's store JSON
     has no CORS headers for the webview. Cached on disk per title. */
  resolveCover: (title, appId) => call("resolve_cover", { title, appId: appId ?? null }),
  /* Console games are looked up on libretro's thumbnail server instead — also
     in Rust, since its directory index has no CORS headers. Resolves to the
     art URL, or null when the database has no match for the title. */
  resolveRomCover: async (title, platform) => {
    const res = await call("resolve_rom_cover", { title, platform: platform ?? null });
    if (typeof res === "string") return res;
    return res?.ok ? res.url : null;
  },
  steamDisconnect: () => call("steam_disconnect", {}),
};
