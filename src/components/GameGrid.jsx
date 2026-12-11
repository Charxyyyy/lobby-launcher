import { useEffect, useMemo, useState } from "react";
import { Play, Heart, Download, RefreshCw } from "lucide-react";
import { LauncherBadge, PLATFORM_LABELS } from "../lib/brand.jsx";
import { fallbackCover } from "../lib/mock.js";
import { coverSrc, COVER_FALLBACKS, steamCoverUrls, api } from "../lib/api.js";

/* Store lookups are one HTTP round trip each; remembered for the session so
   flipping between tabs does not re-resolve the same card. */
const resolvedArt = new Map();

function Cover({ game }) {
  // All cover candidates for this game, tried in order via the onError
  // chain: local cached art first, then the Steam CDN library art at every
  // size Steam serves, then the store lookup (CS:GO and GTA V have no art on
  // those legacy paths), and only then the typographic fallback.
  const [storeArt, setStoreArt] = useState(() => resolvedArt.get(game.id) ?? null);
  const [wide, setWide] = useState(false);
  const candidates = useMemo(() => {
    const list = [];
    const localArt =
      COVER_FALLBACKS[game.id] || COVER_FALLBACKS[`${game.launcher}::${game.name}`];
    // Remote art first (the scanner's CDN url), then any bundled local art —
    // some games (e.g. My Winter Car, appid 4164420) 404 on EVERY Steam CDN
    // path but do have a banner bundled with the app — and only then the
    // rest of the CDN sizes.
    if (game.coverArt) list.push(coverSrc(game.coverArt));
    if (localArt) list.push(coverSrc(localArt));
    if (game.launcher === "steam")
      list.push(...steamCoverUrls(game.id.split("::")[1] ?? game.id));
    if (storeArt) list.push(storeArt);
    return [...new Set(list)];
  }, [game.id, game.coverArt, game.launcher, game.name, storeArt]);

  const [tried, setTried] = useState(0);
  const src = tried < candidates.length ? candidates[tried] : null;

  // Every static candidate 404'd: ask the backend for the artwork.
  useEffect(() => {
    if (src || storeArt) return;
    let alive = true;
    const appId = game.launcher === "steam" ? game.id.split("::").pop() : null;
    // A ROM has no store page: its art comes from libretro's thumbnail
    // database, matched by title inside that console's own folder.
    const lookup =
      game.launcher === "emulator"
        ? api.resolveRomCover(game.name, game.platform ?? null)
        : api.resolveCover(game.name, appId);
    lookup
      .then((url) => {
        if (!alive || !url) return;
        resolvedArt.set(game.id, url);
        setTried(candidates.length);
        setStoreArt(url);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [src, storeArt, candidates.length, game.id, game.name, game.launcher, game.platform]);

  if (src) {
    // Wide store art (e.g. CS:GO's header) would be cropped to a sliver in a
    // 2:3 card, so it is letterboxed over a blurred copy of itself instead.
    return (
      <>
        {wide && (
          <img
            src={src}
            alt=""
            aria-hidden="true"
            className="absolute inset-0 h-full w-full object-cover"
            style={{ filter: "blur(22px) brightness(0.5)", transform: "scale(1.25)" }}
          />
        )}
        <img
          src={src}
          alt=""
          className={`absolute inset-0 h-full w-full transition-transform duration-300 ease-out group-hover:scale-[1.03] ${
            wide ? "object-contain" : "object-cover"
          }`}
          loading="lazy"
          onLoad={(e) => {
            const ratio = e.currentTarget.naturalWidth / (e.currentTarget.naturalHeight || 1);
            setWide(ratio > 1.15);
          }}
          onError={() => {
            setWide(false);
            setTried((t) => t + 1);
          }}
        />
      </>
    );
  }
  const initials =
    game.name.replace(/[^A-Za-z0-9 ]/g, "").trim().split(/\s+/).slice(0, 2).map((w) => w[0]).join("") || "L";
  return (
    <div className="absolute inset-0" style={{ background: fallbackCover(game.name) }}>
      <div
        className="absolute inset-0 grid place-items-center"
        style={{ fontSize: 64, fontWeight: 800, color: "rgba(244,241,250,0.13)", letterSpacing: "-0.04em" }}
      >
        {initials.toUpperCase()}
      </div>
    </div>
  );
}

/* Metadata sits on a permanent dark scrim, so the text is pinned to light
   slate tones on BOTH themes — a light theme would otherwise render dark
   charcoal over the gradient. */
function CardMeta({ game }) {
  const notInstalled = game.installState === "not-installed";
  const mins = game.playtimeMin ?? 0;
  let line;
  if (mins > 0) {
    const h = Math.floor(mins / 60);
    const m = mins % 60;
    line = h > 0 ? `${h}h ${m > 0 ? `${m}m` : ""} played` : `${m}m played`;
  } else {
    line = game.playedLast ?? "Never played";
  }

  return (
    <div
      className="absolute inset-x-0 bottom-0 z-10"
      style={{
        padding: 12,
        background:
          "linear-gradient(180deg, rgba(8,6,13,0) 0%, rgba(8,6,13,0.62) 42%, rgba(8,6,13,0.95) 100%)",
      }}
    >
      <div
        className="text-[14px] font-semibold leading-tight"
        style={{
          color: "#f8fafc",
          textShadow: "0 1px 3px rgba(0,0,0,0.55)",
          display: "-webkit-box",
          WebkitLineClamp: 2,
          WebkitBoxOrient: "vertical",
          overflow: "hidden",
          marginBottom: 4,
        }}
        title={game.name}
      >
        {game.name}
      </div>
      {notInstalled ? (
        <div
          className="flex items-center gap-1.5 truncate text-[12px] font-medium"
          style={{ color: "rgba(226,232,240,0.86)", textShadow: "0 1px 2px rgba(0,0,0,0.5)" }}
        >
          <Download size={11} aria-hidden="true" /> Not installed
        </div>
      ) : (
        <div
          className="truncate text-[12px] font-normal"
          style={{ color: "rgba(226,232,240,0.82)", textShadow: "0 1px 2px rgba(0,0,0,0.5)" }}
        >
          {line}
        </div>
      )}
    </div>
  );
}

export function GameCard({ game, onPlay, onContextMenu, delay, launching = false }) {
  const notInstalled = game.installState === "not-installed";

  return (
    <button
      className="game-card group relative text-left"
      style={{
        aspectRatio: "2 / 3",
        borderRadius: "var(--card-radius)",
        overflow: "hidden",
        border: "1px solid var(--border)",
        background: "var(--bg-surface)",
        animation: `fadeUp 260ms ease-out both`,
        animationDelay: `${delay}ms`,
        transformOrigin: "center",
      }}
      aria-label={`${game.name}${notInstalled ? " — not installed" : ""}`}
      aria-busy={launching || undefined}
      onClick={() => {
        if (launching) return;
        onPlay(game);
      }}
      onContextMenu={(e) => {
        e.preventDefault();
        onContextMenu(game, e.clientX, e.clientY);
      }}
    >
      <Cover game={game} />
      <CardMeta game={game} />

      {/* hover layer: the primary action fades in over the artwork */}
      <div
        className="absolute inset-0 flex flex-col items-center justify-center gap-2 opacity-0 transition-opacity duration-150 group-hover:opacity-100 group-focus-visible:opacity-100"
        style={{ background: "linear-gradient(180deg, rgba(8,6,13,0.45), rgba(8,6,13,0.62))" }}
        aria-hidden="true"
      >
        <span className="btn-play" style={{ height: 36, padding: "0 18px" }}>
          {launching ? (
            <>
              <RefreshCw size={14} className="animate-spin" /> Launching…
            </>
          ) : notInstalled ? (
            <>
              <Download size={14} /> Install
            </>
          ) : (
            <>
              <Play size={14} fill="currentColor" /> Play
            </>
          )}
        </span>
      </div>

      {/* launcher badge, docked top-right on frosted glass */}
      <div className="absolute right-2 top-2 z-20">
        {game.launcher === "emulator" ? (
          <span className="inline-flex items-center gap-1.5 rounded-md bg-black/45 px-2 py-1 text-[10px] font-medium text-white/90 backdrop-blur">
            {PLATFORM_LABELS[game.platform] ?? "Emulator"}
          </span>
        ) : (
          <LauncherBadge launcher={game.displayLauncher || game.launcher} />
        )}
      </div>

      {/* top-left: favorite, backlog status, and the rest of the card state */}
      <div className="absolute left-2 top-2 z-20 flex flex-wrap items-center gap-1.5">
        {game.favorite && (
          <Heart
            size={13}
            aria-label="Favorite"
            style={{ fill: "var(--accent-color)", color: "var(--accent-color)" }}
          />
        )}
        {game.statusInfo?.status && (
          <span
            className="rounded-full px-1.5 py-0.5 text-[9.5px] font-semibold uppercase tracking-[0.08em]"
            style={{
              background: "rgba(8,6,13,0.68)",
              backdropFilter: "blur(6px)",
              color: game.statusInfo.status === "Finished" ? "var(--ok)" : "rgba(255,255,255,0.9)",
              border: "1px solid rgba(255,255,255,0.16)",
            }}
          >
            {game.statusInfo.status}
            {game.statusInfo.rating > 0 ? ` · ${game.statusInfo.rating}★` : ""}
          </span>
        )}
      </div>

      {/* download or update progress, when the launcher reports it */}
      {game.download && (
        <div
          className="absolute bottom-2 left-2 right-2 z-20 flex items-center gap-1.5 rounded-lg px-2 py-1 text-[10px] font-medium"
          style={{ background: "rgba(8,6,13,0.72)", backdropFilter: "blur(6px)", color: "#f8fafc" }}
        >
          <Download size={10} aria-hidden="true" />
          <span className="truncate">
            {game.download.status === "queued" ? "Queued" : `${game.download.percent ?? 0}%`}
          </span>
          <span className="ml-auto tabular-nums" style={{ color: "rgba(226,232,240,0.75)" }}>
            {(game.download.status || "downloading").toUpperCase()}
          </span>
        </div>
      )}
    </button>
  );
}

export function GameGrid({ games, cardWidth, onPlay, onContextMenu, launchingId = null }) {
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: `repeat(auto-fill, minmax(${cardWidth}px, 1fr))`,
        gap: 20,
      }}
    >
      {games.map((g, i) => (
        <GameCard
          key={g.id}
          game={g}
          onPlay={onPlay}
          onContextMenu={onContextMenu}
          delay={Math.min(i * 22, 300)}
          launching={launchingId === g.id}
        />
      ))}
    </div>
  );
}

