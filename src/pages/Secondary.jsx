import { useEffect, useState, useCallback, useRef } from "react";
import {
  Sparkles,
  Download as DownloadIcon,
  HardDrive,
  ShieldCheck,
  RotateCcw,
  FolderOpen,
  Check,
  Copy,
  RefreshCw,
  ExternalLink,
  Info,
} from "lucide-react";
import { LauncherBadge, LauncherIcon, LABELS } from "../lib/brand.jsx";
import { EmptyState } from "../components/GameGrid.jsx";
import { fallbackCover } from "../lib/mock.js";
import { THEMES, isValidAccent, resolveThemeId, surfacesFor, readableInk } from "../lib/themes.js";
import {
  steamCoverUrl,
  api,
  playedLastFromEpoch,
  coverSrc,
} from "../lib/api.js";

/* Injected by vite.config.mjs from package.json, so the number shown here is
   the same one Tauri stamps on the installer. */
const APP_VERSION = typeof __APP_VERSION__ === "string" ? __APP_VERSION__ : "1.2.6";

/* ---------------- Library integrations (Steam first) ----------------
   Integrations import games the user OWNS from a store's official API,
   including ones that are not installed. The local scanner stays
   authoritative for installed titles; nothing is deleted when a sync fails.
   The Steam Web API key is the user's own key (created at
   steamcommunity.com/dev/apikey) and is stored only in local settings. */
