import { useMemo, useRef, useState } from "react";
import { Clock, Trophy, Download, CalendarDays } from "lucide-react";
import { api, coverSrc } from "../lib/api.js";
import { fallbackCover } from "../lib/mock.js";

/* Stats — playtime per week, the most played shelf, and a yearly recap that
   can be saved as an image.

   Weekly figures come from sessions Lobby itself recorded (the app knows when
   a game it started is running). Totals for the "most played" list come from
   the same playtime the cards show. Nothing here is estimated or extrapolated:
   a week with no recorded sessions is drawn as empty. */

const WEEKS = 12;
const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

function startOfWeek(ms) {
  const date = new Date(ms);
  const day = (date.getDay() + 6) % 7; // Monday first
  date.setHours(0, 0, 0, 0);
  date.setDate(date.getDate() - day);
  return date.getTime();
}

function fmtHours(minutes) {
  const hours = minutes / 60;
  if (minutes <= 0) return "0h";
  if (hours < 10) return `${hours.toFixed(1)}h`;
  return `${Math.round(hours)}h`;
}

export default function StatsPage({ games, sessions, onToast }) {
  const [busy, setBusy] = useState(false);
  const canvasRef = useRef(null);

  const weekly = useMemo(() => {
    const thisWeek = startOfWeek(Date.now());
    const buckets = Array.from({ length: WEEKS }, (_, i) => ({
      start: thisWeek - (WEEKS - 1 - i) * WEEK_MS,
      minutes: 0,
    }));
    for (const session of sessions) {
      const index = buckets.findIndex((b) => session.startedAt >= b.start && session.startedAt < b.start + WEEK_MS);
      if (index >= 0) buckets[index].minutes += session.minutes;
    }
    const peak = Math.max(1, ...buckets.map((b) => b.minutes));
    return { buckets, peak };
  }, [sessions]);

  const mostPlayed = useMemo(
    () =>
      [...games]
        .filter((g) => (g.playtimeMin ?? 0) > 0)
        .sort((a, b) => (b.playtimeMin ?? 0) - (a.playtimeMin ?? 0))
        .slice(0, 6),
    [games]
  );

  const recap = useMemo(() => {
    const year = new Date().getFullYear();
    const yearStart = new Date(year, 0, 1).getTime();
    const inYear = sessions.filter((s) => s.startedAt >= yearStart);
    const minutes = inYear.reduce((sum, s) => sum + s.minutes, 0);
    const byGame = new Map();
    for (const session of inYear) byGame.set(session.gameId, (byGame.get(session.gameId) ?? 0) + session.minutes);
    const top = [...byGame.entries()].sort((a, b) => b[1] - a[1])[0];
    const topGame = top ? games.find((g) => g.id === top[0]) : null;
    return {
      year,
      minutes,
      gamesPlayed: byGame.size,
      topName: topGame?.name ?? null,
      topMinutes: top ? top[1] : 0,
      sessions: inYear.length,
    };
  }, [games, sessions]);

  const weeksWithPlay = weekly.buckets.filter((b) => b.minutes > 0).length;

  /* The recap image is drawn here, in the webview, so what gets saved is
     exactly what is on screen — then handed to the backend to write to disk.
     The card follows the active accent, like the rest of the app. */
  const paintRecap = () => {
    const canvas = canvasRef.current;
    if (!canvas) return null;
    const accent =
      getComputedStyle(document.documentElement).getPropertyValue("--accent-color").trim() || "#C6F24E";
    const ctx = canvas.getContext("2d");
    const { width: W, height: H } = canvas;

    ctx.clearRect(0, 0, W, H);
    ctx.fillStyle = "#0B0D10";
    ctx.fillRect(0, 0, W, H);

    ctx.fillStyle = accent;
    ctx.fillRect(64, 64, 8, H - 128);

    ctx.fillStyle = "#F4F4F0";
    ctx.font = "700 34px Inter, Segoe UI, sans-serif";
    ctx.fillText("LOBBY", 104, 118);
    ctx.fillStyle = "#b8b0cc";
    ctx.font = "400 20px Inter, Segoe UI, sans-serif";
    ctx.fillText(`${recap.year} recap`, 104, 152);

    ctx.fillStyle = "#F4F4F0";
    ctx.font = "800 148px Inter, Segoe UI, sans-serif";
    ctx.fillText(String(Math.round(recap.minutes / 60)), 100, 342);
    ctx.fillStyle = "#b8b0cc";
    ctx.font = "500 26px Inter, Segoe UI, sans-serif";
    ctx.fillText("hours played", 106, 388);

    ctx.fillStyle = "#F4F4F0";
    ctx.font = "600 34px Inter, Segoe UI, sans-serif";
    ctx.fillText(`${recap.gamesPlayed} games played`, 104, 472);

    if (recap.topName) {
      ctx.fillStyle = "#b8b0cc";
      ctx.font = "400 24px Inter, Segoe UI, sans-serif";
      ctx.fillText(`Most time: ${recap.topName} (${fmtHours(recap.topMinutes)})`, 104, 514);
    }

    ctx.fillStyle = "#7d7592";
    ctx.font = "400 18px Inter, Segoe UI, sans-serif";
    ctx.fillText("Sessions recorded by Lobby on this PC", 104, H - 72);
    return canvas;
  };

  const saveRecap = async () => {
    const canvas = paintRecap();
    if (!canvas) return;
    setBusy(true);
    try {
      const png = canvas.toDataURL("image/png");
      if (api.isTauri) {
        const saved = await api.savePng(png, `lobby-${recap.year}-recap.png`);
        if (saved) onToast?.(`Recap saved to ${saved}`);
      } else {
        const link = document.createElement("a");
        link.href = png;
        link.download = `lobby-${recap.year}-recap.png`;
        link.click();
        onToast?.("Recap downloaded");
      }
    } catch (error) {
      console.error(error);
      onToast?.("Couldn't save the recap image");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="anim-fade-in flex flex-col gap-6 pb-8">
      <section>
        <div className="mb-3 flex items-center justify-between">
          <div>
            <div className="text-[12px] font-semibold" style={{ color: "var(--tx-1)" }}>
              Playtime per week
            </div>
            <div className="mt-0.5 text-[11px]" style={{ color: "var(--tx-3)" }}>
              Sessions Lobby started or watched — the last {WEEKS} weeks.
            </div>
          </div>
          <span className="text-[11px]" style={{ color: "var(--tx-3)" }}>
            {weeksWithPlay} of {WEEKS} weeks
          </span>
        </div>

        <div
          className="rounded-xl p-4"
          style={{ background: "var(--bg-surface)", border: "1px solid var(--border)" }}
        >
          {sessions.length === 0 ? (
            <div className="flex flex-col items-center gap-1 py-6 text-center">
              <CalendarDays size={18} style={{ color: "var(--tx-3)" }} />
              <div className="text-[12px] font-medium" style={{ color: "var(--tx-2)" }}>
                No sessions recorded yet
              </div>
              <div className="max-w-[42ch] text-[11px] leading-relaxed" style={{ color: "var(--tx-3)" }}>
                Lobby counts a game's running time while it is open. Play something from here and this fills in —
                nothing is guessed from your total playtime.
              </div>
            </div>
          ) : (
            <div className="flex h-[132px] items-end gap-1.5">
              {weekly.buckets.map((bucket) => {
                const height = Math.max(3, Math.round((bucket.minutes / weekly.peak) * 100));
                const isCurrent = bucket.start === weekly.buckets[weekly.buckets.length - 1].start;
                const label = new Date(bucket.start).toLocaleDateString(undefined, { day: "numeric", month: "short" });
                return (
                  <div key={bucket.start} className="group flex min-w-0 flex-1 flex-col items-center gap-1.5">
                    <div className="flex w-full flex-1 items-end">
                      <div
                        title={`${label}: ${fmtHours(bucket.minutes)}`}
                        className="w-full rounded-t-[3px] transition-all duration-200"
                        style={{
                          height: `${height}%`,
                          background:
                            bucket.minutes > 0
                              ? isCurrent
                                ? "var(--accent-ring)"
                                : "color-mix(in srgb, var(--accent-ring) 55%, transparent)"
                              : "var(--bg-3)",
                        }}
                      />
                    </div>
                    <span
                      className="truncate text-[9.5px]"
                      style={{ color: isCurrent ? "var(--tx-2)" : "var(--tx-3)", maxWidth: "100%" }}
                    >
                      {label}
                    </span>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </section>

      <section className="grid gap-4 md:grid-cols-2">
        <div
          className="rounded-xl p-4"
          style={{ background: "var(--bg-surface)", border: "1px solid var(--border)" }}
        >
          <div className="mb-3 flex items-center gap-1.5 text-[12px] font-semibold" style={{ color: "var(--tx-1)" }}>
            <Trophy size={13} style={{ color: "var(--accent-text)" }} /> Most played
          </div>
          {mostPlayed.length === 0 ? (
            <div className="text-[11.5px]" style={{ color: "var(--tx-3)" }}>
              Playtime appears here once your launchers report it.
            </div>
          ) : (
            <ol className="space-y-2">
              {mostPlayed.map((game, index) => (
                <li key={game.id} className="flex items-center gap-2.5">
                  <span className="w-3 text-[10.5px]" style={{ color: "var(--tx-3)" }}>
                    {index + 1}
                  </span>
                  <div
                    className="h-9 w-6 shrink-0 overflow-hidden rounded"
                    style={{ background: fallbackCover(game.name), border: "1px solid var(--border)" }}
                  >
                    {game.coverArt ? (
                      <img src={coverSrc(game.coverArt)} alt="" className="h-full w-full object-cover" loading="lazy" />
                    ) : null}
                  </div>
                  <span className="min-w-0 flex-1 truncate text-[12px]" style={{ color: "var(--tx-2)" }} title={game.name}>
                    {game.name}
                  </span>
                  <span className="text-[11px] tabular-nums" style={{ color: "var(--tx-1)" }}>
                    {fmtHours(game.playtimeMin ?? 0)}
                  </span>
                </li>
              ))}
            </ol>
          )}
        </div>

        <div
          className="rounded-xl p-4"
          style={{ background: "var(--bg-surface)", border: "1px solid var(--border)" }}
        >
          <div className="mb-1 flex items-center gap-1.5 text-[12px] font-semibold" style={{ color: "var(--tx-1)" }}>
            <Clock size={13} style={{ color: "var(--accent-text)" }} /> {recap.year} recap
          </div>
          <div className="text-[11px]" style={{ color: "var(--tx-3)" }}>
            Built from recorded sessions this year.
          </div>

          <div className="mt-3 flex items-end gap-4">
            <div>
              <div className="text-[26px] font-bold leading-none tabular-nums" style={{ color: "var(--tx-1)" }}>
                {Math.round(recap.minutes / 60)}
              </div>
              <div className="mt-1 text-[10.5px] uppercase tracking-[0.14em]" style={{ color: "var(--tx-3)" }}>
                hours
              </div>
            </div>
            <div className="pb-1">
              <div className="text-[13px] font-semibold tabular-nums" style={{ color: "var(--tx-1)" }}>
                {recap.gamesPlayed}
              </div>
              <div className="text-[10.5px]" style={{ color: "var(--tx-3)" }}>
                games played
              </div>
            </div>
          </div>

          <div className="mt-3 text-[11.5px]" style={{ color: "var(--tx-2)" }}>
            {recap.topName ? (
              <>
                Most time went to <strong style={{ color: "var(--tx-1)" }}>{recap.topName}</strong> (
                {fmtHours(recap.topMinutes)}).
              </>
            ) : (
              "No sessions recorded this year yet."
            )}
          </div>

          <button className="btn-ghost mt-3" onClick={saveRecap} disabled={busy || recap.sessions === 0}>
            <Download size={13} /> {busy ? "Saving…" : "Save recap as image"}
          </button>
        </div>
      </section>

      {/* off-screen canvas the recap PNG is drawn on */}
      <canvas ref={canvasRef} width={1200} height={630} className="hidden" aria-hidden="true" />
    </div>
  );
}
