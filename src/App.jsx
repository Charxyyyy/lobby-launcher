import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import Sidebar from "./components/Sidebar.jsx";
import TopBar from "./components/TopBar.jsx";
import Hero from "./components/Hero.jsx";
import { SearchInput, FilterChips, SortSelect, SizeSlider, ScanButton } from "./components/Toolbar.jsx";
import { GameGrid, SkeletonGrid, EmptyState } from "./components/GameGrid.jsx";
import ContextMenu from "./components/ContextMenu.jsx";
import GameProperties from "./components/GameProperties.jsx";
import ConfirmDialog from "./components/ConfirmDialog.jsx";
import ManualFallback from "./components/ManualFallback.jsx";
import QuickLaunch from "./components/QuickLaunch.jsx";
import ManualGameDialog from "./components/ManualGameDialog.jsx";
import GameOrganizer from "./components/GameOrganizer.jsx";
import GameStatusDialog from "./components/GameStatusDialog.jsx";
import StatsPage from "./components/StatsPage.jsx";
import EmulatorsPage from "./components/EmulatorsPage.jsx";
import { RecentPage, DownloadsPage, SettingsPage } from "./pages/Secondary.jsx";
import { Gamepad2, RefreshCw, Plus } from "lucide-react";
import {
  MAX_SESSIONS,
  STATUSES,
  allTagsOf,
  manualGameToCard,
  matchesGroup,
  matchesSmartFilter,
  normalizeLibrary,
  pinFavorites,
} from "./lib/library.js";

const EVERY_LAUNCHER = ["steam", "epic", "ea", "gog", "battle", "ubisoft", "rockstar", "wargaming", "xbox", "riot"];
const DEMO_PER_LAUNCHER = {
  steam: { id: "demo-steam-cs2", name: "Counter-Strike 2", launcher: "steam", playedLast: "2 weeks ago", playtimeMin: 60, lastPlayedEpoch: 0, coverArt: "https://cdn.cloudflare.steamstatic.com/steam/apps/730/library_600x900.jpg" },
  epic: { id: "demo-epic-fn", name: "Fortnite", launcher: "epic", playedLast: "1 week ago", playtimeMin: 120, lastPlayedEpoch: 0, coverArt: "" },
  ea: { id: "demo-ea-apex", name: "Apex Legends", launcher: "ea", playedLast: "yesterday", playtimeMin: 300, lastPlayedEpoch: 0, coverArt: "" },
  gog: { id: "demo-gog-tnil", name: "Terra Nil", launcher: "gog", playedLast: "2 days ago", playtimeMin: 180, lastPlayedEpoch: 0, coverArt: "" },
  battle: { id: "demo-battle-wow", name: "World of Warcraft", launcher: "battle", playedLast: "3 weeks ago", playtimeMin: 240, lastPlayedEpoch: 0, coverArt: "" },
  ubisoft: { id: "demo-ubisoft-fc6", name: "Far Cry 6", launcher: "ubisoft", playedLast: "5 days ago", playtimeMin: 120, lastPlayedEpoch: 0, coverArt: "" },
  rockstar: { id: "demo-rockstar-gta", name: "Grand Theft Auto V", launcher: "rockstar", playedLast: "yesterday", playtimeMin: 300, lastPlayedEpoch: 0, coverArt: "" },
  wargaming: { id: "demo-wargaming-wot", name: "World of Tanks", launcher: "wargaming", playedLast: "2 weeks ago", playtimeMin: 240, lastPlayedEpoch: 0, coverArt: "" },
  xbox: { id: "demo-xbox-halo", name: "Halo Infinite", launcher: "xbox", playedLast: "4 hours ago", playtimeMin: 180, lastPlayedEpoch: 0, coverArt: "" },
  riot: { id: "demo-riot-valo", name: "VALORANT", launcher: "riot", playedLast: "today", playtimeMin: 90, lastPlayedEpoch: 0, coverArt: "" },
};
import { api } from "./lib/api.js";
import { applyTheme, isDarkTheme, resolveThemeId, migrateAccent } from "./lib/themes.js";
import { playedLastFromEpoch } from "./lib/api.js";

const TITLES = { library: "Library", recent: "Recent", downloads: "Downloads", emulators: "Emulators", stats: "Stats", settings: "Settings" };
const REAL_LAUNCHERS = ["steam", "epic", "ea", "gog", "battle", "ubisoft", "rockstar", "wargaming", "xbox", "riot"]; // launchers with a real scanner