function IntegrationsCard({ settings, onUpdateSettings, onIntegrationsChanged }) {
  const steam = settings.integrations?.steam ?? {};
  const [key, setKey] = useState(steam.apiKey ?? "");
  const [info, setInfo] = useState({
    games: [],
    connected: false,
    lastSyncedAt: null,
    steamId: null,
    lastError: null,
    lastErrorAt: null,
    lastSyncCount: 0,
  });
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState(null); // { ok, text }

  useEffect(() => {
    setKey(settings.integrations?.steam?.apiKey ?? "");
  }, [settings.integrations?.steam?.apiKey]);

  // Stored summary of the integration (including the last sync error), so a
  // rejected key is still explained after a restart instead of showing a
  // green "Connected" pill for a key Steam never accepted.
  const reload = useCallback(async () => {
    try {
      const r = await api.steamGetIntegrations();
      setInfo({
        games: r.games ?? [],
        connected: !!r.connected,
        lastSyncedAt: r.lastSyncedAt ?? null,
        steamId: r.steamId ?? null,
        lastError: r.lastError ?? null,
        lastErrorAt: r.lastErrorAt ?? null,
        lastSyncCount: r.lastSyncCount ?? 0,
      });
    } catch {
      /* the card still works without the stored summary */
    }
  }, []);

  useEffect(() => {
    reload();
  }, [reload]);

  const patchSteam = (patch) => {
    onUpdateSettings({
      integrations: {
        ...(settings.integrations ?? {}),
        steam: { ...(settings.integrations?.steam ?? {}), ...patch },
      },
    });
    setMsg(null);
  };

  const saveKey = async () => {
    const trimmed = key.trim();
    const next = {
      ...settings,
      integrations: {
        ...(settings.integrations ?? {}),
        steam: { ...(settings.integrations?.steam ?? {}), apiKey: trimmed },
      },
    };
    onUpdateSettings(next);
    try { await api.saveSettings(next); } catch {}
    setMsg({
      ok: true,
      text: trimmed
        ? "Key saved locally — click Sync now so Steam can check it."
        : "Key cleared.",
    });
  };

  const doSync = async () => {
    setBusy(true);
    setMsg(null);
    try {
      // Make sure the key is persisted before the backend reads it.
      const trimmed = key.trim();
      const next = {
        ...settings,
        integrations: {
          ...(settings.integrations ?? {}),
          steam: { ...(settings.integrations?.steam ?? {}), apiKey: trimmed },
        },
      };
      onUpdateSettings(next);
      await api.saveSettings(next);

      const r = await api.steamSyncLibrary();
      const cached = r.playtimeCached ?? 0;
      setMsg({
        ok: true,
        text: `Synced ${cached} owned games (playtime cached) · ${r.total} owned-uninstalled added to Lobby (${r.added} new). Rescanning so hours show on installed games…`,
      });
    } catch (e) {
      setMsg({ ok: false, text: String(e?.message ?? e).replace(/^Error:\s*/, "") });
    } finally {
      setBusy(false);
      reload();
      onIntegrationsChanged?.();
    }
  };

  const doDisconnect = async () => {
    try {
      await api.steamDisconnect();
      setMsg({ ok: true, text: "Steam integration disconnected and its data cleared." });
    } catch (e) {
      setMsg({ ok: false, text: String(e) });
    }
    reload();
  };

  const imported = info.games.length;
  const lastSync = info.lastSyncedAt ? new Date(Number(info.lastSyncedAt) * 1000).toLocaleString() : null;
  const connected = steam.connected ?? info.connected;
  const syncError = info.lastError;
  const syncFailedAt = info.lastErrorAt ? new Date(Number(info.lastErrorAt) * 1000).toLocaleString() : null;
  const statusText = syncError ? "Sync failed" : connected ? "Connected" : "Not connected";
  const statusColor = syncError ? "var(--bad)" : connected ? "var(--ok)" : "var(--tx-3)";

  return (
    <Card
      title="Library integrations"
      sub="Import games you own but haven't installed. The local scan stays authoritative for installed titles."
    >
      {!api.isTauri && (
        <p className="mb-3 text-[11px] text-tx-3">
          Store sync runs in the desktop app (needs the Rust backend) — it's inactive in the browser preview.
        </p>
      )}
      <div className="flex flex-col divide-y" style={{ borderColor: "var(--border)" }}>
        <div className="flex items-center gap-3 px-2 py-3" style={{ borderRadius: 12 }}>
          <span
            className="grid h-8 w-8 shrink-0 place-items-center rounded-lg"
            style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-2)" }}
          >
            <LauncherIcon launcher="steam" size={15} />
          </span>
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-2">
              <span className="text-[12px] font-medium text-tx-1">Steam</span>
              <span
                className="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[10px] font-semibold"
                style={{
                  color: statusColor,
                  background: "color-mix(in srgb, var(--tx-3) 12%, transparent)",
                  border: `1px solid color-mix(in srgb, ${statusColor} 35%, transparent)`,
                }}
              >
                <span
                  className="h-1.5 w-1.5 rounded-full"
                  style={{ background: statusColor, boxShadow: `0 0 6px ${statusColor}` }}
                />
                {statusText}
              </span>
              {info.steamId && (
                <span className="text-[10px] text-tx-3" title="Detected from Steam's local loginusers.vdf">
                  {info.steamId}
                </span>
              )}
            </div>
            <div className="mt-0.5 text-[11px] text-tx-3">
              {imported > 0
                ? `${imported} owned-uninstalled game${imported === 1 ? "" : "s"} imported${lastSync ? ` · last synced ${lastSync}` : ""}`
                : "Sync your Steam library to show games you own but don't have installed"}
            </div>
          </div>
        </div>
      </div>

      <div className="mt-3 flex flex-wrap items-center gap-2">
        <input
          type="password"
          value={key}
          onChange={(e) => setKey(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && saveKey()}
          onBlur={saveKey}
          placeholder="Steam Web API key (find one at steamcommunity.com/dev/apikey)"
          spellCheck={false}
          autoComplete="off"
          className="h-8 min-w-[260px] flex-1 rounded-lg px-2.5 font-mono text-[12px] outline-none"
          style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
        />
        <button className="btn-ghost" onClick={doSync} disabled={busy || !key.trim()}>
          {busy ? <RefreshCw size={13} className="animate-spin" /> : <RotateCcw size={13} />} Sync now
        </button>
        <a
          href="https://steamcommunity.com/dev/apikey"
          target="_blank"
          rel="noreferrer"
          className="btn-ghost"
          title="Official Steam Web API key page"
        >
          <ExternalLink size={12} /> Get a key
        </a>
        <button className="btn-ghost" onClick={doDisconnect} disabled={busy}>
          Disconnect
        </button>
      </div>

      <details className="mt-3 text-[11px] text-tx-3">
        <summary className="cursor-pointer select-none text-tx-2" style={{ listStyle: "revert" }}>
          How to get a Steam Web API key
        </summary>
        <ol className="mt-2 list-decimal space-y-1 pl-5">
          <li>Sign in at <a href="https://steamcommunity.com/dev/apikey" target="_blank" rel="noreferrer" className="underline">steamcommunity.com/dev/apikey</a> in your browser.</li>
          <li>For the domain name, enter anything (for example <code>localhost</code>) — Lobby only uses the key locally on your PC.</li>
          <li>Agree to the terms and copy the key Steam shows you.</li>
          <li>Paste it into the field above and press <strong>Enter</strong> (or click away) to save it, then click <strong>Sync now</strong>.</li>
        </ol>
        <p className="mt-2">Your Steam profile and game details must be public for the library to sync. The key stays in Lobby&apos;s local settings file and is never uploaded.</p>
      </details>

      <p className="mt-2 text-[10px] text-tx-3">
        A failed or partial sync never deletes imported games — the previous library stays.
      </p>

      <Row
        label="Import uninstalled games"
        hint="Show owned games you haven't installed as install cards. Unchecking hides them without deleting."
        value={
          <Toggle
            on={steam.importUninstalled !== false}
            onChange={(v) => patchSteam({ importUninstalled: v })}
          />
        }
      />

      {(msg || syncError) && (
        <p
          className="mt-2 text-[11px]"
          style={{ color: msg ? (msg.ok ? "var(--ok)" : "var(--bad)") : "var(--bad)" }}
        >
          {msg ? msg.text : syncError}
          {!msg && syncFailedAt ? ` · ${syncFailedAt}` : ""}
        </p>
      )}
    </Card>
  );
}

/* ---------------- Scan log ---------------- */

function Card({ title, sub, action, children }) {
  return (
    <section
      className="rounded-2xl p-5"
      style={{
        background: "var(--bg-surface)",
        border: "1px solid var(--border)",
        boxShadow: "var(--elev-1)",
      }}
    >
      <div className="mb-4 flex items-center gap-2">
        <div>
          <h3 className="text-[13px] font-semibold text-tx-1">{title}</h3>
          {sub && <p className="mt-0.5 text-[11px] text-tx-3">{sub}</p>}
        </div>
        <div className="ml-auto">{action}</div>
      </div>
      {children}
    </section>
  );
}

