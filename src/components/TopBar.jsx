export default function TopBar({ title, right }) {
  return (
    <header
      className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-4 px-6"
      style={{
        background:
          "linear-gradient(180deg, color-mix(in srgb, var(--bg-0) 94%, transparent) 0%, color-mix(in srgb, var(--bg-0) 72%, transparent) 100%)",
        backdropFilter: "blur(12px) saturate(1.1)",
        WebkitBackdropFilter: "blur(12px) saturate(1.1)",
        borderBottom: "1px solid var(--border)",
      }}
    >
      <h1
        className="text-[15px] font-semibold tracking-tight"
        style={{ color: "var(--tx-1)" }}
      >
        {title}
      </h1>
      <div className="ml-auto flex min-w-0 items-center gap-2.5">{right}</div>
    </header>
  );
}
