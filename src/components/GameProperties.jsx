import { useEffect, useRef, useState } from "react";
import {
  X, FolderOpen, Trash2, RotateCcw, Image as ImageIcon,
  Clock, MapPin, TerminalSquare, Check,
} from "lucide-react";
import { LauncherBadge, LABELS } from "../lib/brand.jsx";
import { coverSrc } from "../lib/api.js";
import { fallbackCover } from "../lib/mock.js";

/* Game properties dialog — opened from the card context menu (and from the
   Properties action). Shows hours played / install info, Steam-style launch
   options, cover replace + reset, open game folder, and delete with a
   confirmation warning. */

export default function GameProperties({ game, options, trackedMinutes = 0, onSave, onClose, onOpenFolder, onUninstall, onPatch, busy }) {
  const [args, setArgs] = useState(options?.launchArgs ?? "");
  const [cover, setCover] = useState(options?.customCover ?? null);
  const [err, setErr] = useState(null);
  const [busyCover, setBusyCover] = useState(false);
  const fileRef = useRef(null);

  // Escape closes the dialog, like the other modals.
  useEffect(() => {
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  if (!game) return null;

  const mins = game.playtimeMin ?? 0;
  const playedText =
    mins > 0
      ? `${Math.floor(mins / 60)}h${mins % 60 > 0 ? ` ${mins % 60}m` : ""} played`
      : "Never played";

  const fmt = (m) => `${Math.floor(m / 60)}h${m % 60 > 0 ? ` ${m % 60}m` : ""}`;
  // Steam reads playtime from its own localconfig; Epic/EA keep it server-side
  // only, so everything shown for them comes from sessions Lobby watched.
  const launcherName = LABELS[game.launcher] ?? "This launcher";
  const trackedNote =
    game.launcher !== "steam"
      ? trackedMinutes > 0
        ? `Includes ${fmt(trackedMinutes)} tracked by Lobby — only sessions started here are counted.`
        : `${launcherName} doesn't keep playtime on disk — Lobby counts hours from sessions you start here.`
      : null;

  // Cover changes apply immediately (and are persisted right away), so the
  // card behind the dialog updates live and "Reset to default" visibly
  // reverts even if the user never presses Save.
  /* The file is read here, as a data URL, and handed to the backend, which
     writes it into the app's images folder and answers with the path the card
     should load. Nothing is fetched from the network and no path from the
     browser is trusted. */
  const applyCoverFile = async (file) => {
    if (!file) return;
    setErr(null);

    if (!/^image\/(png|jpeg|jpg|webp|gif|avif)$/i.test(file.type)) {
      setErr("Pick a PNG, JPG, WebP or GIF image");
      return;
    }
    if (file.size > 12 * 1024 * 1024) {
      setErr("That image is larger than 12 MB — pick a smaller one");
      return;
    }

    setBusyCover(true);
    try {
      const dataUrl = await new Promise((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(String(reader.result));
        reader.onerror = () => reject(reader.error ?? new Error("read failed"));
        reader.readAsDataURL(file);
      });

      const { api } = await import("../lib/api.js");
      const dest = await api.setCustomCover(game.id, dataUrl);
      if (dest) {
        setCover(dest);
        onPatch?.(game.id, { customCover: dest });
      }
    } catch (e) {
      setErr(String(e?.message ?? e).replace(/^Error: /, "") || "Couldn't set that image as the cover");
    } finally {
      setBusyCover(false);
    }
  };

  const chooseCover = () => {
    setErr(null);
    fileRef.current?.click();
  };

  const resetCover = async () => {
    setErr(null);
    try {
      const { api } = await import("../lib/api.js");
      await api.clearCustomCover(game.id);
    } catch (e) {
      console.error(e);
    }
    setCover(null);
    onPatch?.(game.id, { customCover: null });
  };

  const label = (icon, text) => (
    <div className="flex items-center gap-2.5 text-[12px] text-tx-2">
      <span style={{ color: "var(--tx-3)" }}>{icon}</span>
      {text}
    </div>
  );

  return (
    <div
      className="anim-fade-in fixed inset-0 z-50 grid place-items-center"
      style={{ background: "rgba(4,3,8,0.62)" }}
      onMouseDown={(e) => e.target === e.currentTarget && onClose()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={`${game.name} properties`}
        className="anim-dialog w-[480px] max-w-[94vw] overflow-hidden rounded-2xl shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        {/* header */}
        <div className="flex items-center gap-3 px-5 pt-4 pb-3">
          <div
            className="h-12 w-9 shrink-0 overflow-hidden rounded-md"
            style={{ background: fallbackCover(game.name), border: "1px solid var(--border)" }}
          >
            {cover ? (
              <img src={coverSrc(`art::${cover}`)} alt="" className="h-full w-full object-cover" />
            ) : game.coverArt ? (
              <img src={coverSrc(game.coverArt)} alt="" className="h-full w-full object-cover" />
            ) : null}
          </div>
          <div className="min-w-0 flex-1">
            <div className="truncate text-[15px] font-semibold text-tx-1" title={game.name}>
              {game.name}
            </div>
            <div className="mt-0.5 flex items-center gap-2">
              <LauncherBadge launcher={game.displayLauncher || game.launcher} />
              <span className="text-[11px] text-tx-3">{playedText}</span>
            </div>
          </div>
          <button
            className="ml-1 text-tx-3 transition-colors hover:text-tx-1"
            onClick={onClose}
            title="Close"
            aria-label="Close"
          >
            <X size={17} />
          </button>
        </div>

        <div className="px-5">
          <div className="my-1 border-t" style={{ borderColor: "var(--border)" }} />
        </div>

        {/* body */}
        <div className="max-h-[52vh] min-h-[200px] overflow-y-auto px-5 py-4">
          {/* info */}
          <div className="mb-4 space-y-2">
            {label(<Clock size={14} />, playedText)}
            {trackedNote && (
              <div className="pl-[26px] text-[11px] leading-relaxed text-tx-3">{trackedNote}</div>
            )}
            {game.installPath &&
              label(
                <MapPin size={14} />,
                <button
                  className="min-w-0 max-w-full truncate text-left hover:underline"
                  onClick={onOpenFolder}
                  title={game.installPath}
                >
                  {game.installPath}
                </button>
              )}
            {game.exePath &&
              label(
                <TerminalSquare size={14} />,
                <span className="min-w-0 max-w-full truncate" title={game.exePath}>
                  {game.exePath}
                </span>
              )}
          </div>

          {/* launch options */}
          <div className="mb-2 text-[12px] font-semibold text-tx-1">Launch options</div>
          <input
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder="e.g. -windowed -novid -high"
            spellCheck="false"
            aria-label="Launch options"
            disabled={busy}
            className="h-9 w-full rounded-lg border bg-bg-3 px-3 text-[12px] text-tx-1 outline-none placeholder:text-tx-3"
            style={{ borderColor: "var(--border)" }}
          />
          <div className="mt-1.5 text-[11px] leading-relaxed text-tx-3">
            Just like Steam's Launch Options box: arguments are passed when the game starts
            (Steam/Epic games launch via their exe so the options actually apply). Leave empty to use defaults.
          </div>

          {/* cover */}
          <div className="mb-2 mt-4 flex items-center justify-between">
            <div className="text-[12px] font-semibold text-tx-1">Cover</div>
            {options?.customCover ? (
              <span className="text-[11px] text-tx-3">custom</span>
            ) : (
              <span className="text-[11px] text-tx-3">default</span>
            )}
          </div>
          <div className="flex items-center gap-2.5">
            <div
              className="grid h-[84px] w-[56px] shrink-0 place-items-center overflow-hidden rounded-md"
              style={{ background: fallbackCover(game.name), border: "1px solid var(--border)" }}
            >
              {cover ? (
                <img src={coverSrc(`art::${cover}`)} alt="" className="h-full w-full object-cover" />
              ) : game.coverArt ? (
                <img
                  src={coverSrc(game.coverArt)}
                  alt=""
                  className="h-full w-full object-cover"
                  onError={(e) => (e.currentTarget.style.display = "none")}
                />
              ) : (
                <ImageIcon size={16} style={{ color: "var(--tx-3)" }} />
              )}
            </div>
            <div className="flex flex-col gap-1.5">
              <input
                ref={fileRef}
                type="file"
                accept="image/png,image/jpeg,image/webp,image/gif,image/avif"
                className="hidden"
                onChange={(e) => {
                  const file = e.target.files?.[0];
                  e.target.value = "";
                  applyCoverFile(file);
                }}
              />
              <button className="btn-ghost" onClick={chooseCover} disabled={busy || busyCover}>
                <ImageIcon size={13} /> {busyCover ? "Saving…" : "Choose image…"}
              </button>
              <button className="btn-ghost" onClick={resetCover} disabled={busy || !cover}>
                <RotateCcw size={13} /> Reset to default
              </button>
              {err && <span className="text-[11px]" style={{ color: "var(--bad)" }}>{err}</span>}
            </div>
          </div>
        </div>

        {/* footer */}
        <div
          className="flex items-center gap-2 px-5 py-4"
          style={{ borderTop: "1px solid var(--border)", background: "var(--bg-1)" }}
        >
          <button className="btn-ghost" onClick={onOpenFolder}>
            <FolderOpen size={13} /> Open game folder
          </button>
          <button
            className="btn-ghost"
            onClick={() => onUninstall(game)}
            style={{ color: "var(--bad)", borderColor: "color-mix(in srgb, var(--bad) 35%, transparent)" }}
            title="Uninstall game"
          >
            <Trash2 size={13} /> Uninstall
          </button>
          <div className="ml-auto flex gap-2">
            <button className="btn-ghost" onClick={onClose}>
              Cancel
            </button>
            <button
              className="btn-play"
              style={{ height: 34, padding: "0 16px" }}
              disabled={busy}
              onClick={async () => {
                await onSave(game, { launchArgs: args.trim() });
              }}
            >
              <span className="inline-flex items-center gap-1.5">
                <Check size={13} /> Save
              </span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