function Row({ label, hint, value }) {
  return (
    <div className="flex items-center justify-between gap-4 py-2">
      <div className="min-w-0">
        <div className="text-[12px] text-tx-2">{label}</div>
        {hint && <div className="mt-0.5 truncate text-[11px] text-tx-3">{hint}</div>}
      </div>
      <div className="shrink-0">{value}</div>
    </div>
  );
}

function Toggle({ on, onChange, disabled }) {
  return (
    <button
      role="switch"
      aria-checked={on}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className="relative h-[22px] w-[40px] rounded-full transition disabled:opacity-40"
      style={{
        background: on ? "var(--accent)" : "var(--bg-3)",
        border: "1px solid var(--border)",
        boxShadow: on ? "0 0 12px -2px var(--accent-glow)" : "none",
      }}
    >
      <span
        className="absolute top-[2px] h-[16px] w-[16px] rounded-full transition-all"
        style={{
          left: on ? 20 : 3,
          /* the knob sits ON the accent fill, so it takes the fill's text
             colour (ink on lime, paper on a dark accent), not --tx-1 */
          background: on ? "var(--on-accent)" : "var(--tx-1)",
          boxShadow: "0 1px 2px rgba(0,0,0,0.3)",
        }}
      />
    </button>
  );
}

/* status -> badge (ok/warn/bad tokens flip with the theme, so the green
   Detected pill stays legible on white as well as on black) */
function StatusBadge({ st }) {
  let text = "Not scanned", color = "var(--tx-3)";
  let bg = "color-mix(in srgb, var(--tx-3) 14%, transparent)";
  if (st) {
    if (st.error?.includes("disabled")) {
      text = "Disabled";
    } else if (st.installed && st.manual) {
      text = "Manual";
      color = "var(--warn)";
      bg = "color-mix(in srgb, var(--warn) 14%, transparent)";
    } else if (st.installed) {
      text = "Detected";
      color = "var(--ok)";
      bg = "color-mix(in srgb, var(--ok) 14%, transparent)";
    } else {
      text = "Not found";
      color = "var(--bad)";
      bg = "color-mix(in srgb, var(--bad) 14%, transparent)";
    }
  }
  return (
    <span
      className="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[10px] font-semibold"
      style={{ color, background: bg, border: `1px solid color-mix(in srgb, ${color} 35%, transparent)` }}
    >
      <span className="h-1.5 w-1.5 rounded-full" style={{ background: color, boxShadow: `0 0 6px ${color}` }} />
      {text}
    </span>
  );
}

const ALL_LAUNCHERS = ["steam", "epic", "gog", "xbox", "battle", "ubisoft", "ea", "rockstar", "wargaming", "riot"];
const REAL_LAUNCHERS = ["steam", "epic", "ea", "gog", "battle", "ubisoft", "rockstar", "wargaming", "xbox", "riot"];

/* Lime first — it is the brand accent. The rest are alternates, so the field
   still offers more than one colour. */
const ACCENT_PRESETS = ["#C6F24E", "#34d399", "#22d3ee", "#4f7cff", "#a78bfa", "#f472b6", "#c026d3", "#f59e0b"];

/* Mini preview of a preset: its accent-derived surfaces (so the thumb shows
   exactly what the theme will look like with the CURRENT accent), a sidebar
   strip, text lines and the accent dot. */
function ThemeThumb({ id, accent }) {
  const t = THEMES[id];
  const surf = surfacesFor(id, accent);
  const line = t.vars["--tx-3"] ?? "rgba(148,163,184,0.8)";
  const acc = accent || t.vars["--accent"];
  return (
    <span
      className="relative block h-7 w-11 shrink-0 overflow-hidden rounded-md"
      style={{
        background: surf["--bg-0"],
        border: "1px solid rgba(148,163,184,0.4)",
        boxShadow: "inset 0 1px 2px rgba(0,0,0,0.18)",
      }}
    >
      <span className="absolute left-0 top-0 h-full w-[7px]" style={{ background: surf["--bg-2"] }} />
      <span className="absolute left-[11px] top-[6px] h-[3px] w-[21px] rounded-full" style={{ background: line, opacity: 0.85 }} />
      <span className="absolute left-[11px] top-[13px] h-[3px] w-[14px] rounded-full" style={{ background: line, opacity: 0.5 }} />
      <span
        className="absolute bottom-[5px] right-[5px] h-[7px] w-[7px] rounded-full"
        style={{ background: acc, boxShadow: `0 0 6px ${acc}` }}
      />
    </span>
  );
}

