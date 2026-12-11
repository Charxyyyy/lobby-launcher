/* Theme engine — presets + accent-driven surfaces.
   Presets own only their STATIC tokens (text tones, blur, elevation, the
   shape of the wallpaper). Every background/surface/border colour is derived
   from the ACTIVE accent at apply time, so picking green #02ceed re-tints the
   whole scene — background, panels, borders, glow — with no reload.
   Derived tokens written by applyTheme:
     --accent-raw      "r g b" channel triple  → rgb(var(--accent-raw) / 0.5)
     --accent-hsl      "h s% l%"
     --accent-color    the accent hex (alias of --accent)
     --bg-0..3         per-preset surfaces tinted with the accent hue
     --bg-tinted       the accent-tinted hover/active surface
     --border-tinted   the accent-tinted hairline (--border points at it)
   Legacy ids from older settings.json files are accepted by resolveThemeId. */

/* Brand palette. Ink is the dark surface, paper the light one, lime the
   accent. Lime is a FILL colour: text on it is always ink, and lime is never
   used as text on a light surface (contrast 1.2:1 there). themes.js derives
   --on-accent (text on the accent fill) and --accent-text (accent used as
   text/icon tone) from the live accent so every preset stays readable. */
export const PALETTE = { ink: "#0B0D10", lime: "#C6F24E", paper: "#F4F4F0" };

export const THEMES = {
  void: {
    name: "Void",
    dark: true,
    vars: {
      "--tx-1": "#F4F4F0",
      "--tx-2": "#B4BAC2",
      "--tx-3": "#868E99",
      "--accent": "#C6F24E",
      "--wallpaper": "none",
      "--wallpaper-dim": "0",
      "--pane-blur": "14px",
      "--pane-alpha": "72%",
      "--scroll-thumb": "rgba(167,139,250,0.16)",
      "--elev-1": "0 4px 14px -6px rgba(0,0,0,0.6)",
      "--elev-2": "0 18px 40px -18px rgba(0,0,0,0.85)",
    },
  },
  amoled: {
    name: "Amoled",
    dark: true,
    vars: {
      "--tx-1": "#F4F4F0",
      "--tx-2": "#B4BAC2",
      "--tx-3": "#868E99",
      "--accent": "#C6F24E",
      "--wallpaper": "none",
      "--wallpaper-dim": "0",
      "--pane-blur": "12px",
      "--pane-alpha": "86%",
      "--scroll-thumb": "rgba(255,255,255,0.18)",
      "--elev-1": "0 4px 14px -6px rgba(0,0,0,0.9)",
      "--elev-2": "0 18px 40px -18px rgba(0,0,0,1)",
    },
  },
  midnight: {
    name: "Midnight",
    dark: true,
    vars: {
      "--tx-1": "#eef3fb",
      "--tx-2": "#aebbd2",
      "--tx-3": "#6f7d99",
      "--accent": "#C6F24E",
      "--wallpaper": "none",
      "--wallpaper-dim": "0",
      "--pane-blur": "14px",
      "--pane-alpha": "72%",
      "--scroll-thumb": "rgba(130,164,255,0.22)",
      "--elev-1": "0 4px 14px -6px rgba(0,0,0,0.65)",
      "--elev-2": "0 18px 40px -18px rgba(2,6,18,0.9)",
    },
  },
  glass: {
    name: "Glass",
    dark: true,
    vars: {
      "--tx-1": "#f7f4fd",
      "--tx-2": "#c7c0dd",
      "--tx-3": "#8d85a6",
      "--accent": "#C6F24E",
      "--wallpaper":
        "radial-gradient(900px 600px at 15% 20%, #3b1d75 0%, transparent 55%), radial-gradient(800px 700px at 85% 80%, #123b5c 0%, transparent 60%), linear-gradient(160deg, #17102a, #0a0713)",
      "--wallpaper-dim": "1",
      "--pane-blur": "26px",
      "--pane-alpha": "46%",
      "--scroll-thumb": "rgba(200,180,255,0.24)",
      "--elev-1": "0 4px 16px -6px rgba(0,0,0,0.55)",
      "--elev-2": "0 20px 44px -20px rgba(0,0,0,0.8)",
    },
  },
  light: {
    name: "Light",
    dark: false,
    vars: {
      "--bg-0": "#F4F4F0", /* paper */
      "--bg-1": "rgba(255,255,255,0.85)",
      "--bg-2": "#ffffff",
      "--tx-1": "#14181C",
      "--tx-2": "#3F464E",
      "--tx-3": "#667078",
      "--accent": "#C6F24E",
      "--wallpaper": "none",
      "--wallpaper-dim": "0",
      "--pane-blur": "16px",
      "--pane-alpha": "82%",
      "--scroll-thumb": "rgba(15,23,42,0.2)",
      "--elev-1": "0 1px 2px rgba(15,23,42,0.06), 0 4px 12px -6px rgba(15,23,42,0.1)",
      "--elev-2": "0 8px 24px -10px rgba(15,23,42,0.18)",
    },
  },
};

