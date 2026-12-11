import { useEffect, useId, useRef } from "react";
import { AlertTriangle, X } from "lucide-react";

/* Small modal used for destructive confirmations (uninstall a game).
   confirmLabel defaults to "Uninstall". Escape cancels, focus starts on the
   safe action, so a stray Enter cannot delete anything. */
export default function ConfirmDialog({
  title = "Are you sure?",
  message,
  confirmLabel = "Uninstall",
  cancelLabel = "Cancel",
  onConfirm,
  onCancel,
}) {
  const titleId = useId();
  const cancelRef = useRef(null);
  // keep the latest handler without re-running the effect (which would yank
  // focus back to Cancel on every parent render)
  const cancelHandler = useRef(onCancel);
  cancelHandler.current = onCancel;

  useEffect(() => {
    cancelRef.current?.focus();
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        cancelHandler.current();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div
      className="anim-fade-in fixed inset-0 z-[60] grid place-items-center"
      style={{ background: "rgba(4,3,8,0.66)" }}
      onMouseDown={(e) => e.target === e.currentTarget && onCancel()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        className="anim-dialog w-[420px] max-w-[92vw] rounded-2xl p-5 shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        <div className="mb-3 flex items-start gap-3">
          <span
            className="grid h-9 w-9 shrink-0 place-items-center rounded-xl"
            style={{ background: "color-mix(in srgb, var(--bad) 16%, transparent)", color: "var(--bad)" }}
          >
            <AlertTriangle size={17} />
          </span>
          <div className="min-w-0 flex-1">
            <h3 id={titleId} className="text-[14px] font-semibold text-tx-1">
              {title}
            </h3>
            {message && <p className="mt-1 text-[12px] leading-relaxed text-tx-2">{message}</p>}
          </div>
          <button
            className="text-tx-3 transition-colors hover:text-tx-1"
            onClick={onCancel}
            title="Close"
            aria-label="Close"
          >
            <X size={16} />
          </button>
        </div>
        <div className="mt-4 flex justify-end gap-2">
          <button ref={cancelRef} className="btn-ghost" onClick={onCancel}>
            {cancelLabel}
          </button>
          <button
            className="rounded-xl px-4 py-2 text-[12px] font-semibold text-white transition hover:brightness-110 active:brightness-95"
            style={{ background: "var(--bad)" }}
            onClick={onConfirm}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
