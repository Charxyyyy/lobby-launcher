import { useEffect, useRef, useState } from "react";
import { X, Star, Check } from "lucide-react";
import { STATUSES } from "../lib/library.js";

/* Backlog status, rating and note for one game. Everything saves as you go —
   the dialog is a place to record a thought, not a form to submit. */

export default function GameStatusDialog({ game, entry, onPatch, onClose }) {
  const [note, setNote] = useState(entry?.note ?? "");
  const [status, setStatus] = useState(entry?.status ?? null);
  const [rating, setRating] = useState(entry?.rating ?? 0);
  const noteRef = useRef(null);
  const saveTimer = useRef(null);

  useEffect(() => {
    noteRef.current?.focus();
    const onKey = (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      if (saveTimer.current) clearTimeout(saveTimer.current);
    };
  }, [onClose]);

  /* Notes are typed, not submitted: debounce so settings.json isn't rewritten
     on every keystroke. */
  const changeNote = (value) => {
    setNote(value);
    if (saveTimer.current) clearTimeout(saveTimer.current);
    saveTimer.current = setTimeout(() => onPatch({ note: value, status, rating }), 400);
  };

  const apply = (patch) => {
    if (saveTimer.current) clearTimeout(saveTimer.current);
    onPatch({ note, status, rating, ...patch });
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
        aria-label={`Status and notes for ${game.name}`}
        className="anim-dialog w-[470px] max-w-full overflow-hidden rounded-2xl shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        <div className="flex items-start justify-between px-5 pt-4 pb-3">
          <div className="min-w-0">
            <div className="truncate text-[14px] font-semibold" style={{ color: "var(--tx-1)" }} title={game.name}>
              {game.name}
            </div>
            <div className="mt-0.5 text-[11px]" style={{ color: "var(--tx-3)" }}>
              Backlog status, a rating and anything you want to remember.
            </div>
          </div>
          <button onClick={onClose} title="Close" aria-label="Close" style={{ color: "var(--tx-3)" }}>
            <X size={17} />
          </button>
        </div>

        <div className="px-5">
          <div className="border-t" style={{ borderColor: "var(--border)" }} />
        </div>

        <div className="space-y-4 px-5 py-4">
          <div>
            <div className="mb-1.5 text-[11px] font-semibold" style={{ color: "var(--tx-2)" }}>
              Status
            </div>
            <div className="flex flex-wrap gap-1.5">
              {STATUSES.map((option) => {
                const active = status === option;
                return (
                  <button
                    key={option}
                    className="chip"
                    data-active={active}
                    aria-pressed={active}
                    onClick={() => {
                      const next = active ? null : option;
                      setStatus(next);
                      apply({ status: next });
                    }}
                  >
                    {option}
                  </button>
                );
              })}
              {status && (
                <button
                  className="btn-ghost"
                  style={{ height: 28 }}
                  onClick={() => {
                    setStatus(null);
                    apply({ status: null });
                  }}
                >
                  Clear
                </button>
              )}
            </div>
          </div>

          <div>
            <div className="mb-1.5 flex items-center gap-2 text-[11px] font-semibold" style={{ color: "var(--tx-2)" }}>
              Rating
              <span style={{ color: "var(--tx-3)", fontWeight: 400 }}>
                {rating ? `${rating} of 5` : "optional"}
              </span>
            </div>
            <div className="flex items-center gap-1" role="group" aria-label="Rating">
              {[1, 2, 3, 4, 5].map((value) => (
                <button
                  key={value}
                  aria-label={`${value} star${value > 1 ? "s" : ""}`}
                  aria-pressed={rating >= value}
                  onClick={() => {
                    const next = rating === value ? 0 : value;
                    setRating(next);
                    apply({ rating: next });
                  }}
                  style={{ color: rating >= value ? "var(--accent-text)" : "var(--tx-3)", padding: 2 }}
                >
                  <Star size={17} style={{ fill: rating >= value ? "currentColor" : "transparent" }} />
                </button>
              ))}
              {rating > 0 && (
                <button className="btn-ghost" style={{ height: 26, marginLeft: 6 }} onClick={() => { setRating(0); apply({ rating: 0 }); }}>
                  Clear
                </button>
              )}
            </div>
          </div>

          <label className="block">
            <span className="mb-1.5 block text-[11px] font-semibold" style={{ color: "var(--tx-2)" }}>
              Note
            </span>
            <textarea
              ref={noteRef}
              value={note}
              onChange={(event) => changeNote(event.target.value)}
              placeholder="Where you left off, what to try next, why you dropped it…"
              rows={4}
              className="w-full resize-y rounded-lg px-2.5 py-2 text-[12px] outline-none placeholder:text-tx-3"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
            />
          </label>
        </div>

        <div
          className="flex items-center justify-between gap-2 px-5 py-3.5 text-[10.5px]"
          style={{ borderTop: "1px solid var(--border)", background: "var(--bg-1)", color: "var(--tx-3)" }}
        >
          <span>Saved automatically, stored on this PC</span>
          <button className="btn-ghost" onClick={onClose}>
            <Check size={13} /> Done
          </button>
        </div>
      </div>
    </div>
  );
}
