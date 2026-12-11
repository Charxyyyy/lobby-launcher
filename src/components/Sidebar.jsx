import { Gamepad2, History, Download, Settings, PanelLeftClose, PanelLeftOpen, Radar, BarChart3, Gamepad } from "lucide-react";
import markDark from "../assets/brand/lobby-mark-dark.svg";
import markLight from "../assets/brand/lobby-mark-light.svg";
import markSmallDark from "../assets/brand/lobby-mark-small-dark.svg";
import markSmallLight from "../assets/brand/lobby-mark-small-light.svg";

const NAV = [
  { id: "library", label: "Library", icon: Gamepad2 },
  { id: "recent", label: "Recent", icon: History },
  { id: "downloads", label: "Downloads", icon: Download },
  { id: "emulators", label: "Emulators", icon: Gamepad },
  { id: "stats", label: "Stats", icon: BarChart3 },
  { id: "settings", label: "Settings", icon: Settings },
];

// button height (h-10 = 40px) + gap-1 (4px) — the pill's travel distance
const PITCH = 44;

/* Brand mark: white + lime on a dark theme, ink + lime on a light theme.
   The wordmark is text so it inherits the theme's primary tone. */
function Logo({ collapsed, dark }) {
  if (!collapsed) {
    return (
      <div className="flex h-[76px] items-center gap-2.5 px-3 py-2">
        <img
          src={dark ? markDark : markLight}
          alt="Lobby game launcher"
          width={34}
          height={34}
          className="block shrink-0"
        />
        <span className="flex flex-col leading-none">
          <span className="text-[17px] font-extrabold tracking-[0.16em] text-tx-1">LOBBY</span>
          <span className="mt-1 text-[8px] font-semibold uppercase tracking-[0.34em] text-tx-3">
            Launcher
          </span>
        </span>
      </div>
    );
  }

  return (
    <div className="flex justify-center px-2 py-4">
      <div
        className="grid shrink-0 place-items-center rounded-xl"
        style={{
          width: 36,
          height: 36,
          background: "var(--bg-2)",
          border: "1px solid var(--border)",
          boxShadow: "0 0 18px var(--accent-glow)",
        }}
      >
        <img
          src={dark ? markSmallDark : markSmallLight}
          alt="Lobby"
          width={22}
          height={22}
          style={{ display: "block" }}
        />
      </div>
    </div>
  );
}

function timeAgo(date) {
  const s = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
  if (s < 60) return `${s}s ago`;
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  return `${Math.floor(s / 3600)}h ago`;
}

export default function Sidebar({
  section,
  onNav,
  collapsed,
  onCollapse,
  scanning,
  scanLabel,
  lastScan,
  scanSummary,
  dark,
}) {
  const activeIndex = Math.max(0, NAV.findIndex((n) => n.id === section));
  const hasGames = scanSummary?.count > 0;

  return (
    <aside
      className="glass z-20 flex h-full shrink-0 flex-col transition-[width] duration-200"
      style={{ width: collapsed ? 72 : 240, borderRadius: 0, borderWidth: "0 1px 0 0" }}
    >
      <Logo collapsed={collapsed} dark={dark} />

      <nav className={`mt-2 ${collapsed ? "px-2.5" : "px-3"}`} aria-label="Sections">
        <div className="relative flex flex-col gap-1">
          {/* sliding accent pill — one element that glides between items */}
          <span
            aria-hidden="true"
            className="pointer-events-none absolute left-0 w-full"
            style={{
              top: 0,
              height: 40,
              borderRadius: 12,
              transform: `translateY(${activeIndex * PITCH}px)`,
              transition: "transform 280ms cubic-bezier(0.32, 0.72, 0, 1)",
              background: "color-mix(in srgb, var(--accent-color) 16%, transparent)",
              boxShadow:
                "0 0 18px -4px var(--accent-glow), inset 0 0 0 1px color-mix(in srgb, var(--accent-color) 24%, transparent)",
            }}
          />
          {NAV.map(({ id, label, icon: Icon }) => {
            const active = section === id;
            return (
              <button
                key={id}
                onClick={() => onNav(id)}
                title={collapsed ? label : undefined}
                aria-current={active ? "page" : undefined}
                className={`group relative flex h-10 items-center gap-3 rounded-xl text-[13px] font-medium transition-colors duration-150 ${
                  collapsed ? "justify-center" : "px-3"
                } ${
                  active ? "text-tx-1" : "text-tx-2 hover:text-tx-1"
                }`}
              >
                                  <Icon
                  size={18}
                  strokeWidth={2}
                  className="shrink-0"
                  style={active ? { color: "var(--accent-text)" } : undefined}
                />
                {!collapsed && label}
              </button>
            );
          })}
        </div>
      </nav>

      <div className="mt-auto flex flex-col gap-2" style={{ padding: collapsed ? "0 10px" : "0 12px 12px" }}>
        <button
          onClick={onCollapse}
          className="btn-ghost mt-6 justify-center"
          title={collapsed ? "Expand sidebar" : "Collapse sidebar"}
          aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        >
          {collapsed ? <PanelLeftOpen size={14} /> : <PanelLeftClose size={14} />}
          {!collapsed && "Collapse"}
        </button>

        {/* footer status widget */}
        {!collapsed && (
          <div
            className="rounded-xl border p-3"
            style={{ borderColor: "var(--border)", background: "var(--bg-surface)", boxShadow: "var(--elev-1)" }}
          >
            {scanning ? (
              <div className="anim-fade-in" role="status" aria-live="polite">
                <div className="flex items-center gap-2 text-[11px] font-medium text-tx-1">
                  <Radar size={13} style={{ color: "var(--accent-text)" }} />
                  {scanLabel || "Scanning…"}
                </div>
                {/* indeterminate bar: animated sweep, not fake progress */}
                <div className="mt-2 h-1 overflow-hidden rounded-full" style={{ background: "var(--bg-3)" }}>
                  <div
                    className="h-full w-1/3 rounded-full"
                    style={{
                      background:
                        "linear-gradient(90deg, transparent, var(--accent-color), transparent)",
                      backgroundSize: "200% 100%",
                      animation: "pulseShimmer 1.2s linear infinite",
                    }}
                  />
                </div>
              </div>
            ) : (
              <div className="flex flex-col gap-1.5 text-[11px]" style={{ color: "var(--tx-3)" }}>
                <div className="flex items-center gap-2 font-medium" style={{ color: "var(--tx-2)" }}>
                  <span
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{
                      background: hasGames ? "var(--ok)" : "var(--tx-3)",
                      boxShadow: hasGames ? "0 0 8px var(--ok)" : "none",
                    }}
                  />
                  {lastScan ? `Last scan: ${timeAgo(lastScan)}` : "Not scanned yet"}
                </div>
                {hasGames && (
                  <div className="pl-4 text-tx-3">
                    {scanSummary.count} games · {scanSummary.found} launchers
                  </div>
                )}
              </div>
            )}
          </div>
        )}
        {collapsed && scanning && (
          <Radar
            size={14}
            className="mx-auto animate-spin"
            style={{ color: "var(--accent-text)" }}
            aria-label="Scanning"
          />
        )}
      </div>
    </aside>
  );
}
