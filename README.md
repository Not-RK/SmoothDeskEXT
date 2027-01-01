<div align="center">
  <img src="docs/images/hero.webp" alt="SmoothDeskEXT" width="100%">

  <p><strong>Lightweight Windows 11 glass shell — taskbar islands, Start, File Explorer, Task Manager, Music Hub, and a 9-style GPU visualizer with custom JSON themes.</strong></p>

  [![Release](https://img.shields.io/github/v/release/Not-RK/SmoothDeskEXT?style=for-the-badge&label=release)](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)
  [![License](https://img.shields.io/badge/license-GPL--3.0-blue?style=for-the-badge)](LICENSE)
  [![Platform](https://img.shields.io/badge/platform-Windows%2011-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](#)
  [![Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)](#)

  [Download](#download) · [Showcase](#showcase) · [Visualizer themes](docs/VISUALIZERS.md) · [Credits](#credits--license)
</div>

---

## Showcase

### Feature clips

Real SmoothDeskEXT clips (muted, looped).

| Music Hub | Wallpaper panel |
|---|---|
| ![Music Hub: search YouTube Music and play a track](docs/images/music-hub.gif) | ![Wallpaper panel: Local gallery and Wallhaven search](docs/images/wallpaper.gif) |
| **Visualizer styles** | **Custom visualizer live** |
| ![Switching visualizer styles and picking a custom Aurora Pulse theme](docs/images/visualizer-styles.gif) | ![Aurora Pulse custom visualizer running above the music pill](docs/images/visualizer-live.gif) |
| **Vertical bar (right edge)** | **Custom visualizer settings** |
| ![Vertical bar on the right edge of the screen](docs/images/vertical-bar.gif) | ![Visualizer style and custom theme settings](docs/images/custom-settings.gif) |

- **Music Hub:** search YouTube Music, pick a track, and get the now-playing card with seek and controls on the bar.
- **Wallpaper panel:** built-in **Local** gallery and **Wallhaven** search, applying wallpapers live from the bar panel.
- **Visualizer styles / live / settings:** switch built-in styles and a custom `Aurora Pulse` theme, see it running above the music pill, and manage themes from **Settings → Bar → Music** (`Open folder` / `Reload`).
- **Vertical bar:** set **Bar → Position → Right** and the whole bar becomes an upright strip on the right edge.

### Upstream visuals & original screenshots

SmoothDeskEXT builds on the original Smooth projects. To see each author's own project and its original screenshots, click through the repository links:

- **[laroping/smooth-desktop](https://github.com/laroping/smooth-desktop)** - base Windows 11 shell & glass compositor architecture; source of the upstream tour and screenshots below.
- **[fursonek/smooth](https://github.com/fursonek/smooth)** - original Smooth glass bar & motion design.
- **[HuhDept/WinRust](https://github.com/HuhDept/WinRust)** - Explorer, Task Manager, picker, and OCR/TempClean/Window Toss inspirations.

**Animated tour** (compiled from upstream Smooth Desktop visuals: dark/light glass, Start, Settings, Files, Task Manager, Launcher, Clipboard) - click to open the original project:

[![SmoothDeskEXT animated UI tour](docs/images/showcase.webp)](https://github.com/laroping/smooth-desktop)

**Upstream screenshots** - click any image to open the original project:

| Dark glass | Light glass |
|---|---|
| [![Dark theme](docs/images/dark.webp)](https://github.com/laroping/smooth-desktop) | [![Light theme](docs/images/light.webp)](https://github.com/laroping/smooth-desktop) |
| **Settings** | **Launcher search** |
| [![Settings](docs/images/settings.webp)](https://github.com/laroping/smooth-desktop) | [![Launcher search](docs/images/search.webp)](https://github.com/laroping/smooth-desktop) |
| **File Explorer (`--files`)** | **Task Manager (`--tasks`)** |
| [![Files](docs/images/files.webp)](https://github.com/laroping/smooth-desktop) | [![Tasks](docs/images/tasks.webp)](https://github.com/laroping/smooth-desktop) |
| **Clipboard history** | **Upstream banner** |
| [![Clipboard](docs/images/clipboard.webp)](https://github.com/laroping/smooth-desktop) | [![Banner](docs/images/banner.webp)](https://github.com/laroping/smooth-desktop) |

### Custom visualizer theme preview

![Aurora Pulse custom visualizer theme](docs/images/visualizer-aurora.webp)

*Illustrative render of the included `Aurora Pulse` JSON theme (32 purple glow bars, 32 cyan bars, pink peak dots, and edge rings drawn above the pill row).*

---

## Music visualizer — 9 styles + custom JSON themes

SmoothDeskEXT ships **8 built-in GPU styles** plus **Custom** JSON themes:

| Style | Look |
|---|---|
| `Glow` | Soft breathing aura around the taskbar pills |
| `Bars` | Slim top-edge equalizer bars |
| `Wave` | Smooth continuous wave ribbon |
| `Border` | Crisp reactive rim around each pill |
| `Rings` | Concentric pulse rings |
| `Mirror` | Symmetric centre-mirrored EQ bars |
| `Dots` | LED matrix dot columns |
| `Spark` | Heartbeat / ECG spark line |
| `Custom` | Your own layers from a JSON theme file |

- Themes live in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<name>.json`.
- Pick **Settings → Bar → Music → Visualizer style → Custom** and choose a theme from the **Custom theme** dropdown.
- The folder is re-read every time the picker opens (plus **Open folder** / **Reload** buttons); invalid themes are skipped with a clear warning instead of breaking the app.
- Full schema, coordinate system, examples, AI generator prompt, and troubleshooting: **[docs/VISUALIZERS.md](docs/VISUALIZERS.md)**.

---

## Synced lyrics - 1, 2, 3

The Music island is also a live lyric line: it follows whatever is playing, whether that is YouTube Music or any other Windows player (Spotify, browser, ...) through the Windows media session (SMTC).

1. **Pill sings live.** While a song with timed lyrics is playing, the Music island shows its current line with a karaoke fill that sweeps left to right in time, with a small `title · artist` line above it. Without timed lyrics it stays on the title and artist as before.
2. **Hover or left-click for the lyrics sheet.** Pointing at the Music island peeks a floating Lyrics sheet above it (it leaves when the pointer does). Left-click pins it (`PINNED` chip; click the island again or click away to close). The sheet shows cover, title, artist, play/pause, `LIVE LYRICS`, five centred lines around the one being sung (the current line is large and fills karaoke-style), plus elapsed / total time, a progress bar and the pin hint.
3. **Right-click for the full Music Hub.** Right-clicking the Music island opens the Music Hub (`Win+Shift+Y`), whose **Lyrics** tab shows the same karaoke fill over the full lyric list.

- **Sources:** YouTube Music lyrics (LastWave) while YouTube Music is playing; otherwise synced lines fetched for the Windows media session from [LRCLIB](https://lrclib.net) (with the LastWave Lyrics API as fallback).
- **Empty states:** a lookup still in flight shows **Finding lyrics.**; a track without lyrics shows **No lyrics for this track** in the sheet (and **No lyrics available** in the Music Hub tab) while the pill falls back to the title and artist.
- **Where it works:** lying and upright bars, floating panels and grown-from-bar panels alike - the lyrics sheet always floats above the Music island. The Music Hub's **Lyrics** tab keeps the plain waterfall list when lines are not timed.
- **Code:** `crates/shell/src/views/lyrics.rs` (sheet, `Lines`, karaoke fill), `views/bar.rs` (`music_island`), `views/music.rs` (Lyrics tab), `app.rs` (`want_lyrics`, `yt_fetch_current_lyrics`, karaoke timer).

---

## Features & our modifications

### Music Hub + native YouTube Music
- **Universal Music Hub (`Win+Shift+Y`):** dedicated `Music` bar island with Hover-to-Peek, unified mini-player (Browser/SMTC + YouTube Music search, results, queue, synced lyrics via `yt-dlp`/`mpv`).
- **Live beat-synced lyrics:** the Music island sings the current synced line (karaoke fill); hover or left-click it for the floating Lyrics sheet, right-click for the Music Hub - see [Synced lyrics - 1, 2, 3](#synced-lyrics---1-2-3).
- **Native YT Music engine:** vendored LastWave crates (`lastwave-core`, `lastwave-os`, `lastwave-audio`, `lastwave-ytmusic`) with single `mpv` owner, search, cover art, play/pause, next/prev, seek, Stop, queue, and lyrics.
- **Account sign-in with a pasted cookie:** paste the `Cookie` request header from a signed-in `music.youtube.com` tab into the panel's paste card; the cookie is stored locally (DPAPI-encrypted), never uploaded or logged.
- **Music panel Home, History & Playlist tabs:** Quick dial, recent songs and recommendations on Home, `Home | Results | Queue | History | Playlist` tabs, compact now-playing footer, account sheet (Replace cookie / Sign out) and **Close YT service** with confirmation.
- **Music pill size & Lyrics sheet controls:** Dynamic/Fixed pill width and **Show live lyric on pill** toggle (`Settings → Bar → Music`); the Lyrics sheet has a mini-player, clickable seek bar and clickable lyric lines.
- **Launcher commands:** `music` / `>music` opens the hub; `m <song>` / `>m <song>` opens search results without auto-playing.
- **Music Bridge (legacy mode):** `m <song>` + headless `yt-dlp`/`mpv` streaming, `Settings → Bar → Music` dependency status and 1-click `winget` setup.

### Visualizer
- **9 styles** (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`), GPU-composited, `0%` idle CPU, active only while music plays.
- **Custom JSON themes:** layers (`rect`/`circle`/`ring`), live audio expressions (`b0..b4`), DPI-aware placement, `behind`/on-top modes, invalid-theme warnings, auto-reload in the picker, starter example theme, and docs in [docs/VISUALIZERS.md](docs/VISUALIZERS.md).

### Start, Launcher & Search
- **Windows 11 Start + `Win+X`:** compact `640px` Start with 4×4 Pinned grid, **drag-and-drop folders** (drag to group, click to rename, drag out to ungroup, right-click manage), alphabetical `All apps` with `List`/`Grid` toggle, quick footer icons, and Windows account picture.
- **Ad-free Launcher (`Alt+Space`):** voidtools `Everything` IPC search, `>` commands (`>lock`, `>sleep`, `>clean`, `>ocr`, `>pause`, `>stop`, …), `d:`/folder shortcuts, `wp` / `Win+Shift+W` Wallhaven panel, web fallback only when needed.
- **`Alt+Tab` switcher:** live window grid with always-visible multi-word search.

### Settings, Look & Bar
- **Resizable, movable Settings** (non-topmost), search inside Settings, and **What's new** guide cards in **About**.
- **Icon theme packs:** replace app icons and UI symbols with Freedesktop icon themes (`Settings → Appearance → Icons`); **Get icon themes** downloads Colloid, Reversal, Candy Icons, Numix Circle, Paper or Papirus on demand and applies them automatically (no GPL artwork bundled).
- **Merged glass dock:** `Settings → Bar → Merge islands into one dock` joins the bar islands into one continuous glass pill with thin dividers; the visualizer follows the whole dock.
- **46-page Windows 11 Settings search** (`Touchpad`, `Ethernet`, `VPN`, `Proxy`, `Game Mode`, `Privacy`, `Recovery`, …) directly from Launcher/Start.
- **Vertical / upright bar** on Left or Right screen edge with upright clock and floating panels.
- **Battery icon styles** (Classic / Ring / Pill), custom clock patterns + seconds preview, colored battery %, **Lock Islands**, **Same Height**, **Round Corners** slider (`0–100%`).
- **Full-width glass bar strip** (`Off` / `When a window fills the screen` / `Always`), **Show desktop** inside the Status pill, **Hide pill / Music island when idle**.
- **Status pill context menus** (Network / Sound / Battery) and **Bluetooth quick connect** (left/right click).
- **Companion Style Sync** for Explorer/Task Manager (`Glass`, `Sakura`, `Lagoon`, `Ruby`).

### Input, Productivity & System
- **Precision touchpad gestures:** native 3-finger / 4-finger swipes and taps with Windows gesture gating.
- **Mac-style Quick Look** in Files (`Space` tap to preview, long-press/release to close).
- **Discord / Electron notification deep-link** and **1.5s instant notification polling**.
- **Tools:** Screen OCR to clipboard, Disk `Clean Temp`, Window Toss, Wallhaven wallpapers (`Local` | `Wallhaven`, `16x9`/`16x10`/`21x9`, `Toplist`/`New`/`Hot`, infinite load).
- **Wi-Fi saved-profile fallback** when scan is blocked without Location.
- **Clean single-folder installer & live OTA:** `%`/`MB` progress, SHA-256 verification, AV-safe swap with retry/rollback, Start Menu shortcut and uninstall entry.

---

## Download

- **Stable:** [Latest Release](https://github.com/Not-RK/SmoothDeskEXT/releases/latest) (`SmoothDeskEXT.exe` + `SHA256SUMS.txt`).
- **Dev build:** run the **artifact** workflow (`workflow_dispatch`) and download the `SmoothDeskEXT-dev` artifact, or build locally:

```powershell
cargo build --release -p smooth-shell
# output: target\release\SmoothDeskEXT.exe
```

- **Tests:**

```powershell
cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell
```

---

## Credits & License

SmoothDeskEXT is distributed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE), [NOTICE](NOTICE), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Built upon & inspired by:

- **[laroping/smooth-desktop](https://github.com/laroping/smooth-desktop)** — base Windows 11 shell & glass compositor architecture.
- **[fursonek/smooth](https://github.com/fursonek/smooth)** — original Smooth glass bar & motion design.
- **[HuhDept/WinRust](https://github.com/HuhDept/WinRust)** — Explorer, Task Manager, picker, and OCR/TempClean/Window Toss inspirations (licenses in [`licenses/winrust/`](licenses/winrust/)).
- **[Clash-Projects/LastWave-CLI](https://github.com/Clash-Projects/LastWave-CLI)** — vendored LastWave YT Music engine crates (`crates/lastwave-*`), under GPL-3 ([LICENSE.lastwave](LICENSE.lastwave)); terminal application base portions © 2026 parda21 (MIT, reproduced in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)).
- **[Clash-Projects/firebird](https://github.com/Clash-Projects/firebird)** — native stream cipher and InnerTube client profile portions adapted in the LastWave engine.
- **[Wallhaven](https://wallhaven.cc)** — online wallpaper catalogue/API.
- **[LRCLIB](https://lrclib.net)** and **[LastWave Lyrics API](https://github.com/Clash-Projects/LastWaveLyricsAPI)** (`clashgram.org`) — synced lyrics lookups.
- **Optional user tools (never bundled):** `yt-dlp`, `mpv`, and voidtools `Everything`.

Visualizer theme guide & AI prompt: **[docs/VISUALIZERS.md](docs/VISUALIZERS.md)** · Design notes: **[docs/DESIGN.md](docs/DESIGN.md)** · Changelog: **[CHANGELOG.md](CHANGELOG.md)** · Contributor/agent guide: **[AGENTS.md](AGENTS.md)**.