export default function App() {
  const [section, setSection] = useState("library");
  const [collapsed, setCollapsed] = useState(false);

  // data
  const [realGames, setRealGames] = useState([]);
  const [scanStatus, setScanStatus] = useState({}); // launcher -> { status, path, count, error }
  const [showDemo, setShowDemo] = useState(true);
  const [scanning, setScanning] = useState(true);
  const [lastScan, setLastScan] = useState(null);

  // settings
  const [settings, setSettings] = useState({ theme: "void", accent: "#C6F24E", minimizeToTray: true });
  // gate the first paint on the stored settings so a light theme never renders
  // a frame of the default dark one
  const [settingsReady, setSettingsReady] = useState(false);
  // per-game user options: { [gameId]: { launchArgs, customCover } }
  const [gameOptions, setGameOptions] = useState({});
  // minutes Lobby banked itself (Epic has no local playtime store)
  const [trackedPlaytime, setTrackedPlaytime] = useState({});

  const [hidden, setHidden] = useState(new Set());

  // Library organisation — favorites, tags, collections and hand-added games.
  // Persisted in settings.json with the rest of the app state, so it survives
  // a restart without an account or a second database.
  const [library, setLibrary] = useState(() => normalizeLibrary({}));
  const libraryRef = useRef(library);
  const settingsRef = useRef(settings);
  const [quickOpen, setQuickOpen] = useState(false);
  const [manualOpen, setManualOpen] = useState(false);
  const [organizeFor, setOrganizeFor] = useState(null);
  const [statusFor, setStatusFor] = useState(null);
  // what the launcher currently reports as downloading, keyed by Steam app id
  const [downloads, setDownloads] = useState([]);
  const trackedRef = useRef(trackedPlaytime);

  useEffect(() => {
    trackedRef.current = trackedPlaytime;
  }, [trackedPlaytime]);

  const [query, setQuery] = useState("");
  const [chips, setChips] = useState(new Set()); // empty set == "All"
  const [sort, setSort] = useState("name");
  const [cardSize, setCardSize] = useState(196);

  // store-library integrations (owned-but-uninstalled games, Steam first)
  const [integrations, setIntegrations] = useState({ games: [], connected: false });

  const [toast, setToast] = useState(null);
  const toastTimer = useRef(null);
  const [launchingId, setLaunchingId] = useState(null); // game whose launch is in flight
  const [menu, setMenu] = useState(null);
  const [propsFor, setPropsFor] = useState(null); // game being edited in the properties dialog
  const [uninstallFor, setUninstallFor] = useState(null); // game whose uninstall prompt is open
  const [removeFor, setRemoveFor] = useState(null); // game awaiting "remove from library" confirmation
  const [manualFor, setManualFor] = useState(null); // launcher asking for its install folder
  const dismissedRef = useRef(new Set()); // launchers whose manual prompt was skipped
  const trayRef = useRef(false);
  const [scanLog, setScanLog] = useState("");

  const showToast = useCallback((msg) => {
    setToast(msg);
    // one timer at a time, so a newer message is never cleared early by an
    // older toast's timeout
    if (toastTimer.current) clearTimeout(toastTimer.current);
    toastTimer.current = setTimeout(() => setToast(null), 2600);
  }, []);

  useEffect(() => () => clearTimeout(toastTimer.current), []);

  const games = useMemo(() => {
    const normalized = realGames.map((g) => {
      const ov = gameOptions[g.id];
      // Epic/EA keep playtime server-side only, so add the minutes Lobby
      // tracked itself. Steam's localconfig already counts those sessions.
      const own = g.launcher === "steam" ? 0 : trackedPlaytime[g.id] ?? 0;
      return {
        ...g,
        playedLast: g.playedLast ?? playedLastFromEpoch(g.lastPlayedEpoch),
        coverArt: ov?.customCover ? `art::${ov.customCover}` : g.coverArt,
        launchArgs: ov?.launchArgs ?? "",
        playtimeMin: (g.playtimeMin ?? 0) + own,
      };
    });
    // One demo title per launcher so every section can show something;
    // skip any launcher that already has a real game installed.
    const installedLaunchers = new Set(normalized.filter((g) => REAL_LAUNCHERS.includes(g.launcher)).map((g) => g.launcher));
    const installedSteamIds = new Set(normalized.filter((g) => g.launcher === "steam").map((g) => String(g.id)));
    const importOwned = settings.integrations?.steam?.importUninstalled !== false;
    // Show owned-but-not-installed store games as their own
    // cards. Anything the local scanner already finds is skipped — the scan
    // result is richer (paths, local artwork). Failed syncs keep the last
    // known list on disk, so this keeps rendering even offline.
    const storeGames = importOwned
      ? (integrations.games ?? [])
          .filter((e) => !installedSteamIds.has(String(e.sourceGameId)))
          .map((e) => ({
            id: String(e.sourceGameId),
            name: e.title,
            launcher: e.source ?? "steam",
            installState: e.installState ?? "not-installed",
            playedLast: playedLastFromEpoch(e.lastPlayedEpoch),
            playtimeMin: Math.round((e.playtimeMin ?? 0) / 60),
            lastPlayedEpoch: e.lastPlayedEpoch ?? 0,
          }))
      : [];
    // Hand-added games sit on the shelf next to scanned ones.
    const manual = library.manualGames.map((entry) => manualGameToCard(entry));
    return [...manual, ...normalized, ...storeGames];
  }, [
    realGames,
    showDemo,
    gameOptions,
    trackedPlaytime,
    integrations,
    settings.integrations,
    library.manualGames,
  ]);

  // ---- library integrations: load once, refresh after a sync from settings ----
  const refreshIntegrations = useCallback(async () => {
    if (!api.isTauri) return;
    try {
      const res = await api.steamGetIntegrations();
      setIntegrations((prev) => ({
        ...prev,
        games: res.games ?? [],
        connected: !!res.connected,
        lastSyncedAt: res.lastSyncedAt ?? null,
      }));
    } catch {
      /* unconnected is a normal state, not an error */
    }
  }, []);

  useEffect(() => {
    refreshIntegrations();
  }, [refreshIntegrations]);

  /* Download state comes from the same Steam manifests the Downloads tab
     reads; polled slowly because it only decorates cards. */
  useEffect(() => {
    let alive = true;
    const load = async () => {
      try {
        const res = await api.getDownloads();
        if (alive) setDownloads(res?.items ?? []);
      } catch {
        /* no Steam, no downloads — not an error worth showing */
      }
    };
    load();
    const timer = setInterval(load, 20000);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, []);

  const downloadById = useMemo(() => {
    const map = {};
    for (const item of downloads) {
      if (!item?.appId) continue;
      if (item.status === "installed" || item.status === "completed") continue;
      map[String(item.appId)] = item;
    }
    return map;
  }, [downloads]);

  const storeGamesCount = (integrations.games ?? []).length;

  // ---- settings: load, apply theme live, persist ----
  useEffect(() => {
    let cancelled = false;
    api
      .getSettings()
      .then((s) => {
        if (cancelled || !s) return;
        // legacy ids ("void-purple" / "midnight-blue") are migrated here so
        // every consumer can compare against the current preset ids directly
        // accent: a settings.json still holding an old shipped default moves
        // to the brand lime, a custom accent is kept as-is
        const loaded = { ...s, theme: resolveThemeId(s.theme), accent: migrateAccent(s.accent) };
        // every later save starts from this object, so the library keys that
        // arrived with it (favorites, status, sessions) can't be dropped by a
        // settings-only write
        settingsRef.current = loaded;
        setSettings((prev) => ({ ...prev, ...loaded }));
        const storedLibrary = normalizeLibrary(s);
        libraryRef.current = storedLibrary;
        setLibrary(storedLibrary);
        if (s.gameOptions && typeof s.gameOptions === "object") setGameOptions(s.gameOptions);
        if (s.trackedPlaytime && typeof s.trackedPlaytime === "object") setTrackedPlaytime(s.trackedPlaytime);
        if (typeof s.showDemo === "boolean") setShowDemo(s.showDemo);
      })
      .catch(() => {
        /* preview without the desktop bridge keeps the default theme */
      })
      .finally(() => {
        if (!cancelled) setSettingsReady(true);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    applyTheme(settings.theme, settings.accent);
  }, [settings.theme, settings.accent]);

  /* Returns the save promise: a scan reads settings.json from disk, so any
     caller that rescans after a change must wait for the write to land or it
     scans the previous state. */
  const updateSettings = useCallback((patch) => {
    const next = { ...settingsRef.current, ...patch };
    settingsRef.current = next;
    setSettings(next);
    return api.saveSettings(next);
  }, []);

  /* Library writes always start from the latest settings object, so a theme
     change and a favorite can't overwrite one another. */
  const persistLibrary = useCallback((next) => {
    libraryRef.current = next;
    setLibrary(next);
    const merged = {
      ...settingsRef.current,
      favorites: next.favorites,
      gameStatus: next.gameStatus,
      playSessions: next.playSessions,
      gameTags: next.gameTags,
      collections: next.collections,
      manualGames: next.manualGames,
      firstSeen: next.firstSeen,
    };
    settingsRef.current = merged;
    // keep the settings state (and everything rendered from it, e.g. the
    // Settings page) in step with what was just written, library keys included
    setSettings(merged);
    api.saveSettings(merged).catch(() => {});
  }, []);

  const updateLibrary = useCallback(
    (updater) => {
      const next = updater(libraryRef.current);
      if (next && next !== libraryRef.current) persistLibrary(next);
      return next;
    },
    [persistLibrary]
  );

  // ---- per-game options (launch args, custom cover), deep-patched in settings.json ----
  const updateGameOptions = useCallback(
    (gameId, patch) => {
      setGameOptions((prev) => {
        const next = { ...prev, [gameId]: { ...(prev[gameId] ?? {}), ...patch } };
        api.saveSettings({ ...settingsRef.current, gameOptions: next });
        return next;
      });
    },
    []
  );

  // ---- live playtime updates from the session tracker (Epic etc.) ----
  useEffect(() => {
    if (!api.isTauri) return;
    let unlisten = null;
    let disposed = false;
    (async () => {
      try {
        const { listen } = await import("@tauri-apps/api/event");
        const fn = await listen("playtime-updated", (e) => {
          const { gameId, minutes } = e.payload ?? {};
          if (gameId && typeof minutes === "number") {
            setTrackedPlaytime((p) => ({ ...p, [gameId]: minutes }));
            showToast(`Playtime saved (${Math.floor(minutes / 60)}h ${minutes % 60}m total)`);
            // Keep the increment as a session so Stats has a real timeline
            // instead of one running total.
            const delta = Math.round(minutes - (trackedRef.current[gameId] ?? 0));
            if (delta > 0) {
              updateLibrary((prev) => ({
                ...prev,
                playSessions: [
                  ...prev.playSessions,
                  { gameId, startedAt: Date.now(), minutes: delta },
                ].slice(-MAX_SESSIONS),
              }));
            }
          }
        });
        if (disposed) fn();
        else unlisten = fn;
      } catch (err) {
        console.error(err);
      }
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [showToast]);

  // ---- scan ----
  const runScan = useCallback(
    async (forceLauncher) => {
      setScanning(true);
      try {
        const res = await api.scanGames(forceLauncher);
        setRealGames(res.games ?? []);
        const map = {};
        (res.statuses ?? []).forEach((s) => (map[s.launcher] = s));
        setScanStatus(map);
        setScanLog(res.log ?? "");
        setLastScan(new Date());

        // Remember when each game first appeared: "Recently added" means new
        // to Lobby, not recently installed on disk.
        const known = libraryRef.current.firstSeen;
        const fresh = {};
        for (const g of res.games ?? []) {
          if (!known[g.id]) fresh[g.id] = Date.now();
        }
        if (Object.keys(fresh).length) {
          updateLibrary((prev) => ({ ...prev, firstSeen: { ...prev.firstSeen, ...fresh } }));
        }
        const missing = ["steam", "epic"].find(
          (l) => map[l] && !map[l].installed && !map[l].error.includes("disabled") && !dismissedRef.current.has(l)
        );
        if (missing) setManualFor(missing);
      } catch (err) {
        console.error(err);
        showToast("Scan failed — see console");
      } finally {
        setScanning(false);
      }
    },
    [showToast]
  );

  useEffect(() => {
    runScan();
  }, [runScan]);

  // ---- filtering ----
  const visibleGames = useMemo(() => {
    const favoriteIds = new Set(library.favorites);
    const now = Date.now();
    // g.hidden covers games removed ("Delete") in a previous session —
    // the flag is persisted in the library cache and re-merged on rescan.
    let list = games.filter((g) => !hidden.has(g.id) && !g.hidden);
    if (query.trim()) list = list.filter((g) => g.name.toLowerCase().includes(query.trim().toLowerCase()));
    if (chips.size) {
      list = list.filter((g) =>
        [...chips].some((c) => {
          // collections and tags are user shelves, not launchers
          if (c.startsWith("collection:") || c.startsWith("tag:") || c.startsWith("status:"))
            return matchesGroup(g, c, library);
          if (matchesSmartFilter(g, c, library.firstSeen, now)) return true;
          if (c === "Favorites") return favoriteIds.has(g.id);
          if (c === "Recent") return g.lastPlayedEpoch != null;
          if (c === "Emulators") return g.launcher === "emulator";
          if (c === "Installed") return g.installState !== "not-installed";
          if (c === "Not installed") return g.installState === "not-installed";
          const lc = c.toLowerCase();
          return g.launcher === lc || g.displayLauncher === lc;
        })
      );
    }
    const s = list.map((g) => ({
      ...g,
      favorite: favoriteIds.has(g.id),
      statusInfo: library.gameStatus[g.id] ?? null,
      download: downloadById[g.id] ?? null,
    }));
    if (sort === "name") s.sort((a, b) => a.name.localeCompare(b.name));
    if (sort === "lastPlayed") s.sort((a, b) => (b.lastPlayedEpoch ?? -1) - (a.lastPlayedEpoch ?? -1));
    if (sort === "playtime") s.sort((a, b) => (b.playtimeMin ?? 0) - (a.playtimeMin ?? 0));
    return pinFavorites(s, library.favorites);
  }, [games, hidden, query, chips, sort, library, downloadById]);

  // most recently played game, for the "Continue playing" banner
  const heroGame = useMemo(
    () =>
      games
        .filter((g) => !hidden.has(g.id) && g.lastPlayedEpoch > 0)
        .sort((a, b) => b.lastPlayedEpoch - a.lastPlayedEpoch)[0],
    [games, hidden]
  );

  /* Collection and tag chips live after the built-in filters. */
  const chipExtras = useMemo(() => {
    const collections = library.collections.map((c) => ({
      key: `collection:${c.id}`,
      label: c.name,
      kind: "collection",
    }));
    const tags = allTagsOf(library.gameTags).map((tag) => ({ key: `tag:${tag}`, label: tag, kind: "tag" }));
    // backlog statuses only appear once something is in them
    const statuses = STATUSES.filter((status) =>
      Object.values(library.gameStatus).some((entry) => entry.status === status)
    ).map((status) => ({ key: `status:${status}`, label: status, kind: "status" }));
    return [...statuses, ...collections, ...tags];
  }, [library.collections, library.gameTags, library.gameStatus]);

  const toggleChip = useCallback((f) => {
    if (f === "All") {
      setChips(new Set());
      return;
    }
    setChips((prev) => {
      const next = new Set(prev);
      next.has(f) ? next.delete(f) : next.add(f);
      return next;
    });
  }, []);

  const menuActions = {
    play: async (g) => {
      // ignore a second click while the first launch is still in flight
      if (launchingId === g.id) return;
      // Owned but not installed: the "play" action becomes the official
      // store action — hand it to Steam via steam://install and never
      // pretend we can launch something that isn't on disk.
      if (g.installState === "not-installed") {
        try {
          await api.steamRequestInstall(g.id, g.name);
          showToast(`${g.name} added to Downloads — Steam is installing it`);
        } catch (err) {
          console.error(err);
          showToast(`Couldn't reach Steam for ${g.name}`);
        }
        return;
      }
      setLaunchingId(g.id);
      try {
        const launched = await api.launchGameWithOptions(g);
        // mark the card as played right away (backend persists it too)
        setRealGames((prev) =>
          prev.map((x) => (x.id === g.id ? { ...x, lastPlayedEpoch: Math.floor(Date.now() / 1000) } : x))
        );
        // Minimize to tray while the game runs, so Lobby isn't sitting in
        // front of the game and so the session tracker keeps working.
        const tray = settings.minimizeToTray ?? true;
        if (tray && launched) {
          await minimizeToTray();
          showToast(`${g.name} launched — Lobby is in the tray`);
        }
      } catch (err) {
        console.error(err);
        showToast(`Couldn't launch ${g.name}`);
      } finally {
        setLaunchingId(null);
      }
    },
    favorite: (g) =>
      updateLibrary((prev) => {
        const has = prev.favorites.includes(g.id);
        return {
          ...prev,
          favorites: has
            ? prev.favorites.filter((id) => id !== g.id)
            : [...prev.favorites, g.id],
        };
      }),
    organize: (g) => setOrganizeFor(g),
    status: (g) => setStatusFor(g),
    openFolder: async (g) => {
      try {
        await api.openGameFolder(g.installPath ?? "");
      } catch (err) {
        console.error(err);
        showToast("No install folder known for this game");
      }
    },
    changeCover: (g) => setPropsFor(g),
    properties: (g) => setPropsFor(g),
    // Uninstall hands the game off to its launcher/registered uninstaller
    // (Lobby never deletes files itself). Hide keeps files and just removes
    // the card from the shelf.
    uninstall: (g) => setUninstallFor(g),
    delete: (g) => setUninstallFor(g),
    hide: async (g) => {
      try {
        await api.hideGame(g.id);
      } catch (err) {
        console.error(err);
      }
      setHidden((p) => new Set([...p, g.id]));
      showToast(`${g.name} hidden — restore it in Settings`);
    },
    removeFromLibrary: (g) => setRemoveFor(g),
  };

  const restoreGame = useCallback(
    async (g) => {
      try {
        await api.unhideGame(g.id);
      } catch (err) {
        console.error(err);
      }
      setHidden((p) => {
        const next = new Set(p);
        next.delete(g.id);
        return next;
      });
      setRealGames((prev) => prev.map((x) => (x.id === g.id ? { ...x, hidden: false } : x)));
      showToast(`${g.name} restored`);
    },
    [showToast]
  );

  // Hide Lobby to the tray. The tray icon itself (restore / quit) lives in
  // the Rust side (src-tauri/src/main.rs).
  const minimizeToTray = useCallback(async () => {
    if (!api.isTauri) { showToast("Minimize to tray isn't wired in the preview"); return; }
    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().hide();
      trayRef.current = true;
    } catch (err) {
      console.error(err);
      showToast("Couldn't minimize to tray");
    }
  }, [showToast]);

  // "/" or Ctrl+F focuses the library search (the box shows the Ctrl+F hint)
  useEffect(() => {
    const focusSearch = () => {
      const el = document.getElementById("library-search") ?? document.querySelector("input");
      if (!el) return;
      el.focus();
      el.select?.();
    };
    const onKey = (e) => {
      // Quick launch: Ctrl+Space from anywhere in the window, toggling closed.
      if ((e.ctrlKey || e.metaKey) && e.code === "Space") {
        e.preventDefault();
        setQuickOpen((open) => !open);
        return;
      }
      const typing = ["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement?.tagName);
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        focusSearch();
      } else if (e.key === "/" && !typing) {
        e.preventDefault();
        focusSearch();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  /* "launchers" counts every source that reported installed — including the
     emulator shelf, which is not a store but is still something the scan
     found on this PC. */
  const scanSummary = useMemo(() => {
    const found = Object.values(scanStatus).filter(
      (s) => s?.installed && !String(s.error ?? "").includes("disabled")
    ).length;
    return { count: realGames.length, found };
  }, [scanStatus, realGames.length]);

  // boot gate: stored settings are local and fast, so this is a single frame
  if (!settingsReady) {
    return <div className="h-full" style={{ background: "var(--bg-0)" }} aria-busy="true" />;
  }

  return (
    <div className="flex h-full">
      <div id="wallpaper" />
      <Sidebar
        section={section}
        onNav={setSection}
        collapsed={collapsed}
        onCollapse={() => setCollapsed((c) => !c)}
        scanning={scanning}
        scanLabel={scanning ? "Scanning…" : null}
        lastScan={lastScan}
        scanSummary={scanSummary}
        dark={isDarkTheme(settings.theme)}
      />
      <main className="flex h-full min-w-0 flex-1 flex-col">
        <TopBar
          title={TITLES[section]}
          right={
            section === "library" ? (
              <>
                <SearchInput value={query} onChange={setQuery} placeholder="Search your library…" />
                <ScanButton scanning={scanning} onClick={() => runScan()} />
              </>
            ) : null
          }
        />
        <div key={section} className="anim-fade-in min-h-0 flex-1 overflow-y-auto px-6 py-5">
          {section === "library" && (
            <>
              <Hero
                game={heroGame}
                onPlay={(g) => menuActions.play(g)}
                dark={isDarkTheme(settings.theme)}
                launching={!!heroGame && launchingId === heroGame.id}
              />
              <div className="mb-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-3">
                <FilterChips activeSet={chips} onToggle={toggleChip} extras={chipExtras} />
                <div className="flex items-center gap-2">
                  <button
                    className="btn-ghost"
                    onClick={() => setManualOpen(true)}
                    title="Add any .exe to your library"
                  >
                    <Plus size={13} /> Add .exe
                  </button>
                  <SortSelect value={sort} onChange={setSort} />
                  <SizeSlider value={cardSize} onChange={setCardSize} />
                </div>
              </div>
              {scanning && games.length === 0 ? (
                <SkeletonGrid cardWidth={cardSize} />
              ) : (
                <div className="relative">
                  {visibleGames.length > 0 ? (
                    <GameGrid
                      games={visibleGames}
                      cardWidth={cardSize}
                      onPlay={(g) => menuActions.play(g)}
                      onContextMenu={(g, x, y) => setMenu({ game: g, x, y })}
                      launchingId={launchingId}
                    />
                  ) : (
                    <EmptyState
                      icon={Gamepad2}
                      title={query || chips.size ? "No games match" : "No games found"}
                      sub={query || chips.size ? "Try clearing the search or filters." : "Press “Scan for games” to detect Steam and Epic."}
                      action={
                        <button className="btn-ghost" onClick={() => runScan()}>
                          <RefreshCw size={13} /> Scan for games
                        </button>
                      }
                    />
                  )}
                  {/* Rescan overlay: when a scan runs while the library already
                      has cards, dim the grid and float the scan pill over it —
                      the skeleton only covers the very first (empty) scan. */}
                  {scanning && games.length > 0 && (
                    <div
                      className="absolute inset-0 z-10 flex items-start justify-center pt-6"
                      style={{
                        background: "color-mix(in srgb, var(--bg-0) 35%, transparent)",
                        backdropFilter: "blur(2px)",
                        WebkitBackdropFilter: "blur(2px)",
                      }}
                    >
                      <div
                        className="anim-fade-up flex items-center gap-2.5 rounded-xl border px-4 py-2.5 text-[13px]"
                        style={{
                          borderColor: "var(--border-hover)",
                          background: "var(--bg-2)",
                          color: "var(--tx-1)",
                          boxShadow: "0 8px 30px -8px var(--accent-glow)",
                        }}
                      >
                        <RefreshCw size={14} className="animate-spin" style={{ color: "var(--accent-text)" }} />
                        Scanning your libraries…
                      </div>
                    </div>
                  )}
                </div>
              )}
            </>
          )}
          {section === "emulators" && (
            <EmulatorsPage
              games={games}
              onPlay={(g) => menuActions.play(g)}
              onContextMenu={(g, x, y) => setMenu({ game: g, x, y })}
              launchingId={launchingId}
              onOpenSettings={() => setSection("settings")}
              cardSize={cardSize}
            />
          )}
          {section === "recent" && <RecentPage games={games} />}
          {section === "stats" && (
            <StatsPage games={games} sessions={library.playSessions} onToast={showToast} />
          )}
          {section === "downloads" && (
            <DownloadsPage
              onInstalled={async () => {
                await refreshIntegrations();
                runScan();
              }}
            />
          )}
          {section === "settings" && (
            <SettingsPage
              settings={settings}
              onUpdateSettings={updateSettings}
              showDemo={showDemo}
              onShowDemo={(v) => {
                setShowDemo(v);
                api.saveSettings({ ...settingsRef.current, showDemo: v });
              }}
              scanStatus={scanStatus}
              scanLog={scanLog}
              realGames={realGames}
              hiddenGames={realGames.filter((g) => g.hidden || hidden.has(g.id))}
              onRestoreHidden={restoreGame}
              onRescan={(launcher) => runScan(launcher)}
              onIntegrationsChanged={async () => { await refreshIntegrations(); runScan(); }}
              onDismissManual={(l) => dismissedRef.add(l)}
              cardSize={cardSize}
              onCardSize={setCardSize}
              onManualPath={(l) => setManualFor(l)}
            />
          )}
        </div>
      </main>

      <ContextMenu menu={menu} onClose={() => setMenu(null)} actions={menuActions} />
      {propsFor && (
        <GameProperties
          game={propsFor}
          options={gameOptions[propsFor.id]}
          trackedMinutes={trackedPlaytime[propsFor.id] ?? 0}
          busy={scanning}
          onClose={() => setPropsFor(null)}
          onPatch={updateGameOptions}
          onOpenFolder={async () => {
            try {
              await api.openGameFolder(propsFor.installPath ?? "");
            } catch (err) {
              console.error(err);
              showToast("No install folder known for this game");
            }
          }}
          onSave={async (g, patch) => {
            if (typeof patch.launchArgs === "string") {
              await api.setLaunchOptions(g.id, patch.launchArgs);
            }
            setPropsFor(null);
            showToast(`${g.name} properties saved`);
          }}
          onUninstall={(g) => {
            setPropsFor(null);
            setUninstallFor(g);
          }}
        />
      )}
      {uninstallFor && (
        <ConfirmDialog
          title={`Uninstall ${uninstallFor.name}?`}
          message="Lobby will use the game's own uninstaller (Steam, Epic, or a registered Windows uninstaller). Lobby won't delete files itself."
          confirmLabel="Uninstall"
          onCancel={() => setUninstallFor(null)}
          onConfirm={async () => {
            const g = uninstallFor;
            setUninstallFor(null);
            setMenu(null);
            try {
              const res = await api.uninstallGameAction(g.id, {
                launcher: g.launcher,
                installPath: g.installPath ?? g.install_dir,
                name: g.name ?? g.title,
                title: g.title ?? g.name,
                executable: g.executable,
              });
              showToast(res?.message || `Uninstall started for ${g.name}`);
              if (!res?.ok || res?.action === "none" || res?.action === "folder") {
                // Offer to remove the stale library entry when no real
                // uninstaller could be triggered.
                setRemoveFor(g);
              }
            } catch (err) {
              console.error(err);
              showToast(`Couldn't start the uninstaller for ${g.name}`);
              setRemoveFor(g);
            }
          }}
        />
      )}
      {removeFor && (
        <ConfirmDialog
          title={`Remove ${removeFor.name} from your library?`}
          message="This only removes the card from Lobby. The game stays installed on your PC, and you can restore the entry from Settings."
          confirmLabel="Remove from library"
          onCancel={() => setRemoveFor(null)}
          onConfirm={async () => {
            const g = removeFor;
            setRemoveFor(null);
            setMenu(null);
            try {
              await api.removeGame(g.id);
            } catch (err) {
              console.error(err);
            }
            setHidden((p) => new Set([...p, g.id]));
            setRealGames((prev) => prev.map((x) => (x.id === g.id ? { ...x, hidden: true } : x)));
            showToast(`${g.name} removed from the library — restore it in Settings`);
          }}
        />
      )}
      {manualFor && (
        <ManualFallback
          launcher={manualFor}
          onPick={(path) => {
            api.saveSettings({ ...settings, launcherPaths: { ...(settings.launcherPaths ?? {}), [manualFor]: path } });
            setManualFor(null);
            runScan(manualFor);
          }}
          onSkip={() => {
            dismissedRef.add(manualFor);
            setManualFor(null);
          }}
          api={api}
        />
      )}

      {quickOpen && (
        <QuickLaunch
          games={games.filter((g) => !hidden.has(g.id) && !g.hidden)}
          favorites={library.favorites}
          onClose={() => setQuickOpen(false)}
          onLaunch={(g) => {
            setQuickOpen(false);
            menuActions.play(g);
          }}
        />
      )}

      {manualOpen && (
        <ManualGameDialog
          onClose={() => setManualOpen(false)}
          onSave={(entry) => {
            updateLibrary((prev) => ({
              ...prev,
              manualGames: [...prev.manualGames, entry],
              firstSeen: { ...prev.firstSeen, [entry.id]: Date.now() },
            }));
            setManualOpen(false);
            showToast(`${entry.name} added to your library`);
          }}
        />
      )}

      {statusFor && (
        <GameStatusDialog
          game={statusFor}
          entry={library.gameStatus[statusFor.id]}
          onPatch={(patch) =>
            updateLibrary((prev) => {
              const current = prev.gameStatus[statusFor.id] ?? { status: null, rating: 0, note: "" };
              const next = { ...current, ...patch, updatedAt: Date.now() };
              const keep = next.status || next.rating > 0 || next.note;
              const gameStatus = { ...prev.gameStatus };
              if (keep) gameStatus[statusFor.id] = next;
              else delete gameStatus[statusFor.id];
              return { ...prev, gameStatus };
            })
          }
          onClose={() => setStatusFor(null)}
        />
      )}

      {organizeFor && (
        <GameOrganizer
          game={organizeFor}
          collections={library.collections}
          tags={library.gameTags[organizeFor.id] ?? []}
          allTags={allTagsOf(library.gameTags)}
          onToggleCollection={(collectionId, on) =>
            updateLibrary((prev) => ({
              ...prev,
              collections: prev.collections.map((c) =>
                c.id !== collectionId
                  ? c
                  : {
                      ...c,
                      gameIds: on
                        ? [...new Set([...c.gameIds, organizeFor.id])]
                        : c.gameIds.filter((id) => id !== organizeFor.id),
                    }
              ),
            }))
          }
          onCreateCollection={(name) => {
            const collection = {
              id: `col-${Date.now().toString(36)}`,
              name,
              gameIds: [organizeFor.id],
            };
            updateLibrary((prev) => ({ ...prev, collections: [...prev.collections, collection] }));
            return collection;
          }}
          onSetTags={(next) =>
            updateLibrary((prev) => ({
              ...prev,
              gameTags: { ...prev.gameTags, [organizeFor.id]: next },
            }))
          }
          onClose={() => setOrganizeFor(null)}
        />
      )}

      {scanning && (
        <div
          className="anim-fade-up fixed bottom-5 right-6 z-40 flex items-center gap-2.5 rounded-xl border px-4 py-2.5 text-[12px] text-tx-1"
          style={{ borderColor: "var(--border-hover)", background: "var(--bg-2)", boxShadow: "0 8px 30px -8px var(--accent-glow)" }}
        >
          <RefreshCw size={13} className="animate-spin" style={{ color: "var(--accent-text)" }} />
          Scanning your libraries…
        </div>
      )}
      {toast && (
        <div
          className="anim-toast fixed bottom-5 left-1/2 z-40 max-w-[80vw] rounded-xl border px-4 py-2.5 text-[12px] text-tx-1"
          style={{
            borderColor: "var(--border-hover)",
            background: "color-mix(in srgb, var(--bg-2) 94%, transparent)",
            boxShadow: "var(--elev-2)",
            backdropFilter: "blur(10px)",
          }}
          role="status"
          aria-live="polite"
        >
          {toast}
        </div>
      )}
    </div>
  );
}
