/* Demo library — stands in for launchers with no real scanner yet.
   Each launcher that shipped a scanner gets at least one placeholder title
   so every section of the library has something to show; the ones that
   already expose real titles (Steam, Epic, EA, GOG, Battle.net, Ubisoft,
   Rockstar, Wargaming, Xbox, Riot) are handled by their own scanners and
   are excluded here by id, not by filter.
*/

/* Real Steam CDN covers where the title exists on Steam, so the demo library
   looks like the real one (non-Steam titles use the gradient fallback). */
const cdn = (appid) => `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}/library_600x900.jpg`;

const DEMO_GAMES = [
  // EA App / Origin — Apex Legends is already scanned for on this PC, so it
  // is excluded from the id set once the EA scanner lands and a real copy is
  // found; the id below is intentionally generic so it never collides.
  { id: "demo-ea-apex", name: "Apex Legends", launcher: "ea", playedLast: "yesterday", playtimeMin: 5400, lastPlayedEpoch: 1, coverArt: cdn(1172470) },

  // Epic Games — a placeholder so the Epic section is never empty before the
  // first real scan finishes (Fortnite on this PC is real, but a fresh install
  // or disabled state would otherwise show nothing).
  { id: "demo-epic-fortnite", name: "Fortnite", launcher: "epic", playedLast: "1 week ago", playtimeMin: 1200, lastPlayedEpoch: 0, coverArt: cdn(1217070) },

  // GOG Galaxy — DRM-free catalog placeholder.
  { id: "demo-gog-terra", name: "Terra Nil", launcher: "gog", playedLast: "2 days ago", playtimeMin: 180, lastPlayedEpoch: 0, coverArt: cdn(2379000) },

  // Xbox / Microsoft Store — a Game Pass title placeholder.
  { id: "demo-xbox-halo", name: "Halo Infinite", launcher: "xbox", playedLast: "4 hours ago", playtimeMin: 900, lastPlayedEpoch: 0, coverArt: cdn(2329650) },

  // Battle.net — a Blizzard title placeholder.
  { id: "demo-battle-wow", name: "World of Warcraft", launcher: "battle", playedLast: "3 weeks ago", playtimeMin: 2640, lastPlayedEpoch: 0, coverArt: cdn(230410) },

  // Ubisoft Connect — a placeholder title.
  { id: "demo-ubisoft-farcry", name: "Far Cry 6", launcher: "ubisoft", playedLast: "5 days ago", playtimeMin: 720, lastPlayedEpoch: 0, coverArt: cdn(2020290) },

  // Rockstar Games — a placeholder title.
  { id: "demo-rockstar-gta", name: "Grand Theft Auto V", launcher: "rockstar", playedLast: "yesterday", playtimeMin: 3120, lastPlayedEpoch: 0, coverArt: cdn(1685400) },

  // Wargaming Game Center — a placeholder title.
  { id: "demo-wargaming-wot", name: "World of Tanks", launcher: "wargaming", playedLast: "2 weeks ago", playtimeMin: 1440, lastPlayedEpoch: 0, coverArt: "" },

  // Other — launchers that have no scanner yet stay represented once, with
  // the existing demo titles so the library is never empty there either.
  { id: "demo-other-1", name: "Balatro", launcher: "other", playedLast: "5 hours ago", playtimeMin: 420, lastPlayedEpoch: 0, coverArt: cdn(2379780) },
];

/* Stable pseudo-random hue from the game name: same game always gets the
   same generated cover gradient (typographic fallback, never an emoji). */
export function nameColor(name) {
  let h = 0;
  for (let i = 0; i < name.length; i++) h = (h * 31 + name.charCodeAt(i)) >>> 0;
  const hue = h % 300;
  return [15 + (hue % 40), (hue + 200) % 360]; // violet-shifted range bias
}

export function fallbackCover(name) {
  const [h1, h2] = nameColor(name);
  return `linear-gradient(160deg, hsl(${h1} 55% 26%) 0%, hsl(${h2} 60% 12%) 78%)`;
}
