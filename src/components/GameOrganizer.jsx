import { useEffect, useRef, useState } from "react";
import { X, Layers, Tag, Plus } from "lucide-react";

/* Collections & tags for one game, opened from the card context menu.
   Collections are explicit membership; tags are free-form labels that can be
   typed on the spot and are shared by every card that has them. */

export default function GameOrganizer({
  game,
  collections,
  tags,
  allTags,
  onToggleCollection,
  onCreateCollection,
  onSetTags,
  onClose,
}) {
  const [draft, setDraft] = useState("");
  const [newCollection, setNewCollection] = useState("");
  const [err, setErr] = useState(null);
  const draftRef = useRef(null);

  useEffect(() => {
    draftRef.current?.focus();
    const onKey = (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const addTag = (raw) => {
    const tag = raw.trim();
    if (!tag) return;
    if (tags.some((t) => t.toLowerCase() === tag.toLowerCase())) {
      setDraft("");
      return;
    }
    onSetTags([...tags, tag]);
    setDraft("");
  };

  const createCollection = () => {
    const name = newCollection.trim();
    if (!name) return;
    if (collections.some((c) => c.name.toLowerCase() === name.toLowerCase())) {
      setErr("A collection with that name already exists");
      return;
    }
    onCreateCollection(name);
    setNewCollection("");
    setErr(null);
  };

  const suggestions = allTags.filter(
    (tag) => !tags.some((t) => t.toLowerCase() === tag.toLowerCase())
  );

  return (
    <div
      className="anim-fade-in fixed inset-0 z-50 grid place-items-center px-4"
      style={{ background: "rgba(4,3,8,0.62)" }}
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={`Collections and tags for ${game.name}`}
        className="anim-dialog w-[470px] max-w-full overflow-hidden rounded-2xl shadow-2xl"
        style={{ background: "var(--bg-2)", border: "1px solid var(--border-hover)" }}
      >
        <div className="flex items-start justify-between px-5 pt-4 pb-3">
          <div className="min-w-0">
            <div className="truncate text-[14px] font-semibold" style={{ color: "var(--tx-1)" }} title={game.name}>
              {game.name}
            </div>
            <div className="mt-0.5 text-[11px]" style={{ color: "var(--tx-3)" }}>
              Collections are the shelves; tags are the labels.
            </div>
          </div>
          <button onClick={onClose} title="Close" aria-label="Close" style={{ color: "var(--tx-3)" }}>
            <X size={17} />
          </button>
        </div>

        <div className="px-5">
          <div className="border-t" style={{ borderColor: "var(--border)" }} />
        </div>

        <div className="max-h-[54vh] space-y-4 overflow-y-auto px-5 py-4">
          <section>
            <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold" style={{ color: "var(--tx-2)" }}>
              <Layers size={12} aria-hidden="true" /> Collections
            </div>

            {collections.length === 0 ? (
              <div className="mb-2 text-[11.5px]" style={{ color: "var(--tx-3)" }}>
                No collections yet — name one below to make the first.
              </div>
            ) : (
              <ul className="mb-2 space-y-1">
                {collections.map((collection) => {
                  const checked = collection.gameIds.includes(game.id);
                  return (
                    <li key={collection.id}>
                      <label className="flex cursor-pointer items-center gap-2.5 rounded-lg px-2 py-1.5 text-[12px]" style={{ color: "var(--tx-2)" }}>
                        <input
                          type="checkbox"
                          checked={checked}
                          onChange={(event) => onToggleCollection(collection.id, event.target.checked)}
                          style={{ accentColor: "var(--accent)" }}
                        />
                        <span className="min-w-0 flex-1 truncate" style={{ color: "var(--tx-1)" }}>
                          {collection.name}
                        </span>
                        <span className="text-[10.5px]" style={{ color: "var(--tx-3)" }}>
                          {collection.gameIds.length}
                        </span>
                      </label>
                    </li>
                  );
                })}
              </ul>
            )}

            <div className="flex items-center gap-2">
              <input
                value={newCollection}
                onChange={(event) => setNewCollection(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    createCollection();
                  }
                }}
                placeholder="New collection…"
                className="h-8 min-w-0 flex-1 rounded-lg px-2.5 text-[12px] outline-none placeholder:text-tx-3"
                style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
              />
              <button className="btn-ghost" style={{ height: 32 }} onClick={createCollection} disabled={!newCollection.trim()}>
                <Plus size={12} /> Add
              </button>
            </div>
          </section>

          <section>
            <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-semibold" style={{ color: "var(--tx-2)" }}>
              <Tag size={12} aria-hidden="true" /> Tags
            </div>

            <div className="mb-2 flex flex-wrap items-center gap-1.5">
              {tags.length === 0 && (
                <span className="text-[11.5px]" style={{ color: "var(--tx-3)" }}>
                  No tags on this game yet.
                </span>
              )}
              {tags.map((tag) => (
                <span
                  key={tag}
                  className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px]"
                  style={{
                    background: "color-mix(in srgb, var(--accent) 16%, transparent)",
                    border: "1px solid color-mix(in srgb, var(--accent) 35%, transparent)",
                    color: "var(--tx-1)",
                  }}
                >
                  {tag}
                  <button
                    onClick={() => onSetTags(tags.filter((t) => t !== tag))}
                    title={`Remove ${tag}`}
                    aria-label={`Remove tag ${tag}`}
                    style={{ color: "var(--tx-2)" }}
                  >
                    <X size={10} />
                  </button>
                </span>
              ))}
            </div>

            <input
              ref={draftRef}
              value={draft}
              onChange={(event) => setDraft(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  event.preventDefault();
                  addTag(draft);
                }
              }}
              placeholder="Add a tag and press Enter"
              className="h-8 w-full rounded-lg px-2.5 text-[12px] outline-none placeholder:text-tx-3"
              style={{ background: "var(--bg-3)", border: "1px solid var(--border)", color: "var(--tx-1)" }}
            />

            {suggestions.length > 0 && (
              <div className="mt-2 flex flex-wrap items-center gap-1.5">
                <span className="text-[10.5px]" style={{ color: "var(--tx-3)" }}>
                  Used elsewhere:
                </span>
                {suggestions.slice(0, 10).map((tag) => (
                  <button
                    key={tag}
                    className="rounded-full px-2 py-0.5 text-[11px]"
                    style={{ border: "1px dashed var(--border-hover)", color: "var(--tx-2)" }}
                    onClick={() => addTag(tag)}
                  >
                    {tag}
                  </button>
                ))}
              </div>
            )}
          </section>

          {err && (
            <div className="text-[11px]" style={{ color: "var(--bad)" }}>
              {err}
            </div>
          )}
        </div>

        <div
          className="flex items-center justify-between gap-2 px-5 py-3.5 text-[10.5px]"
          style={{ borderTop: "1px solid var(--border)", background: "var(--bg-1)", color: "var(--tx-3)" }}
        >
          <span>Changes are saved as you go</span>
          <button className="btn-ghost" onClick={onClose}>
            Done
          </button>
        </div>
      </div>
    </div>
  );
}
