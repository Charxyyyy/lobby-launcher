import { useEffect, useRef } from "react";
import { Play, Heart, FolderOpen, EyeOff, Image, Info, Trash2, Tags, Star } from "lucide-react";

export default function ContextMenu({ menu, onClose, actions }) {
  const ref = useRef(null);

  useEffect(() => {
    if (!menu) return;

    const listItems = () =>
      Array.from(ref.current?.querySelectorAll('[role="menuitem"]') ?? []);

    // focus the first action so the menu can be driven from the keyboard
    const raf = requestAnimationFrame(() => listItems()[0]?.focus());

    const close = (e) => {
      if (ref.current && !ref.current.contains(e.target)) onClose();
    };
    const onKey = (e) => {
      if (e.key === "Escape") {
        onClose();
        return;
      }
      const items = listItems();
      if (!items.length) return;
      const index = items.indexOf(document.activeElement);
      if (e.key === "ArrowDown") {
        e.preventDefault();
        items[(index + 1) % items.length].focus();
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        items[(index - 1 + items.length) % items.length].focus();
      } else if (e.key === "Home") {
        e.preventDefault();
        items[0].focus();
      } else if (e.key === "End") {
        e.preventDefault();
        items[items.length - 1].focus();
      }
    };

    window.addEventListener("mousedown", close);
    window.addEventListener("keydown", onKey);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("mousedown", close);
      window.removeEventListener("keydown", onKey);
    };
  }, [menu, onClose]);

  if (!menu) return null;
  const { x, y, game } = menu;
  const vh = window.innerHeight;
  const flipped = y + 260 > vh;

  const item = (icon, label, fn) => (
    <button
      key={typeof label === "string" ? label : undefined}
      role="menuitem"
      tabIndex={-1}
      onClick={() => {
        fn?.(game);
        onClose();
      }}
      className="flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-left text-[12px] text-tx-2 transition-colors hover:bg-accent/15 hover:text-tx-1 focus-visible:bg-accent/15 focus-visible:text-tx-1 focus-visible:outline-none"
    >
      {icon}
      {label}
    </button>
  );

  const divider = (key) => (
    <div key={key} className="mx-2 my-1 border-t" style={{ borderColor: "var(--border)" }} />
  );

  return (
    <div
      ref={ref}
      role="menu"
      aria-label={`Actions for ${game.name}`}
      className="glass anim-dialog fixed z-50 w-52 rounded-xl p-1.5 shadow-2xl"
      style={{
        left: Math.min(x, window.innerWidth - 224),
        top: flipped ? undefined : y,
        bottom: flipped ? vh - y : undefined,
        background: "color-mix(in srgb, var(--bg-2) 92%, transparent)",
      }}
    >
      {item(<Play size={14} />, "Play", actions.play)}
      {item(
        <Heart size={14} style={game.favorite ? { fill: "currentColor", color: "var(--accent-text)" } : undefined} />,
        game.favorite ? "Unfavorite" : "Favorite",
        actions.favorite
      )}
      {item(<Tags size={14} />, "Collections & tags…", actions.organize)}
      {item(<Star size={14} />, "Status & notes…", actions.status)}
      {divider("d1")}
      {item(<FolderOpen size={14} />, "Open install folder", actions.openFolder)}
      {item(<Image size={14} />, "Change cover", actions.changeCover)}
      {item(<Info size={14} />, "Properties", actions.properties)}
      {divider("d2")}
      {item(
        <Trash2 size={14} style={{ color: "var(--bad)" }} />,
        <span style={{ color: "var(--bad)" }}>Uninstall</span>,
        actions.uninstall ?? actions.delete
      )}
      {item(<EyeOff size={14} />, "Hide", actions.hide)}
    </div>
  );
}
