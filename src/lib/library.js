/* Library organisation: favorites, tags, collections and hand-added games.

   All of it is stored in settings.json (the app's single state file), so it
   survives restarts without a second database and without an account. These
   helpers are pure — App.jsx owns the React state and the saving.

   Shape (all optional in settings.json, missing keys normalise to empty):
     favorites:   ["<game id>", …]
     gameTags:    { "<game id>": ["RPG", "co-op"] }
     collections: [{ id, name, gameIds: [] }]
     manualGames: [{ id, name, executable, launchArgs, coverArt, addedAt }]
     firstSeen:   { "<game id>": <epoch ms> }
*/

/** "Recently added" looks back this far. */
export const RECENT_MS = 14 * 24 * 60 * 60 * 1000;

export const SMART_FILTERS = ["Unplayed", "Under 2h", "Recently added"];

/* Backlog states, in the order the plan lists them. */
export const STATUSES = ["Playing", "Finished", "Wishlist", "Dropped"];

/** How many sessions are kept in settings — enough for a year of play. */
export const MAX_SESSIONS = 800;

const stringList = (value) =>
  Array.isArray(value) ? value.filter((entry) => typeof entry === "string" && entry.trim() !== "") : [];

const objectOf = (value) =>
  value && typeof value === "object" && !Array.isArray(value) ? value : {};

/** Coerce whatever settings.json holds into the shape the UI expects. */
export function normalizeLibrary(raw) {
  const src = objectOf(raw);

  const gameTags = {};
  for (const [id, tags] of Object.entries(objectOf(src.gameTags))) {
    const list = stringList(tags);
    if (list.length) gameTags[id] = list;
  }

  const firstSeen = {};
  for (const [id, when] of Object.entries(objectOf(src.firstSeen))) {
    const ms = Number(when);
    if (Number.isFinite(ms) && ms > 0) firstSeen[id] = ms;
  }

  const gameStatus = {};
  for (const [id, entry] of Object.entries(objectOf(src.gameStatus))) {
    const status = typeof entry?.status === "string" && STATUSES.includes(entry.status) ? entry.status : null;
    const rating = Number(entry?.rating);
    const note = typeof entry?.note === "string" ? entry.note.slice(0, 1000) : "";
    if (!status && !note && !(Number.isFinite(rating) && rating > 0)) continue;
    gameStatus[id] = {
      status,
      rating: Number.isFinite(rating) && rating >= 1 && rating <= 5 ? Math.round(rating) : 0,
      note,
      updatedAt: Number(entry?.updatedAt) || 0,
    };
  }

  return {
    favorites: stringList(src.favorites),
    gameStatus,
    playSessions: (Array.isArray(src.playSessions) ? src.playSessions : [])
      .filter((s) => s && typeof s.gameId === "string" && Number.isFinite(Number(s.minutes)))
      .map((s) => ({
        gameId: s.gameId,
        startedAt: Number(s.startedAt) || 0,
        minutes: Math.max(0, Math.round(Number(s.minutes))),
      }))
      .filter((s) => s.minutes > 0 && s.startedAt > 0)
      .slice(-MAX_SESSIONS),
    gameTags,
    collections: (Array.isArray(src.collections) ? src.collections : [])
      .filter((c) => c && typeof c.id === "string" && typeof c.name === "string" && c.name.trim())
      .map((c) => ({ id: c.id, name: c.name.trim(), gameIds: stringList(c.gameIds) })),
    manualGames: (Array.isArray(src.manualGames) ? src.manualGames : [])
      .filter((m) => m && typeof m.id === "string" && typeof m.executable === "string" && m.executable.trim())
      .map((m) => ({
        id: m.id,
        name: String(m.name ?? m.executable).trim() || m.executable,
        executable: m.executable,
        launchArgs: typeof m.launchArgs === "string" ? m.launchArgs : "",
        coverArt: typeof m.coverArt === "string" ? m.coverArt : "",
        addedAt: Number(m.addedAt) || 0,
      })),
    firstSeen,
  };
}

export function newId(prefix) {
  return `${prefix}-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`;
}

/** Folder part of an .exe path, for "open install folder" and folder scans. */
function exeFolder(exe) {
  const cut = Math.max(exe.lastIndexOf("\\"), exe.lastIndexOf("/"));
  return cut > 0 ? exe.slice(0, cut) : "";
}

/**
 * A hand-added game, shaped like a scanned one so the grid, filters, tags and
 * launch path all work without special cases. Its `executable` is what the
 * backend launches from, exactly like scanner results.
 */
export function manualGameToCard(entry) {
  return {
    id: entry.id,
    name: entry.name,
    launcher: "manual",
    // the badge set has no "manual" mark — show it as a plain launcher
    displayLauncher: "other",
    installState: "installed",
    executable: entry.executable,
    installPath: exeFolder(entry.executable),
    launchArgs: entry.launchArgs ?? "",
    coverArt: entry.coverArt ?? "",
    playtimeMin: 0,
    lastPlayedEpoch: 0,
    manual: true,
  };
}

export function allTagsOf(gameTags) {
  return [...new Set(Object.values(gameTags).flat())].sort((a, b) => a.localeCompare(b));
}

/**
 * Chip values that are not launcher names: `collection:<id>` and `tag:<name>`.
 * Returns true when the game belongs to it.
 */
export function matchesGroup(game, key, library) {
  if (key.startsWith("status:")) {
    return library.gameStatus[game.id]?.status === key.slice("status:".length);
  }
  if (key.startsWith("collection:")) {
    const id = key.slice("collection:".length);
    const collection = library.collections.find((c) => c.id === id);
    return !!collection && collection.gameIds.includes(game.id);
  }
  if (key.startsWith("tag:")) {
    const tag = key.slice("tag:".length);
    return (library.gameTags[game.id] ?? []).includes(tag);
  }
  return false;
}

/** Smart filters read the game itself, not the selection. */
export function matchesSmartFilter(game, key, firstSeen, now) {
  const minutes = game.playtimeMin ?? 0;
  switch (key) {
    case "Unplayed":
      return minutes < 1;
    case "Under 2h":
      return minutes > 0 && minutes < 120;
    case "Recently added": {
      const seen = firstSeen[game.id] ?? 0;
      return seen > 0 && now - seen < RECENT_MS;
    }
    default:
      return false;
  }
}

/** Favorites float to the top of every sort, keeping the sort's own order. */
export function pinFavorites(list, favorites) {
  if (!favorites.length) return list;
  const set = new Set(favorites);
  return [...list].sort((a, b) => Number(set.has(b.id)) - Number(set.has(a.id)));
}