/* ---------------- Recent ---------------- */
export function RecentPage({ games }) {
  // newest first — an ascending sort put never-played (epoch 0) cards on top
  const played = games
    .filter((g) => g.lastPlayedEpoch > 0)
    .sort((a, b) => b.lastPlayedEpoch - a.lastPlayedEpoch);
  return (
    <div className="anim-fade-in">
      <h2 className="mb-3 text-[13px] font-semibold text-tx-2">Continue playing</h2>
      <div className="mb-8 flex gap-4 overflow-x-auto pb-2">
        {played.map((g) => (
          <button
            key={g.id}
            className="card-rise relative shrink-0 text-left hover:-translate-y-0.5"
            style={{ width: 290, aspectRatio: "16/7", borderRadius: 14, overflow: "hidden", border: "1px solid var(--border)" }}
          >
            <div className="absolute inset-0" style={{ background: fallbackCover(g.name) }} />
            {g.coverArt && (
              <img
                src={coverSrc(g.coverArt)}
                alt=""
                className="absolute inset-0 h-full w-full object-cover"
                style={{ opacity: 0.78 }}
                onError={(e) => (e.currentTarget.style.display = "none")}
              />
            )}
            <div
              className="absolute inset-0"
              style={{ background: "linear-gradient(90deg, rgba(8,6,13,0.92) 0%, rgba(8,6,13,0.72) 45%, rgba(8,6,13,0.3) 100%)" }}
            />
            <div className="absolute inset-0 flex flex-col justify-end p-4">
              <div className="mb-1 text-[14px] font-semibold" style={{ color: "#f8fafc", textShadow: "0 1px 3px rgba(0,0,0,0.55)" }}>
                {g.name}
              </div>
              <div className="flex items-center gap-2 text-[11px]" style={{ color: "rgba(226,232,240,0.82)" }}>
                <LauncherBadge launcher={g.displayLauncher || g.launcher} /> {g.playedLast}
              </div>
            </div>
          </button>
        ))}
      </div>

      <h2 className="mb-3 text-[13px] font-semibold text-tx-2">Sessions</h2>
      <div className="flex flex-col gap-2">
        {played.map((g) => (
          <div
            key={g.id}
            className="flex items-center gap-3 rounded-xl px-4 py-3"
            style={{ background: "var(--bg-2)", border: "1px solid var(--border)" }}
          >
            <Sparkles size={14} style={{ color: "var(--accent)" }} />
            <span className="text-[12px] text-tx-1">{g.name}</span>
            <span className="text-[11px] text-tx-3">· {g.playedLast}</span>
            <span className="ml-auto text-[11px] text-tx-3">
              {Math.floor((g.playtimeMin ?? 0) / 60)}h {Math.round((g.playtimeMin ?? 0) % 60)}m total
            </span>
          </div>
        ))}
        {played.length === 0 && <EmptyState icon={Sparkles} title="Nothing played yet" sub="Your sessions will show up here after you launch a game." />}
      </div>
    </div>
  );
}

