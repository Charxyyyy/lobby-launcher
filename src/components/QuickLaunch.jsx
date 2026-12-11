import { useEffect, useMemo, useRef, useState } from "react";
import { Search, CornerDownLeft, Star } from "lucide-react";
import { LauncherBadge } from "../lib/brand.jsx";

/* Quick launch: Ctrl+Space anywhere in Lobby opens this, you type a few
   letters and Enter starts the game. Favorites come first, then whatever you
   played most recently — the same order the shelf uses. */

export default function QuickLaunch({ games, favorites = [], onClose, onLaunch }) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const inputRef = useRef(null);

  useEffect(() => {
    inputRef.current?.focus();

    // Escape closes from anywhere, like the app's other dialogs — the arrows
    // and Enter below stay on the dialog so they only act on the list.
    const onKey = (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const results = useMemo(() => {
    const q = query.trim().toLowerCase();
    const fav = new Set(favorites);
    return games
      // an owned-but-uninstalled title can't be started, so it isn't offered
      .filter((g) => g.installState !== "not-installed")
      .filter((g) => !q || g.name.toLowerCase().includes(q))
      .sort(
        (a, b) =>
          Number(fav.has(b.id)) - Number(fav.has(a.id)) ||
          (b.lastPlayedEpoch ?? 0) - (a.lastPlayedEpoch ?? 0)
      )
      .slice(0, 8);
  }, [games, favorites, query]);

  useEffect(() => {
    setActive(0);
  }, [query]);

  const onKeyDown = (event) => {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive((i) => Math.min(i + 1, Math.max(0, results.length - 1)));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive((i) => Math.max(i - 1, 0));
    } else if (event.key === "Enter") {
      const game = results[active];
      if (game) {
        event.preventDefault();
        onLaunch(game);
      }
    }
  };

  return (
    <div
      className="anim-fade-in fixed inset-0 z-[60] flex justify-center px-4"
      style={{ background: "rgba(4,3,8,0.55)", paddingTop: "12vh" }}
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Quick launch"
        className="anim-dialog h-fit w-[520px] max-w-full overflow-hidden rounded-2xl shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
        onKeyDown={onKeyDown}
      >
        <div
          className="flex items-center gap-2.5 px-4 py-3"
          style={{ borderBottom: "1px solid var(--border)" }}
        >
          <Search size={15} style={{ color: "var(--tx-3)" }} aria-hidden="true" />
          <input
            ref={inputRef}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Launch a game…"
            spellCheck="false"
            aria-label="Search your library to launch a game"
            className="h-6 min-w-0 flex-1 bg-transparent text-[13px] outline-none placeholder:text-tx-3"
            style={{ color: "var(--tx-1)" }}
          />
          <kbd
            className="rounded-md px-1.5 py-0.5 text-[10px]"
            style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-3)" }}
          >
            Esc
          </kbd>
        </div>

        {results.length === 0 ? (
          <div className="px-4 py-6 text-center text-[12px]" style={{ color: "var(--tx-3)" }}>
            {query.trim() ? `Nothing matches “${query.trim()}”.` : "No installed games to launch yet."}
          </div>
        ) : (
          <ul className="max-h-[46vh] overflow-y-auto p-1.5" role="listbox" aria-label="Games">
            {results.map((game, index) => {
              const selected = index === active;
              const isFavorite = favorites.includes(game.id);
              return (
                <li key={game.id}>
                  <button
                    type="button"
                    role="option"
                    aria-selected={selected}
                    onMouseEnter={() => setActive(index)}
                    onClick={() => onLaunch(game)}
                    className="flex w-full items-center gap-2.5 rounded-lg px-2.5 py-2 text-left"
                    style={{
                      background: selected ? "color-mix(in srgb, var(--accent) 16%, transparent)" : "transparent",
                    }}
                  >
                    <span className="min-w-0 flex-1 truncate text-[13px] font-medium" style={{ color: "var(--tx-1)" }}>
                      {isFavorite && (
                        <Star
                          size={11}
                          aria-hidden="true"
                          style={{ display: "inline", marginRight: 6, fill: "var(--accent-text)", color: "var(--accent-text)" }}
                        />
                      )}
                      {game.name}
                    </span>
                    <LauncherBadge launcher={game.displayLauncher || game.launcher} />
                  </button>
                </li>
              );
            })}
          </ul>
        )}

        <div
          className="flex items-center gap-3 px-4 py-2 text-[10.5px]"
          style={{ borderTop: "1px solid var(--border)", color: "var(--tx-3)" }}
        >
          <span className="inline-flex items-center gap-1">
            <CornerDownLeft size={11} aria-hidden="true" /> Launch
          </span>
          <span>↑ ↓ to choose</span>
          <span>Ctrl+Space to reopen</span>
        </div>
      </div>
    </div>
  );
}