export const DEFAULT_ACCENT = PALETTE.lime;

/* Accents shipped by earlier builds. A settings.json still holding one of
   them is moved to the brand accent on load, so an upgrade does not keep the
   old purple. Any other custom accent is left exactly as the user set it. */
export const LEGACY_DEFAULT_ACCENTS = ["#8b5cf6", "#a78bfa", "#7c3aed", "#a06bff", "#4f7cff"];

export function migrateAccent(accent) {
  const v = String(accent ?? "").trim().toLowerCase();
  if (!v) return DEFAULT_ACCENT;
  return LEGACY_DEFAULT_ACCENTS.includes(v) ? DEFAULT_ACCENT : accent;
}

/** WCAG relative luminance of a #rrggbb colour (0 = black, 1 = white). */
function luminance(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim());
  if (!m) return 0;
  const n = parseInt(m[1], 16);
  const ch = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
}

/** Text colour to put ON an accent fill: ink on lime (14.9:1), paper on a
    dark accent. Picks whichever reads better for the live colour. */
export function readableInk(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim());
  if (!m) return PALETTE.ink;
  const ink = luminance(PALETTE.ink) + 0.05;
  const paper = luminance(PALETTE.paper) + 0.05;
  const l = luminance(hex) + 0.05;
  return l / ink >= paper / l ? PALETTE.ink : PALETTE.paper;
}

/* Old ids kept in settings.json by earlier builds. */
const LEGACY_THEME_IDS = { "void-purple": "void", "midnight-blue": "midnight" };

export function resolveThemeId(themeId) {
  if (themeId && THEMES[themeId]) return themeId;
  return LEGACY_THEME_IDS[themeId] ?? "void";
}

function hexToHslTuple(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  const r = ((n >> 16) & 255) / 255;
  const g = ((n >> 8) & 255) / 255;
  const b = (n & 255) / 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l = (max + min) / 2;
  let h = 0, s = 0;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
  }
  return [Math.round(h), Math.round(s * 100), Math.round(l * 100)];
}

