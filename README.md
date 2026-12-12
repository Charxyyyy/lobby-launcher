<img src="src-tauri/icons/128x128.png" alt="Lobby Launcher" width="88" height="88">

# Lobby Launcher

**A free Windows library manager for PC games.** It reads the games you already own across Steam, Epic, EA, GOG, Battle.net, Ubisoft, Rockstar, Wargaming, Xbox and Riot — plus any manual `.exe` — and puts them on one shelf.

It needs no account and asks for no store passwords. Your data stays on your own PC.

Questions, bugs and ideas: [join the Discord](https://discord.gg/z57rZAVhb).

![The Lobby library: a dark sidebar, a continue-playing banner and a grid of game covers with launcher badges](screenshots/release/library.jpg)

- One shelf for every launcher, each card carrying its store badge.
- Play from the card, through the game's own launcher or its `.exe`.
- Console games too: point it at a ROM folder and it launches your emulator.
- Favorites, collections, tags, backlog status, stars and notes.
- Playtime, a weekly chart and a yearly recap, all kept locally.
- Five themes, any accent colour, card size from 150 to 280 pixels.

**Supported launchers:** Steam, Epic Games, EA, GOG, Battle.net, Ubisoft Connect, Rockstar, Wargaming, Xbox / Microsoft Store, Riot.

## What it does

**One shelf for every launcher.** Lobby scans the libraries your launchers already keep on disk — Steam, Epic, EA, GOG, Battle.net, Ubisoft Connect, Rockstar, Wargaming, Xbox / Microsoft Store and Riot — and shows them as one grid of cover cards. Each card carries the badge of the store it came from, so a Steam copy and a Battle.net copy never look the same at a glance.

**Play from the card.** A click starts the game the way its own launcher would: Steam protocol, Epic link, EA `link2ea`, Ubisoft `uplay`, Riot client, or the game's own `.exe`. Lobby never downloads a game and never installs one behind your back.

**Console games too.** Point Lobby at a ROM folder per console and it finds the emulator you already installed — 21 presets, from DuckStation and PCSX2 to Dolphin, Ryujinx, mGBA and ScummVM — then launches it full screen with the ROM loaded. Box art is looked up automatically in the [libretro thumbnail database](https://thumbnails.libretro.com/), and art you keep next to the ROM wins over that.

![The Emulators tab: a ScummVM game card with its box art, the console badge and a ROM folders button](screenshots/release/emulators.jpg)

**Your own organisation.** Favorites, collections, tags, backlog status (Playing / Finished / Wishlist / Dropped) with 1–5 stars and a note, custom cover images, per-game launch options, hide and restore. Search, filter chips and sorting by name, last played, playtime or when you added it.

**Playtime that is actually yours.** Steam's own local playtime is read from its config. For launchers that keep nothing on disk, Lobby counts the sessions you start through it. The Stats page turns that into a weekly chart, your most played games and a yearly recap you can save as an image.

**Looks how you want.** Five theme presets (Void, Amoled, Midnight, Glass, Light), any accent colour, and a card-size slider from 150 to 280 pixels.

![Settings: theme presets, accent colours, card size and the launcher list with detected / not found states](screenshots/release/settings.jpg)

## Download

Grab version 1.3.1 from the [Releases page](../../releases/latest):

- **Installer** — `Lobby_1.3.1_x64-setup.exe`, 3.95 MiB (4,140,136 bytes). Installs per user, adds a Start menu entry.
- **Portable** — `Lobby_1.3.1_portable_x64.exe`, 12.31 MiB (12,907,520 bytes). One file, no installer; copy it anywhere and run it.

Windows 10 or 11, 64-bit. The app uses the WebView2 runtime, which Windows already ships.

## Build from source

You need:

- **Node.js 20+**
- **Rust** (stable, via [rustup](https://rustup.rs))
- **Visual Studio Build Tools** with the "Desktop development with C++" workload
- **WebView2** (already present on Windows 10/11)

```bash
git clone https://github.com/Charxyyyy/lobby-launcher.git
cd lobby-launcher
npm install
npm run dev          # frontend only, in a browser at http://localhost:1420
npm run build:tauri  # release build + NSIS installer
```

`npm run build:tauri` writes the app to `src-tauri/target/release/lobby.exe` and the installer to `src-tauri/target/release/bundle/nsis/`.

The frontend is React + Vite + Tailwind. The backend is Rust with Tauri 2: one scanner per launcher in `src-tauri/src/scanners/`, the commands the UI calls in `src-tauri/src/commands.rs`, and the emulator shelf in `src-tauri/src/scanners/emulators.rs`.

## Where your data lives

Everything is local, in a `lobby_data` folder next to the Lobby program:

| File | What is in it |
| --- | --- |
| `settings.json` | Settings, per-game options, favorites, tags, statuses, tracked playtime, hidden games, ROM folders |
| `covers.json`, `images\` | Cover images and your own picks |
| `rom_covers.json`, `romcovers\` | Cached box-art lookups for console games |
| `installs.json`, `library_integrations.json` | Install progress and launcher paths |

With the installer, that is inside the program folder it installs to. With the portable exe, it is beside the exe, so you can move both together. Delete that folder and Lobby starts clean. Nothing is uploaded anywhere, and there is no account to sign in to.

## FAQ

**Does it need my store passwords?** No. Lobby reads the library files your launchers already write to disk. It never asks for a login and never talks to a store account.

**Is my data uploaded?** No. There is no server, no telemetry and no analytics. The only network requests are cover-art lookups: Steam's public CDN for PC games, and the libretro thumbnail server for console games.

**Does it download or install games?** No. It launches what is already installed. For owned-but-uninstalled Steam titles it can hand the install to Steam, which does the downloading.

**Does it download emulators or ROMs?** No. It finds the emulator you installed and reads the ROM folders you picked.

**Why is a game missing?** Its launcher may not be installed, or the library may live somewhere unusual. Settings → Launchers has a "Change path" button per store, and "Add .exe" on the library toolbar takes any game by hand.

**Why does a console game show a gradient instead of box art?** The thumbnail database has no match for that title. Drop a `<game>.png` next to the ROM (or in a `media/box2d` folder), or right-click the card and pick "Change cover".

**Is it open source?** Yes, MIT. See [LICENSE](LICENSE).

## Credits

- [Tauri](https://tauri.app) for the desktop shell, and [Rust](https://www.rust-lang.org) behind it.
- [React](https://react.dev), [Vite](https://vite.dev) and [Tailwind CSS](https://tailwindcss.com) for the interface.
- [Lucide](https://lucide.dev) for the icons.
- [libretro-thumbnails](https://github.com/libretro-thumbnails/libretro-thumbnails) for the console box art, and Steam's public CDN for PC cover art.
- The mark is a shelf with a lime case, drawn in ink `#0B0D10`, lime `#C6F24E` and paper `#F4F4F0`.
- Every emulator Lobby launches belongs to its own authors. Lobby only starts them.

Lobby Launcher is not affiliated with Valve, Epic Games, EA, GOG, Blizzard, Ubisoft, Rockstar, Wargaming, Microsoft or Riot Games. Game names and artwork belong to their owners.

## License

[MIT](LICENSE)