export function SkeletonGrid({ cardWidth }) {
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: `repeat(auto-fill, minmax(${cardWidth}px, 1fr))`,
        gap: 20,
      }}
      aria-hidden="true"
    >
      {Array.from({ length: 12 }).map((_, i) => (
        <div key={i} className="skeleton" style={{ aspectRatio: "2 / 3", borderRadius: "var(--card-radius)" }} />
      ))}
    </div>
  );
}

export function EmptyState({ icon: Icon, title, sub, action }) {
  return (
    <div className="grid h-full min-h-[300px] place-items-center">
      <div className="anim-fade-in max-w-[340px] text-center">
        <div
          className="mx-auto mb-4 grid place-items-center rounded-2xl"
          style={{
            width: 56,
            height: 56,
            background: "var(--bg-surface)",
            border: "1px solid var(--border)",
            color: "var(--tx-3)",
            boxShadow: "var(--elev-1)",
          }}
        >
          <Icon size={22} />
        </div>
        <div className="mb-1 text-[14px] font-semibold" style={{ color: "var(--tx-1)" }}>
          {title}
        </div>
        <div className="mb-4 text-[12px] leading-relaxed" style={{ color: "var(--tx-3)" }}>
          {sub}
        </div>
        {action}
      </div>
    </div>
  );
}
