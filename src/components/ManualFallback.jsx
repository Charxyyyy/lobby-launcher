import { useRef, useState, useEffect } from "react";
import { FolderOpen, X } from "lucide-react";
import { LauncherIcon, LABELS } from "../lib/brand.jsx";

/* Non-blocking prompt: "Couldn't find <Launcher>. Select its install folder
   manually." Browse opens a folder picker (persisted to settings) and triggers a
   targeted rescan. Press Esc or click Skip/Close to close. */
export default function ManualFallback({ launcher, onPick, onSkip, api }) {
  const [path, setPath] = useState("");
  const inputRef = useRef(null);
  const name = LABELS[launcher] ?? launcher;

  const handleBrowse = async () => {
    try {
      const selectedPath = await api.pickFolder();
      if (selectedPath) {
        setPath(selectedPath);
      }
    } catch (e) {
      console.error("Folder picker failed", e);
    }
  };

  // Close on Escape; focus the path field so typing works straight away.
  useEffect(() => {
    inputRef.current?.focus();
    const handleKeyDown = (e) => {
      if (e.key === "Escape") {
        onSkip();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onSkip]);

  return (
    <div
      className="anim-fade-in fixed inset-0 z-50 grid place-items-center"
      style={{ background: "rgba(4,3,8,0.62)" }}
      role="dialog"
      aria-modal="true"
      aria-label={`Manual fallback for ${name}`}
      onMouseDown={(e) => e.target === e.currentTarget && onSkip()}
    >
      <div
        className="anim-dialog relative w-[440px] max-w-[92vw] rounded-2xl p-5 shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        <div className="mb-3 flex items-center gap-2.5">
          <span style={{ color: "var(--accent-text)" }}>
            <LauncherIcon launcher={launcher} size={18} />
          </span>
          <h3 className="text-[14px] font-semibold text-tx-1">Couldn't find {name}</h3>
          <button
            className="absolute top-2 right-2 text-tx-3 hover:text-tx-1"
            onClick={onSkip}
            title="Close"
            aria-label="Close"
          >
            <X size={18} />
          </button>
        </div>
        <p className="mb-4 text-[12px] leading-relaxed text-tx-2">
          Select its install folder manually. Lobby will save the path and rescan {name}.
        </p>
        <div className="mb-4 flex items-center gap-2">
          <input
            ref={inputRef}
            value={path}
            onChange={(e) => setPath(e.target.value)}
            placeholder={`e.g. C:\\Program Files (x86)\\${name}`}
            spellCheck="false"
            aria-label={`${name} install folder`}
            className="h-9 min-w-0 flex-1 rounded-lg border bg-bg-3 px-3 text-[12px] text-tx-1 outline-none placeholder:text-tx-3"
            style={{ borderColor: "var(--border)" }}
          />
          <button className="btn-ghost" onClick={handleBrowse}>
            <FolderOpen size={13} /> Browse…
          </button>
        </div>
        <div className="flex justify-end gap-2">
          <button className="btn-ghost" onClick={onSkip}>
            Skip
          </button>
          <button
            className="btn-play"
            style={{ height: 34, padding: "0 16px" }}
            disabled={!path.trim()}
            onClick={() => path.trim() && onPick(path.trim())}
          >
            Save &amp; rescan
          </button>
        </div>
      </div>
    </div>
  );
}
