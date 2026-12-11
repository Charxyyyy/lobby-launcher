/* Official brand icons from the simple-icons package (never hand-drawn).
   Launchers simple-icons does not carry get a processed raster logo
   (Xbox / Battle.net / Wargaming ship as official artwork, recolored to the
   theme's light tone), and only those without any official mark get a letter. */
import { siSteam, siEpicgames, siGogdotcom, siUbisoft, siEa, siRockstargames, siRiotgames } from "simple-icons";
import xboxLogo from "../assets/logos/xbox.png";
import battleLogo from "../assets/logos/battle-net.png";
import wargamingLogo from "../assets/logos/wargaming.png";

const ICONS = {
  steam: siSteam,
  epic: siEpicgames,
  gog: siGogdotcom,
  ubisoft: siUbisoft,
  ea: siEa,
  rockstar: siRockstargames,
  riot: siRiotgames,
};

/* raster logos for brands simple-icons doesn't carry */
const RASTER = {
  xbox: xboxLogo,
  battle: battleLogo,
  wargaming: wargamingLogo,
};

export const LABELS = {
  steam: "Steam",
  epic: "Epic",
  gog: "GOG",
  xbox: "Xbox",
  battle: "Battle.net",
  ubisoft: "Ubisoft",
  ea: "EA",
  rockstar: "Rockstar",
  wargaming: "Wargaming",
  riot: "Riot Games",
  other: "Other",
};

const LETTERS = { other: "+" };

/* Console tags for ROM cards (scanners/emulators.rs). The card shows the
   console instead of a launcher mark, because the launcher of a ROM is the
   emulator and the console is what the user recognises. */
export const PLATFORM_LABELS = {
  ps1: "PS1",
  ps2: "PS2",
  ps3: "PS3",
  ps4: "PS4",
  psp: "PSP",
  psvita: "PS Vita",
  xbox: "Xbox",
  xbox360: "Xbox 360",
  gc: "GameCube",
  wii: "Wii",
  wiiu: "Wii U",
  switch: "Switch",
  nds: "DS",
  "3ds": "3DS",
  gb: "GB",
  gbc: "GBC",
  gba: "GBA",
  n64: "N64",
  nes: "NES",
  snes: "SNES",
  genesis: "Genesis",
  dreamcast: "Dreamcast",
  arcade: "Arcade",
  scummvm: "ScummVM",
};

function BrandMark({ launcher, size }) {
  const raster = RASTER[launcher];
  if (raster) {
    return (
      <img
        src={raster}
        alt=""
        width={size}
        height={size}
        style={{ display: "block", objectFit: "contain" }}
        aria-hidden="true"
      />
    );
  }
  const icon = ICONS[launcher];
  if (icon) {
    return (
      <svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
        <path d={icon.path} />
      </svg>
    );
  }
  // letter badge fallback for launchers without an official simple-icons entry
  return (
    <span
      className="grid place-items-center rounded-[3px] font-bold leading-none"
      style={{
        width: size + 2,
        height: size + 2,
        fontSize: size * 0.8,
        background: "rgba(244,241,250,0.16)",
        color: "#f4f1fa",
      }}
    >
      {LETTERS[launcher] ?? "?"}
    </span>
  );
}

export function LauncherBadge({ launcher, size = "sm" }) {
  const key = LABELS[launcher] ? launcher : "other";
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-md bg-black/45 px-2 py-1 font-medium text-white/90 backdrop-blur ${
        size === "lg" ? "text-[11px]" : "text-[10px]"
      }`}
    >
      <BrandMark launcher={key} size={10} />
      {LABELS[key]}
    </span>
  );
}

export function LauncherIcon({ launcher, size = 18 }) {
  return <BrandMark launcher={LABELS[launcher] ? launcher : "other"} size={size} />;
}