/** "r g b" channel triple for rgb(var(--accent-raw) / alpha) usage. */
function hexToRgbTriple(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(String(hex).trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return `${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255}`;
}

const clamp = (v, min, max) => Math.min(max, Math.max(min, v));
/** accent saturation scaled into a band that reads well as a surface tint. */
const tintSat = (s, factor, min, max) => clamp(Math.round(s * factor), min, max);

/**
 * Per-preset surfaces, all derived from the accent hue/saturation:
 *   void      — ultra-dark shade of the active colour (4–13% lightness)
 *   midnight  — richer dark surface carrying the same hue (6–17%)
 *   amoled    — pure #000000 pitch black; only tints/borders/glow follow
 *   glass     — frosted translucent layers + accent ambient gradients
 *   light     — crisp slate-50 base with soft accent-tinted surfaces
 */
function tintedSurfaces(id, h, s) {
  switch (id) {
    case "void": {
      // brand ink ramp — fixed, not hue-derived, so the default preset reads
      // as #0B0D10 whatever accent is picked
      return {
        "--bg-0": PALETTE.ink,
        "--bg-1": "#0F1318",
        "--bg-2": "#131920",
        "--bg-3": "#1A2128",
        "--bg-tinted": `color-mix(in srgb, ${PALETTE.lime} 10%, #131920)`,
      };
    }
    case "midnight": {
      const sat = tintSat(s, 0.6, 14, 42);
      return {
        "--bg-0": `hsl(${h} ${sat}% 6%)`,
        "--bg-1": `hsl(${h} ${sat}% 9%)`,
        "--bg-2": `hsl(${h} ${sat}% 13%)`,
        "--bg-3": `hsl(${h} ${sat}% 17%)`,
        "--bg-tinted": `hsl(${h} ${sat}% 17%)`,
      };
    }
    case "amoled": {
      const sat = tintSat(s, 0.45, 12, 30);
      return {
        "--bg-0": "#000000",
        "--bg-1": "#050505",
        "--bg-2": "#0d0d0d",
        "--bg-3": "#161616",
        "--bg-tinted": `hsl(${h} ${sat}% 12%)`,
      };
    }
    case "glass": {
      const sat = tintSat(s, 0.7, 18, 46);
      return {
        "--bg-0": `hsl(${h} ${Math.round(sat * 0.6)}% 5%)`,
        "--bg-1": `hsl(${h} ${sat}% 14% / 0.42)`,
        "--bg-2": `hsl(${h} ${sat}% 18% / 0.5)`,
        "--bg-3": `hsl(${h} ${sat}% 24% / 0.6)`,
        "--bg-tinted": `hsl(${h} ${sat}% 24% / 0.55)`,
      };
    }
    case "light":
    default: {
      // brand paper ramp — warm off-white, white panels
      return {
        "--bg-0": PALETTE.paper,
        "--bg-1": "rgba(255,255,255,0.85)",
        "--bg-2": "#ffffff",
        "--bg-3": "#ECECE5",
        "--bg-tinted": `color-mix(in srgb, ${PALETTE.lime} 22%, ${PALETTE.paper})`,
      };
    }
  }
}

/** Accent-tinted ambient gradients for the Glass preset. */
function tintedWallpaper(h, s) {
  const sat = tintSat(s, 0.6, 24, 62);
  return [
    `radial-gradient(900px 600px at 15% 20%, hsl(${h} ${sat}% 30% / 0.5) 0%, transparent 55%)`,
    `radial-gradient(800px 700px at 85% 80%, hsl(${(h + 45) % 360} ${sat}% 24% / 0.42) 0%, transparent 60%)`,
    `linear-gradient(160deg, hsl(${h} ${Math.round(s * 0.5)}% 11%) 0%, hsl(${h} ${Math.round(s * 0.4)}% 5%) 100%)`,
  ].join(", ");
}

/** Surfaces a preset WILL show for a given accent — used by the preset
    thumbnails in Settings so the preview matches the real result. */
export function surfacesFor(themeId, accent) {
  const id = resolveThemeId(themeId);
  const [h, s] =
    hexToHslTuple(accent || THEMES[id].vars["--accent"] || DEFAULT_ACCENT) ??
    hexToHslTuple(DEFAULT_ACCENT);
  return tintedSurfaces(id, h, s);
}

export function isDarkTheme(themeId) {
  return THEMES[resolveThemeId(themeId)].dark !== false;
}

/** Accent used for text and icons: the accent itself on a dark surface,
    dark olive on a light one (lime text on paper is 1.2:1, unreadable). */
export function accentTextFor(accent, dark) {
  return dark ? accent : `color-mix(in srgb, ${accent} 38%, ${PALETTE.ink})`;
}

export function applyTheme(themeId, accent) {
  const id = resolveThemeId(themeId);
  const theme = THEMES[id];
  const root = document.documentElement.style;
  // data-mode lets index.css switch glass, scrollbars, shadows and button
  // treatments between dark and light without any reload.
  const dark = theme.dark !== false;
  document.documentElement.dataset.mode = dark ? "dark" : "light";
  document.documentElement.dataset.theme = id;

  // 1. static preset tokens (text, blur, elevation, wallpaper shape, …)
  for (const [k, v] of Object.entries(theme.vars)) root.setProperty(k, v);

  // 2. accent → colour math
  const acc = accent || theme.vars["--accent"] || DEFAULT_ACCENT;
  const hsl = hexToHslTuple(acc) ?? hexToHslTuple(DEFAULT_ACCENT);
  const [h, s, l] = hsl;
  const rgb = hexToRgbTriple(acc) ?? hexToRgbTriple(DEFAULT_ACCENT);

  // 3. accent tokens (live — every surface reads these)
  root.setProperty("--accent", acc);
  root.setProperty("--accent-color", acc);
  root.setProperty("--accent-raw", rgb);
  root.setProperty("--accent-hsl", `${h} ${s}% ${l}%`);
  root.setProperty("--accent-hover", `color-mix(in srgb, ${acc} 82%, #ffffff 18%)`);
  root.setProperty("--accent-deep", `color-mix(in srgb, ${acc} 66%, ${PALETTE.ink} 42%)`);
  root.setProperty("--accent-glow", `color-mix(in srgb, ${acc} 32%, transparent)`);
  // lime is a fill: text on it is ink, and the accent only appears as text on
  // ink. On a light surface the text/ring tone is a dark olive instead.
  root.setProperty("--on-accent", readableInk(acc));
  root.setProperty("--accent-text", accentTextFor(acc, dark));
  root.setProperty("--accent-ring", dark ? acc : `color-mix(in srgb, ${acc} 45%, ${PALETTE.ink})`);

  // 4. preset surfaces derived from the accent hue
  const surfaces = tintedSurfaces(id, h, s);
  for (const [k, v] of Object.entries(surfaces)) root.setProperty(k, v);

  // 5. tinted border (--border is the alias every component already uses)
  root.setProperty(
    "--border-tinted",
    dark
      ? `color-mix(in srgb, ${acc} 14%, transparent)`
      : `color-mix(in srgb, ${acc} 14%, #e2e8f0)`
  );
  root.setProperty("--border", "var(--border-tinted)");
  root.setProperty(
    "--border-hover",
    dark
      ? `color-mix(in srgb, ${acc} 32%, transparent)`
      : `color-mix(in srgb, ${acc} 34%, #cbd5e1)`
  );

  // 6. scrollbar thumb follows the accent as well
  root.setProperty(
    "--scroll-thumb",
    dark
      ? `color-mix(in srgb, ${acc} 24%, transparent)`
      : `color-mix(in srgb, ${acc} 18%, #94a3b8)`
  );

  // 7. status tones — set per mode so a light switch never leaks into dark
  if (dark) {
    root.setProperty("--ok", "#34d399");
    root.setProperty("--warn", "#fbbf24");
    root.setProperty("--bad", "#f87171");
  } else {
    root.setProperty("--ok", "#059669");
    root.setProperty("--warn", "#d97706");
    root.setProperty("--bad", "#dc2626");
  }

  // 8. ambient gradient: Glass gets accent-tinted wallpaper, others none
  root.setProperty(
    "--wallpaper",
    id === "glass" ? tintedWallpaper(h, s) : theme.vars["--wallpaper"] ?? "none"
  );
  if (id === "glass") root.setProperty("--wallpaper-dim", "0.9");

  // 9. body glow follows the accent
  document.body.style.background = dark
    ? `radial-gradient(900px 520px at -5% -10%, color-mix(in srgb, ${acc} 16%, transparent), transparent 60%), radial-gradient(700px 480px at 108% 112%, color-mix(in srgb, ${acc} 8%, transparent), transparent 65%), var(--bg-0)`
    : `radial-gradient(900px 520px at -5% -10%, color-mix(in srgb, ${acc} 10%, transparent), transparent 60%), var(--bg-0)`;
}

export function isValidAccent(hex) {
  return !!hexToHslTuple(hex);
}
