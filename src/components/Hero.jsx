import { Play, Download, RefreshCw } from "lucide-react";
import { LauncherBadge } from "../lib/brand.jsx";
import { fallbackCover } from "../lib/mock.js";
import { coverSrc } from "../lib/api.js";

/* Immersive "Continue playing" banner.
   `dark` comes from isDarkTheme(settings.theme) so the backdrop, scrim and
   CTA treatment stay high-contrast on both sides of the theme switch. */
export default function Hero({ game, onPlay, dark = true, launching = false }) {
  if (!game) return null;
  const minutes = game.playtimeMin ?? 0;
  const notInstalled = game.installState === "not-installed";
  const playedText = (() => {
    if (minutes > 0) {
      const h = Math.floor(minutes / 60);
      const m = minutes % 60;
      if (h > 0) return `${h}h ${m > 0 ? `${m}m` : "0m"} played`;
      return `${m}m played`;
    }
    return "New — never played";
  })();

  return (
    <div
      className="anim-fade-in relative mb-5 overflow-hidden"
      style={{
        borderRadius: 20,
        height: 210,
        border: "1px solid var(--border)",
        background: "var(--bg-surface)",
        boxShadow: "var(--elev-1)",
      }}
    >
      {/* ---- cinematic backdrop: blurred art + accent bloom, stacked ---- */}
      {game.coverArt ? (
        <img
          src={coverSrc(game.coverArt)}
          alt=""
          className="absolute inset-0 h-full w-full scale-110 object-cover blur-2xl"
          style={{ opacity: dark ? 0.4 : 0.3 }}
          onError={(e) => (e.currentTarget.style.display = "none")}
        />
      ) : null}
      <div
        className="absolute inset-0 scale-125 blur-3xl"
        style={{ background: fallbackCover(game.name), opacity: dark ? 0.42 : 0.24 }}
      />
      <div
        className="absolute inset-0"
        style={{
          background:
            "linear-gradient(115deg, color-mix(in srgb, var(--accent) 30%, transparent) 0%, transparent 58%)",
        }}
      />
      {/* readability scrim: dark sinks into black, light lifts into white */}
      <div
        className="absolute inset-0"
        style={{
          background: dark
            ? "linear-gradient(90deg, rgba(8,6,13,0.94) 0%, rgba(8,6,13,0.72) 42%, rgba(8,6,13,0.28) 100%), linear-gradient(180deg, transparent 34%, rgba(8,6,13,0.86) 100%)"
            : "linear-gradient(90deg, rgba(255,255,255,0.94) 0%, rgba(255,255,255,0.76) 42%, rgba(255,255,255,0.34) 100%), linear-gradient(180deg, transparent 34%, rgba(246,247,251,0.9) 100%)",
        }}
      />

      <div className="relative flex h-full flex-col justify-end p-6">
        <div className="mb-2 flex items-center gap-2.5">
          {/* status pill */}
          <span
            className="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-[10px] font-semibold uppercase tracking-[0.18em]"
            style={{
              color: "var(--tx-2)",
              background: dark ? "rgba(8,6,13,0.55)" : "rgba(255,255,255,0.85)",
              border: "1px solid var(--border)",
              backdropFilter: "blur(8px)",
            }}
          >
            <span
              className="h-1.5 w-1.5 rounded-full"
              style={{ background: "var(--accent-color)", boxShadow: "0 0 8px var(--accent-glow)" }}
            />
            Continue playing
          </span>
          <LauncherBadge launcher={game.displayLauncher || game.launcher} size="lg" />
          {game.playedLast && (
            <span className="text-[11px] font-medium" style={{ color: "var(--tx-3)" }}>
              · {game.playedLast}
            </span>
          )}
        </div>

        <div className="flex items-end gap-6">
          <div className="min-w-0">
            <h2
              className="mb-1 truncate text-[30px] font-bold leading-tight"
              style={{ color: "var(--tx-1)", letterSpacing: "-0.02em" }}
              title={game.name}
            >
              {game.name}
            </h2>
            <div className="text-[12px] font-medium" style={{ color: "var(--tx-2)" }}>
              {notInstalled ? "Not installed — clicking installs it through Steam" : playedText}
            </div>
          </div>
          <div className="mb-1 ml-auto flex shrink-0 items-center gap-2.5">
            <button
              className="btn-play"
              onClick={() => onPlay(game)}
              disabled={launching}
              aria-busy={launching || undefined}
            >
              {launching ? (
                <>
                  <RefreshCw size={15} className="animate-spin" /> LAUNCHING
                </>
              ) : notInstalled ? (
                <>
                  <Download size={15} /> INSTALL
                </>
              ) : (
                <>
                  <Play size={15} fill="currentColor" /> PLAY
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