/* ---------------- Downloads ---------------- */
function formatBytes(bytes) {
  const n = Number(bytes) || 0;
  if (n <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const exp = Math.min(Math.floor(Math.log(n) / Math.log(1024)), units.length - 1);
  const value = n / 1024 ** exp;
  return `${value >= 10 || exp === 0 ? Math.round(value) : value.toFixed(1)} ${units[exp]}`;
}

function DownloadRow({ item, onDismiss }) {
  const done = item.status === "installed";
  const queued = item.status === "queued";
  const cover = steamCoverUrl(item.appId);
  const safeTitle = item.title.replace(/[^A-Za-z0-9 ]/g, "").trim();
  const initials =
    safeTitle.split(/\s+/).slice(0, 2).map((w) => w[0]).join("").toUpperCase() || "ST";
  const progress = done ? 100 : item.percent ?? 0;
  const detail = done
    ? item.sizeOnDisk > 0
      ? `${formatBytes(item.sizeOnDisk)} installed`
      : "Installed"
    : queued
      ? "Waiting for Steam to start…"
      : item.bytesToDownload > 0
        ? `${formatBytes(item.bytesDownloaded)} of ${formatBytes(item.bytesToDownload)}`
        : "Starting…";

  return (
    <div
      className="flex items-center gap-4 rounded-xl p-3"
      style={{ background: "var(--bg-2)", border: "1px solid var(--border)" }}
    >
      <div
        className="relative shrink-0 overflow-hidden"
        style={{ width: 64, height: 86, borderRadius: 10, background: fallbackCover(item.title) }}
      >
        {cover && (
          <img
            src={cover}
            alt=""
            className="absolute inset-0 h-full w-full object-cover"
            onError={(e) => (e.currentTarget.style.display = "none")}
          />
        )}
        <span
          className="absolute inset-0 grid place-items-center text-[16px] font-bold"
          style={{ color: "rgba(244,241,250,0.5)" }}
          aria-hidden="true"
        >
          {initials}
        </span>
      </div>

      <div className="min-w-0 flex-1">
        <div className="mb-1 flex items-baseline justify-between gap-3">
          <div className="truncate text-[13px] font-semibold text-tx-1" title={item.title}>
            {item.title}
          </div>
          <div
            className="shrink-0 text-[12px] font-semibold"
            style={{ color: done ? "var(--ok)" : "var(--accent-color)" }}
          >
            {done ? "Installed" : queued ? "Queued" : `${progress}%`}
          </div>
        </div>

        <div className="mb-2 flex items-center gap-2 text-[11px] text-tx-3">
          <LauncherBadge launcher="steam" />
          <span className="truncate">{detail}</span>
        </div>

        <div
          className="h-1.5 w-full overflow-hidden rounded-full"
          style={{ background: "var(--bg-0)" }}
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={progress}
          aria-label={`${item.title} install progress`}
        >
          <div
            className="h-full rounded-full transition-[width] duration-500"
            style={{
              width: `${Math.max(progress, queued ? 3 : 2)}%`,
              background: done ? "var(--ok)" : "var(--accent-color)",
              opacity: queued ? 0.5 : 1,
            }}
          />
        </div>
      </div>

      {done && (
        <button className="btn-ghost shrink-0" onClick={() => onDismiss(item.appId)}>
          Dismiss
        </button>
      )}
    </div>
  );
}

export function DownloadsPage({ onInstalled }) {
  const [items, setItems] = useState([]);
  const [loaded, setLoaded] = useState(false);
  const readyRef = useRef(false);
  const installedRef = useRef(new Set());
  const installedCb = useRef(onInstalled);
  installedCb.current = onInstalled;

  useEffect(() => {
    let alive = true;
    const tick = async () => {
      if (!api.isTauri) {
        setLoaded(true);
        return;
      }
      try {
        const res = await api.getDownloads();
        if (!alive) return;
        const next = res?.items ?? [];
        let completed = false;
        for (const item of next) {
          if (item.status === "installed" && !installedRef.current.has(item.appId)) {
            installedRef.current.add(item.appId);
            if (readyRef.current) completed = true;
          }
        }
        setItems(next);
        setLoaded(true);
        readyRef.current = true;
        // A finished install changes the library (the Steam card becomes a
        // normal installed card), so ask the app to rescan once.
        if (completed) installedCb.current?.();
      } catch {
        if (alive) setLoaded(true);
      }
    };
    tick();
    const timer = setInterval(tick, 2000);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, []);

  const dismiss = async (appId) => {
    setItems((prev) => prev.filter((item) => item.appId !== appId));
    try {
      await api.dismissDownload(appId);
    } catch {
      /* the row reappears on the next poll if the backend kept it */
    }
  };

  if (loaded && items.length === 0) {
    return (
      <EmptyState
        icon={DownloadIcon}
        title="Nothing downloading"
        sub="Press Install on a game you own and its progress shows up here, straight from Steam's install manifest."
      />
    );
  }

  const active = items.filter((item) => item.status !== "installed").length;

  return (
    <div className="mx-auto w-full max-w-[860px]">
      <div className="mb-4 flex items-end justify-between">
        <div>
          <h1 className="text-[15px] font-semibold text-tx-1">Downloads</h1>
          <p className="text-[12px] text-tx-3">
            {active > 0
              ? `${active} install${active === 1 ? "" : "s"} in progress — Steam handles the files, Lobby follows along.`
              : "Installs you started from Lobby. Steam keeps downloading even if you close Lobby."}
          </p>
        </div>
      </div>
      <div className="flex flex-col gap-3">
        {items.map((item) => (
          <DownloadRow key={item.appId} item={item} onDismiss={dismiss} />
        ))}
      </div>
    </div>
  );
}

/* ---------------- Settings ---------------- */
/* ---------------- Emulators (Phase 1) ----------------
   Console games that already exist on disk: Lobby finds the emulator the user
   installed, reads the ROM folders they picked, and launches the emulator with
   its own full-screen flags. Nothing is downloaded, and the only thing written
   is settings.json. */
function EmulatorsCard({ settings, onUpdateSettings, onRescan }) {
  const [status, setStatus] = useState(null);
  const [platform, setPlatform] = useState("ps2");
  const [busy, setBusy] = useState(false);

  const emulators = settings.emulators ?? {};
  const folders = Array.isArray(emulators.romFolders) ? emulators.romFolders : [];

  const load = useCallback(async () => {
    try {
      setStatus(await api.emulatorStatus());
    } catch {
      setStatus(null);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load, folders.length]);

  const addFolder = async () => {
    setBusy(true);
    try {
      const path = await api.pickFolder();
      if (!path) return;
      // The scan reads settings.json from disk, so the save has to finish
      // first — otherwise the first scan sees the old folder list and comes
      // back empty.
      await onUpdateSettings({ emulators: { ...emulators, romFolders: [...folders, { path, platform }] } });
      await onRescan?.(null);
    } finally {
      setBusy(false);
    }
  };

  const removeFolder = async (path) => {
    await onUpdateSettings({
      emulators: { ...emulators, romFolders: folders.filter((f) => f.path !== path) },
    });
    await onRescan?.(null);
  };

  const labelFor = (id) =>
    status?.platforms?.find((p) => p.id === id)?.label ?? id.toUpperCase();

  return (
    <Card
      title="Emulators"
      sub="Console games you already own, launched through the emulator you already installed. Lobby never downloads emulators or ROMs."
      action={
        <button className="btn-ghost" onClick={load} title="Look for installed emulators again">
          <RotateCcw size={12} /> Detect
        </button>
      }
    >
      <div className="mb-1 text-[11px] font-medium text-tx-3">
        Detected emulators {status ? `(${status.detectedCount})` : ""}
      </div>
      <div className="mb-4 flex flex-wrap gap-1.5">
        {(status?.presets ?? []).map((preset) => (
          <span
            key={preset.id}
            title={preset.path ?? `${preset.platformLabels.join(", ")} — not found on this PC`}
            className="rounded-md px-2 py-1 text-[10.5px]"
            style={{
              background: "var(--bg-3)",
              border: `1px solid ${
                preset.found ? "color-mix(in srgb, var(--ok) 45%, var(--border))" : "var(--border)"
              }`,
              color: preset.found ? "var(--tx-1)" : "var(--tx-3)",
            }}
          >
            {preset.name}
          </span>
        ))}
        {!status && <span className="text-[11px] text-tx-3">Looking…</span>}
      </div>

      <div className="mb-1 text-[11px] font-medium text-tx-3">ROM folders</div>
      {folders.length === 0 ? (
        <p className="mb-2 text-[11px] text-tx-3">
          No folders yet. Add the folder that holds your ROMs and pick its console — Lobby reads one level
          deep, and everything else on the drive stays untouched.
        </p>
      ) : (
        <div className="mb-2 flex flex-col gap-1.5">
          {folders.map((folder) => (
            <div
              key={folder.path}
              className="flex items-center gap-2.5 rounded-lg px-3 py-2"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)" }}
            >
              <span className="rounded px-1.5 py-0.5 text-[10px] font-semibold" style={{ background: "var(--bg-2)", color: "var(--tx-2)" }}>
                {labelFor(folder.platform)}
              </span>
              <span className="min-w-0 flex-1 truncate text-[12px] text-tx-2" title={folder.path}>
                {folder.path}
              </span>
              <button className="btn-ghost" onClick={() => removeFolder(folder.path)} title="Stop scanning this folder">
                Remove
              </button>
            </div>
          ))}
        </div>
      )}

      <div className="flex flex-wrap items-center gap-2">
        <select
          value={platform}
          onChange={(e) => setPlatform(e.target.value)}
          aria-label="Console for the ROM folder"
          className="h-8 cursor-pointer rounded-lg px-2 text-[12px] outline-none"
          style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
        >
          {(status?.platforms ?? [{ id: platform, label: platform.toUpperCase() }]).map((p) => (
            <option key={p.id} value={p.id}>
              {p.label}
            </option>
          ))}
        </select>
        <button className="btn-ghost" onClick={addFolder} disabled={busy}>
          <FolderOpen size={12} /> Add ROM folder
        </button>
        <span className="text-[11px] text-tx-3">Saved to settings.json like the rest of your library.</span>
      </div>
    </Card>
  );
}

export function SettingsPage({
  settings,
  onUpdateSettings,
  showDemo,
  onShowDemo,
  scanStatus,
  scanLog,
  realGames,
  hiddenGames = [],
  onRestoreHidden,
  onRescan,
  cardSize,
  onCardSize,
  onManualPath,
  onIntegrationsChanged,
}) {
  const [copied, setCopied] = useState(false);
  const disabled = settings.disabledLaunchers ?? [];

  // Hex draft for the custom accent field: applies live while the typing is
  // a valid colour, and snaps back to the committed accent on blur if not.
  const [hexDraft, setHexDraft] = useState(settings.accent ?? "#C6F24E");
  useEffect(() => {
    setHexDraft(settings.accent ?? "#C6F24E");
  }, [settings.accent]);

  const commitHex = () => {
    const v = (hexDraft.startsWith("#") ? hexDraft : `#${hexDraft}`).trim();
    if (isValidAccent(v)) onUpdateSettings({ accent: v.toLowerCase() });
    else setHexDraft(settings.accent ?? "#C6F24E");
  };

  const toggleLauncher = (name) => {
    const next = disabled.includes(name) ? disabled.filter((d) => d !== name) : [...disabled, name];
    onUpdateSettings({ disabledLaunchers: next });
    onRescan(name);
  };

  const copyLog = async () => {
    try {
      await navigator.clipboard.writeText(scanLog);
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    } catch { /* clipboard unavailable in preview */ }
  };

  return (
    <div className="anim-fade-in grid max-w-3xl gap-4">
      {/* ---- Appearance ---- */}
      <Card title="Appearance" sub="Presets and accent recolor everything live and persist after restart.">
        <div className="mb-1 text-[11px] font-medium text-tx-3">Theme preset</div>
        <div className="mb-4 flex flex-wrap gap-2">
          {Object.entries(THEMES).map(([id, t]) => {
            const active = resolveThemeId(settings.theme) === id;
            return (
              <button
                key={id}
                onClick={() => onUpdateSettings({ theme: id })}
                aria-pressed={active}
                className="flex items-center gap-2.5 rounded-xl px-3 py-2 text-[12px] transition hover:-translate-y-0.5"
                style={{
                  background: active ? "color-mix(in srgb, var(--accent-color) 14%, var(--bg-3))" : "var(--bg-3)",
                  border: `1px solid ${active ? "var(--accent-color)" : "var(--border)"}`,
                  color: active ? "var(--tx-1)" : "var(--tx-2)",
                  boxShadow: active ? "0 0 16px -4px var(--accent-glow)" : "var(--elev-1)",
                }}
              >
                <ThemeThumb id={id} accent={settings.accent} />
                {t.name}
                {active && <Check size={12} style={{ color: "var(--accent-text)" }} />}
              </button>
            );
          })}
        </div>

        <div className="mb-1 text-[11px] font-medium text-tx-3">Accent color</div>
        <div className="mb-2 flex flex-wrap items-center gap-2">
          {ACCENT_PRESETS.map((c) => {
            const active = (settings.accent ?? "").toLowerCase() === c.toLowerCase();
            return (
              <button
                key={c}
                aria-label={`Accent ${c}`}
                aria-pressed={active}
                onClick={() => onUpdateSettings({ accent: c })}
                className="relative grid h-7 w-7 place-items-center rounded-full transition hover:scale-110"
                style={{
                  background: c,
                  boxShadow: active
                    ? `0 0 0 2px var(--bg-surface), 0 0 0 4px ${c}, 0 0 14px -2px ${c}`
                    : "inset 0 -2px 4px rgba(0,0,0,0.28)",
                }}
              >
                {active && <Check size={13} color={readableInk(c)} strokeWidth={3} />}
              </button>
            );
          })}
        </div>
        <div className="flex flex-wrap items-center gap-2">
          <label
            className="flex h-8 cursor-pointer items-center gap-2 rounded-lg px-2.5 text-[12px]"
            style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-2)" }}
            title="Pick a custom color"
          >
            <input
              type="color"
              value={hexDraft.startsWith("#") ? hexDraft : `#${hexDraft}`}
              onChange={(e) => {
                setHexDraft(e.target.value);
                onUpdateSettings({ accent: e.target.value });
              }}
              className="h-5 w-5 cursor-pointer rounded border-0 bg-transparent p-0"
            />
            Custom
          </label>
          <input
            type="text"
            value={hexDraft}
            onChange={(e) => {
              const v = e.target.value;
              setHexDraft(v);
              const withHash = v.startsWith("#") ? v : `#${v}`;
              if (isValidAccent(withHash)) onUpdateSettings({ accent: withHash.toLowerCase() });
            }}
            onBlur={commitHex}
            onKeyDown={(e) => e.key === "Enter" && commitHex()}
            placeholder="#02ceed"
            spellCheck={false}
            className="h-8 w-28 rounded-lg px-2.5 font-mono text-[12px] outline-none"
            style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
            title="Hex accent color — applies live, press Enter to commit"
          />
          <span className="text-[11px] text-tx-3">applies live</span>
        </div>

        <Row
          label="Card size"
          hint={`${cardSize}px cards`}
          value={<input type="range" min={150} max={280} value={cardSize} onChange={(e) => onCardSize(Number(e.target.value))} className="w-44" />}
        />
      </Card>

      {/* ---- Launchers ---- */}
      <Card
        title="Launchers"
        sub="Steam, Epic, EA, GOG, Battle.net, Ubisoft, Rockstar, Wargaming, Xbox and Riot Games are scanned for real."
        action={
          <button className="btn-ghost" onClick={() => onRescan(null)}>
            <RotateCcw size={13} /> Rescan all
          </button>
        }
      >
        <div className="flex flex-col divide-y" style={{ borderColor: "var(--border)" }}>
          {ALL_LAUNCHERS.map((name) => {
            const isReal = REAL_LAUNCHERS.includes(name);
            const st = scanStatus?.[name];
            const isDisabled = disabled.includes(name);
            // Prefer the scanner's own count: cross-launcher duplicates are
            // collapsed into one card, so counting the library under-reports
            // (e.g. EA finding an NFS copy that Steam also owns).
            const count =
              st?.installed && typeof st.found === "number"
                ? st.found
                : realGames?.filter((g) => g.launcher === name).length ?? 0;
            return (
              <div key={name} className="launcher-row flex items-center gap-3 px-2 py-3" style={{ borderColor: "var(--border)", borderRadius: 12 }}>
                <span
                  className="grid h-8 w-8 shrink-0 place-items-center rounded-lg"
                  style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-2)" }}
                >
                  <LauncherIcon launcher={name} size={15} />
                </span>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="text-[12px] font-medium text-tx-1">{LABELS[name]}</span>
                    {isReal ? <StatusBadge st={isDisabled ? { error: "disabled in settings" } : st} /> : (
                      <span className="rounded-md px-2 py-0.5 text-[10px] font-medium text-tx-3" style={{ background: "var(--bg-3)", border: "1px solid var(--border)" }}>
                        Coming soon
                      </span>
                    )}
                  </div>
                  <div className="mt-0.5 truncate text-[11px] text-tx-3">
                    {isReal
                      ? isDisabled
                        ? "Disabled — skipped during scans"
                        : st?.installed
                          ? `${st.path || "path set"} · ${count} game${count === 1 ? "" : "s"}`
                          : st
                            ? `Not found${st.error ? ` — ${st.error}` : ""}`
                            : "Waiting for first scan…"
                      : "Scanner not built yet — shows demo games"}
                  </div>
                </div>
                <div className="flex shrink-0 items-center gap-2">
                  {isReal && (
                    <>
                      <button
                        className="btn-ghost"
                        disabled={!isReal}
                        onClick={() => onManualPath(name)}
                        title="Select its install folder manually"
                      >
                        <FolderOpen size={12} /> {st?.installed ? "Change path" : "Set path"}
                      </button>
                      <button className="btn-ghost" onClick={() => onRescan(name)} disabled={isDisabled} title="Rescan this launcher">
                        <RotateCcw size={12} /> Rescan
                      </button>
                      <Toggle on={!isDisabled} onChange={() => toggleLauncher(name)} />
                    </>
                  )}
                  {!isReal && (
                    <>
                      <button className="btn-ghost" disabled title="Scanner coming soon">
                        <FolderOpen size={12} /> Set path
                      </button>
                      <Toggle on={false} onChange={() => {}} disabled />
                    </>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </Card>

      {/* ---- Emulators ---- */}
      <EmulatorsCard settings={settings} onUpdateSettings={onUpdateSettings} onRescan={onRescan} />

      {/* ---- Library ---- */}
      <Card title="Library" sub="Demo games stand in for launchers without a scanner yet.">
        <Row
          label="Show demo games"
          hint="Fake games for launchers without a scanner (Other). Real scanned titles always show."
          value={<Toggle on={showDemo} onChange={onShowDemo} />}
        />
        <Row
          label="Hidden games"
          hint="Right-click a game → Hide. Hidden games can be restored below."
          value={
            <span className="text-[11px] text-tx-3">
              {hiddenGames.length} hidden
            </span>
          }
        />
        {hiddenGames.length > 0 && (
          <div className="mt-2 flex flex-col gap-1.5">
            {hiddenGames.map((g) => (
              <div
                key={g.id}
                className="flex items-center gap-2.5 rounded-lg px-3 py-2"
                style={{ background: "var(--bg-3)", border: "1px solid var(--border)" }}
              >
                <LauncherBadge launcher={g.displayLauncher || g.launcher} />
                <span className="min-w-0 flex-1 truncate text-[12px] text-tx-2">{g.name}</span>
                <button className="btn-ghost" onClick={() => onRestoreHidden?.(g)}>
                  <RotateCcw size={12} /> Restore
                </button>
              </div>
            ))}
          </div>
        )}
      </Card>

      {/* ---- Library integrations ---- */}
      <IntegrationsCard settings={settings} onUpdateSettings={onUpdateSettings} onIntegrationsChanged={onIntegrationsChanged} />

      {/* ---- Scan log ---- */}
      <Card
        title="Scan log"
        sub="One line per launcher — copy this when reporting a problem."
        action={
          <button className="btn-ghost" onClick={copyLog} disabled={!scanLog}>
            {copied ? <Check size={13} /> : <Copy size={13} />} {copied ? "Copied" : "Copy"}
          </button>
        }
      >
        {scanLog ? (
          <div
            className="overflow-hidden rounded-xl"
            style={{ border: "1px solid var(--border)", background: "var(--bg-0)" }}
          >
            <div
              className="flex items-center gap-2 px-3 py-2"
              style={{ background: "var(--bg-3)", borderBottom: "1px solid var(--border)" }}
            >
              <span className="flex gap-1.5">
                <span className="h-2.5 w-2.5 rounded-full" style={{ background: "#f87171" }} />
                <span className="h-2.5 w-2.5 rounded-full" style={{ background: "#fbbf24" }} />
                <span className="h-2.5 w-2.5 rounded-full" style={{ background: "var(--ok)" }} />
              </span>
              <span
                className="ml-1 text-[10px] font-medium"
                style={{ color: "var(--tx-3)", fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace" }}
              >
                scan.log
              </span>
              <span
                className="ml-auto rounded px-1.5 py-0.5 text-[10px] font-semibold"
                style={{
                  color: copied ? "var(--ok)" : "var(--tx-3)",
                  background: copied ? "color-mix(in srgb, var(--ok) 14%, transparent)" : "transparent",
                }}
              >
                {copied ? "COPIED" : "LOG"}
              </span>
            </div>
            <pre
              className="max-h-52 overflow-auto p-3 text-[11px] leading-relaxed"
              style={{
                color: "var(--tx-2)",
                fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace",
              }}
            >
              {scanLog}
            </pre>
          </div>
        ) : (
          <p className="text-[11px] text-tx-3">Run a scan to generate the log.</p>
        )}
      </Card>

      {/* ---- Data & about ---- */}
      <Card title="Data" sub={`Lobby ${APP_VERSION}`}>
        <div className="flex flex-col gap-2 text-[12px] text-tx-2">
          <div className="flex items-center gap-2 text-[11px] text-tx-3">
            <HardDrive size={13} /> Settings & cache live in C:\Users\&lt;you&gt;\AppData\Roaming\Lobby\settings.json
          </div>
          <div className="flex items-center gap-2 text-[11px] text-tx-3">
            <ShieldCheck size={13} /> Scanners get read-only access to launcher files & the registry
          </div>
          <div
            className="mt-1 flex items-center justify-between gap-3 border-t pt-2.5"
            style={{ borderColor: "var(--border)" }}
          >
            <span className="flex items-center gap-2 text-[11px] text-tx-3">
              <Info size={13} /> Version
            </span>
            <span className="font-mono text-[11px] text-tx-1" title="Installed build">
              {APP_VERSION}
            </span>
          </div>
        </div>
      </Card>
    </div>
  );
}
