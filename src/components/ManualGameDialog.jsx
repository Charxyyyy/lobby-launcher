import { useEffect, useRef, useState } from "react";
import { X, FolderOpen, Plus, Image as ImageIcon } from "lucide-react";
import { api } from "../lib/api.js";
import { newId } from "../lib/library.js";

/* Add any .exe as a library entry. The backend launches from `executable`
   exactly like a scanned game, so a hand-added title runs, counts playtime
   and shows up in Quick Launch without a separate code path. */

export default function ManualGameDialog({ onSave, onClose }) {
  const [name, setName] = useState("");
  const [exe, setExe] = useState("");
  const [args, setArgs] = useState("");
  const [cover, setCover] = useState(null); // { file, url }
  const [err, setErr] = useState(null);
  const [busy, setBusy] = useState(false);
  const nameRef = useRef(null);
  const coverRef = useRef(null);

  useEffect(() => {
    nameRef.current?.focus();
    const onKey = (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const browse = async () => {
    setErr(null);
    try {
      const picked = await api.pickFile();
      if (picked) {
        setExe(picked);
        if (!name.trim()) {
          const base = picked.split(/[\\/]/).pop()?.replace(/\.exe$/i, "") ?? "";
          setName(base.replace(/[-_]+/g, " ").trim());
        }
      }
    } catch {
      setErr("Couldn't open the file picker — paste the full path to the .exe instead.");
    }
  };

  const submit = async () => {
    const trimmedExe = exe.trim().replace(/^"|"$/g, "");
    if (!trimmedExe) {
      setErr("Point Lobby at the game's .exe first");
      return;
    }
    if (!/\.exe$/i.test(trimmedExe)) {
      setErr("That isn't an .exe — pick the game's executable");
      return;
    }

    setBusy(true);
    setErr(null);
    const id = newId("manual");
    let coverArt = "";
    try {
      if (cover?.file) {
        const dataUrl = await new Promise((resolve, reject) => {
          const reader = new FileReader();
          reader.onload = () => resolve(String(reader.result));
          reader.onerror = () => reject(reader.error ?? new Error("read failed"));
          reader.readAsDataURL(cover.file);
        });
        const saved = await api.setCustomCover(id, dataUrl);
        if (saved) coverArt = `art::${saved}`;
      }
    } catch {
      /* no cover is fine — the card falls back to its initials */
    } finally {
      setBusy(false);
    }

    onSave({
      id,
      name: name.trim() || trimmedExe.split(/[\\/]/).pop().replace(/\.exe$/i, ""),
      executable: trimmedExe,
      launchArgs: args.trim(),
      coverArt,
      addedAt: Date.now(),
    });
  };

  return (
    <div
      className="anim-fade-in fixed inset-0 z-50 grid place-items-center px-4"
      style={{ background: "rgba(4,3,8,0.62)" }}
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Add a game"
        className="anim-dialog w-[460px] max-w-full overflow-hidden rounded-2xl shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        <div className="flex items-center justify-between px-5 pt-4 pb-3">
          <div>
            <div className="text-[14px] font-semibold" style={{ color: "var(--tx-1)" }}>
              Add a game
            </div>
            <div className="mt-0.5 text-[11px]" style={{ color: "var(--tx-3)" }}>
              Anything with an .exe can live in Lobby.
            </div>
          </div>
          <button onClick={onClose} title="Close" aria-label="Close" style={{ color: "var(--tx-3)" }}>
            <X size={17} />
          </button>
        </div>

        <div className="px-5">
          <div className="border-t" style={{ borderColor: "var(--border)" }} />
        </div>

        <div className="space-y-3 px-5 py-4">
          <label className="block">
            <span className="mb-1 block text-[11px] font-medium" style={{ color: "var(--tx-2)" }}>
              Name
            </span>
            <input
              ref={nameRef}
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="My game"
              className="h-9 w-full rounded-lg px-3 text-[12px] outline-none placeholder:text-tx-3"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
            />
          </label>

          <div>
            <span className="mb-1 block text-[11px] font-medium" style={{ color: "var(--tx-2)" }}>
              Executable
            </span>
            <div className="flex items-center gap-2">
              <input
                value={exe}
                onChange={(event) => setExe(event.target.value)}
                placeholder="C:\Games\MyGame\game.exe"
                spellCheck="false"
                className="h-9 min-w-0 flex-1 rounded-lg px-3 text-[12px] outline-none placeholder:text-tx-3"
                style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
              />
              <button className="btn-ghost shrink-0" onClick={browse} disabled={busy}>
                <FolderOpen size={13} /> Browse…
              </button>
            </div>
          </div>

          <label className="block">
            <span className="mb-1 block text-[11px] font-medium" style={{ color: "var(--tx-2)" }}>
              Launch options <span style={{ color: "var(--tx-3)" }}>(optional)</span>
            </span>
            <input
              value={args}
              onChange={(event) => setArgs(event.target.value)}
              placeholder="-windowed -novid"
              spellCheck="false"
              className="h-9 w-full rounded-lg px-3 text-[12px] outline-none placeholder:text-tx-3"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
            />
          </label>

          <div className="flex items-center gap-2.5">
            <div
              className="grid h-[60px] w-10 shrink-0 place-items-center overflow-hidden rounded-md"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)" }}
            >
              {cover ? (
                <img src={cover.url} alt="" className="h-full w-full object-cover" />
              ) : (
                <ImageIcon size={14} style={{ color: "var(--tx-3)" }} />
              )}
            </div>
            <input
              ref={coverRef}
              type="file"
              accept="image/png,image/jpeg,image/webp"
              className="hidden"
              onChange={(event) => {
                const file = event.target.files?.[0];
                event.target.value = "";
                if (file) setCover({ file, url: URL.createObjectURL(file) });
              }}
            />
            <button className="btn-ghost" onClick={() => coverRef.current?.click()} disabled={busy}>
              <ImageIcon size={13} /> {cover ? "Change cover" : "Cover image…"}
            </button>
            {cover && (
              <button className="btn-ghost" onClick={() => setCover(null)}>
                Clear
              </button>
            )}
          </div>

          {err && (
            <div className="text-[11px]" style={{ color: "var(--bad)" }}>
              {err}
            </div>
          )}
        </div>

        <div
          className="flex items-center justify-end gap-2 px-5 py-3.5"
          style={{ borderTop: "1px solid var(--border)", background: "var(--bg-1)" }}
        >
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button className="btn-play" style={{ height: 34, padding: "0 16px" }} onClick={submit} disabled={busy}>
            <span className="inline-flex items-center gap-1.5">
              <Plus size={13} /> {busy ? "Adding…" : "Add game"}
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}
