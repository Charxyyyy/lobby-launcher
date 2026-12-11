import { useEffect, useMemo, useState } from "react";
import { FolderOpen, Gamepad } from "lucide-react";
import { GameGrid, EmptyState } from "./GameGrid.jsx";
import { PLATFORM_LABELS } from "../lib/brand.jsx";

/* The emulator shelf: console games only, split by console.

   ROMs are ordinary library entries (launcher: "emulator"), so the cards,
   launch path, tags and favorites all work unchanged — this page just gives
   them their own place with console filters, which a mixed shelf buries. */

function formatSize(bytes) {
  if (!bytes) return null;
  const gb = bytes / 1024 ** 3;
  if (gb >= 1) return `${gb.toFixed(1)} GB`;
  return `${Math.max(1, Math.round(bytes / 1024 ** 2))} MB`;
}

export default function EmulatorsPage({ games, onPlay, onContextMenu, launchingId, onOpenSettings, cardSize = 196 }) {
  const [platform, setPlatform] = useState("all");

  const roms = useMemo(
    () => games.filter((g) => g.launcher === "emulator" && !g.hidden),
    [games]
  );

  const consoles = useMemo(() => {
    const counts = new Map();
    for (const game of roms) {
      const key = game.platform ?? "other";
      counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    return [...counts.entries()]
      .map(([id, count]) => ({ id, count, label: PLATFORM_LABELS[id] ?? "Other" }))
      .sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
  }, [roms]);

  // A folder can be removed from Settings while its console is selected; drop
  // the filter instead of leaving the page on a console that no longer exists.
  useEffect(() => {
    if (platform !== "all" && !consoles.some((c) => c.id === platform)) setPlatform("all");
  }, [consoles, platform]);

  const shown = platform === "all" ? roms : roms.filter((g) => (g.platform ?? "other") === platform);
  const totalBytes = roms.reduce((sum, game) => sum + (game.installSizeBytes ?? 0), 0);


  return (
    <div className="anim-fade-in flex flex-col gap-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <div className="text-[11px] font-medium uppercase tracking-[0.12em]" style={{ color: "var(--tx-3)" }}>
            Console games
          </div>
          <div className="mt-1 text-[13px]" style={{ color: "var(--tx-2)" }}>
            {roms.length === 0
              ? "Nothing scanned yet"
              : `${roms.length} game${roms.length === 1 ? "" : "s"} across ${consoles.length} console${
                  consoles.length === 1 ? "" : "s"
                }`}
            {totalBytes > 0 && roms.length > 0 ? ` · ${formatSize(totalBytes)}` : ""}
          </div>
        </div>
        <button className="btn-ghost" onClick={onOpenSettings}>
          <FolderOpen size={13} /> ROM folders
        </button>
      </div>

      <div className="text-[11px] leading-relaxed" style={{ color: "var(--tx-3)" }}>
        Box art comes from the libretro thumbnail database — a card with no match falls back to
        <span style={{ color: "var(--tx-2)" }}> &lt;game&gt;.png</span> next to the ROM, then to a gradient.
        Right-click any card to pick your own.
      </div>

      {consoles.length > 1 && (
        <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="Filter by console">
          <button
            className="chip"
            data-active={platform === "all"}
            aria-pressed={platform === "all"}
            onClick={() => setPlatform("all")}
          >
            All consoles
          </button>
          {consoles.map((console) => (
            <button
              key={console.id}
              className="chip"
              data-active={platform === console.id}
              aria-pressed={platform === console.id}
              onClick={() => setPlatform(console.id)}
            >
              {console.label}
              <span className="ml-1 text-[10px]" style={{ color: "var(--tx-3)" }}>
                {console.count}
              </span>
            </button>
          ))}
        </div>
      )}

      {shown.length > 0 ? (
        <GameGrid
          games={shown}
          cardWidth={cardSize}
          onPlay={onPlay}
          onContextMenu={onContextMenu}
          launchingId={launchingId}
        />
      ) : (
        <EmptyState
          icon={Gamepad}
          title={roms.length === 0 ? "No console games yet" : "Nothing on this console"}
          sub={
            roms.length === 0
              ? "Add the folder that holds your ROMs in Settings → Emulators and pick its console. Lobby launches the emulator you already installed — it never downloads one."
              : "Pick another console, or add a folder for this one."
          }
          action={
            <button className="btn-ghost" onClick={onOpenSettings}>
              <FolderOpen size={13} /> Open emulator settings
            </button>
          }
        />
      )}
    </div>
  );
}
