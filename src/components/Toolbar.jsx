import { Search, SlidersHorizontal, RefreshCw, Layers, Tag, Circle } from "lucide-react";

export function SearchInput({ value, onChange, placeholder }) {
  return (
    <div className="search-box relative">
      <Search
        size={14}
        className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2"
        style={{ color: "var(--tx-3)" }}
        aria-hidden="true"
      />
      <input
        id="library-search"
        type="search"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder ?? "Search games…"}
        spellCheck="false"
        aria-label="Search games"
        className="h-9 w-full rounded-xl pl-8 pr-16 text-[12px] outline-none sm:w-64"
        style={{ background: "var(--bg-surface)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
      />
      {!value && (
        <kbd
          className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 rounded-md px-1.5 py-0.5 text-[10px] font-medium"
          style={{
            background: "var(--bg-3)",
            color: "var(--tx-3)",
            border: "1px solid var(--border)",
            boxShadow: "0 1px 0 rgba(0,0,0,0.12)",
          }}
        >
          Ctrl+F
        </kbd>
      )}
    </div>
  );
}

const FILTERS = ["All", "Steam", "Epic", "GOG", "Xbox", "Battle.net", "Ubisoft", "EA", "Rockstar", "Wargaming", "Riot", "Emulators", "Other", "Installed", "Not installed", "Favorites", "Recent", "Unplayed", "Under 2h", "Recently added"];

/* `extras` are the user's own shelves: collections and tags. They toggle the
   same way as the built-in filters, so one selection state drives everything. */
export function FilterChips({ activeSet, onToggle, extras = [] }) {
  return (
    <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="Filter library">
      {FILTERS.map((f) => (
        <button
          key={f}
          className="chip"
          data-active={f === "All" ? activeSet.size === 0 : activeSet.has(f)}
          aria-pressed={f === "All" ? activeSet.size === 0 : activeSet.has(f)}
          onClick={() => onToggle(f)}
        >
          {f}
        </button>
      ))}
      {extras.length > 0 && (
        <span className="mx-1 h-4 w-px" style={{ background: "var(--border)" }} aria-hidden="true" />
      )}
      {extras.map(({ key, label, kind }) => (
        <button
          key={key}
          className="chip"
          data-active={activeSet.has(key)}
          aria-pressed={activeSet.has(key)}
          onClick={() => onToggle(key)}
          title={
            kind === "collection" ? `Collection: ${label}` : kind === "status" ? `Status: ${label}` : `Tag: ${label}`
          }
        >
          {kind === "collection" ? (
            <Layers size={11} aria-hidden="true" />
          ) : kind === "status" ? (
            <Circle size={11} aria-hidden="true" />
          ) : (
            <Tag size={11} aria-hidden="true" />
          )}
          {label}
        </button>
      ))}
    </div>
  );
}

export function SortSelect({ value, onChange }) {
  const opts = [
    ["name", "Name"],
    ["lastPlayed", "Last played"],
    ["playtime", "Playtime"],
  ];
  return (
    <div
      className="glass relative flex h-8 items-center gap-2 rounded-lg px-2.5 text-[12px]"
      style={{ color: "var(--tx-1)" }}
    >
      <SlidersHorizontal size={13} aria-hidden="true" />
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        aria-label="Sort library"
        className="cursor-pointer bg-transparent pr-1 text-[12px] outline-none [&>option]:bg-bg-2"
        style={{ color: "var(--tx-1)" }}
      >
        {opts.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </div>
  );
}

export function SizeSlider({ value, onChange }) {
  return (
    <div className="glass flex h-8 items-center gap-2 rounded-lg px-3" title="Card size" style={{ color: "var(--tx-2)" }}>
      <span className="text-[10px]">S</span>
      <input
        type="range"
        min={150}
        max={280}
        step={10}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
        aria-label="Card size"
        className="w-20"
      />
      <span className="text-[10px]">L</span>
    </div>
  );
}

export function ScanButton({ scanning, onClick }) {
  return (
    <button className="btn-ghost shrink-0" onClick={onClick} disabled={scanning} aria-busy={scanning || undefined}>
      <RefreshCw
        size={13}
        className={scanning ? "animate-spin" : ""}
        style={{ color: scanning ? "var(--accent-color)" : undefined }}
      />
      {scanning ? "Scanning…" : "Scan for games"}
    </button>
  );
}
