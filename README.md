<div align="center">
  <img src="docs/images/hero.webp" alt="SmoothDeskEXT — All-in-one suite. Lightweight by design." width="100%">

  <p><strong>Windows 11 glass shell — taskbar, Start, Files, Task Manager, Music &amp; Visualizer</strong></p>

  [![Release](https://img.shields.io/github/v/release/Not-RK/SmoothDeskEXT?style=for-the-badge&label=release)](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)
  [![License](https://img.shields.io/badge/license-GPL--3.0-blue?style=for-the-badge)](LICENSE)
  [![Platform](https://img.shields.io/badge/platform-Windows%2011-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](#)
  [![Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=for-the-badge&logo=rust&logoColor=white)](#)

  [Showcase](#showcase) · [Features](#features) · [Synced lyrics](#synced-lyrics) · [Visualizer](#visualizer) · [Download](#download) · [Credits](#credits)

  <sub>Author reference screenshots: [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop#see-it) · [fursonek/smooth](https://github.com/fursonek/smooth) · [HuhDept/WinRust](https://github.com/HuhDept/WinRust#see-it)</sub>
</div>

---

## About

SmoothDeskEXT replaces the default Windows 11 shell with a fast, glassy desktop in Rust. One lightweight app with its own bar, Start menu, file manager, task manager, launcher, music player and visualizer.

## Showcase

<img src="docs/images/banner-wide.webp" alt="SmoothDeskEXT wide banner — glass dock, music island and visualizer" width="100%">

<p align="center"><sub>Wide banner — glass dock, music island and visualizer</sub></p>

| Wallpaper panel + YouTube Music Hub | Synced lyrics sheet |
|:---:|:---:|
| <img src="docs/images/promo-interfaces.webp" alt="SmoothDeskEXT Wallpaper panel and YouTube Music Hub" width="100%"> | <img src="docs/images/promo-lyrics.webp" alt="SmoothDeskEXT YouTube Music with live synced lyrics sheet" width="100%"> |

## Features

- **Glass taskbar** — floating islands or one merged glass dock, horizontal or upright (left/right), full-width glass strip, battery styles, lock islands, same height and round corners.
- **Start menu** — 4×4 pinned grid with drag-and-drop folders, All apps (list / grid), Windows account picture and the Win+X menu.
- **Launcher & search (`Alt+Space`)** — app search, 46-page Windows Settings search, `>` commands, Wallhaven wallpapers and Quick Look.
- **Files** — Rust file manager with tabs, smooth scrolling, Quick Look (`Space`), recycle bin and archive support.
- **Task Manager** — lightweight native task manager with process icons, performance graphs and startup apps.
- **Music Hub** — YouTube Music search and playback, sign-in with a pasted cookie stored encrypted on your PC, Home / History / Playlists and Close YT service.
- **Live synced lyrics** — karaoke line on the Music island and a floating Lyrics sheet.
- **Visualizer** — 9 styles plus custom JSON themes, only active while music plays.
- **Icon themes** — Colloid, Reversal, Candy Icons, Numix Circle, Paper and Papirus with one-click download in Settings (nothing bundled).
- **Extras** — touchpad gestures, notifications, clipboard history, screen OCR, Clean Temp, Window Toss, Bluetooth quick connect and Wi-Fi fallback.
- **Installer + live OTA updates** with SHA-256 verification, rollback and a Start Menu shortcut.

## Synced lyrics

1. Play a song — the Music island sings the current line with a karaoke fill.
2. Hover or click the Music island to open the floating Lyrics sheet.
3. Right-click the Music island for the full Music Hub (`Win+Shift+Y`).

Sources: YouTube Music lyrics, [LRCLIB](https://lrclib.net) and the LastWave Lyrics API.

## Visualizer

`Glow` · `Bars` · `Wave` · `Border` · `Rings` · `Mirror` · `Dots` · `Spark` · `Custom`

Custom JSON themes live in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`. Pick **Settings → Bar → Music → Visualizer style → Custom** to choose a theme. Full guide: [docs/VISUALIZERS.md](docs/VISUALIZERS.md).

## Download

**Stable — [Latest Release](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)** (`SmoothDeskEXT.exe` + `SHA256SUMS.txt`)

**Dev build** — run the `artifact` workflow → `SmoothDeskEXT-dev`

```sh
cargo build --release -p smooth-shell
# output: target\release\SmoothDeskEXT.exe

cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell
```

## Credits

- [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop) — base Windows 11 shell & glass compositor
- [fursonek/smooth](https://github.com/fursonek/smooth) — original glass bar & motion design
- [HuhDept/WinRust](https://github.com/HuhDept/WinRust) — Files, Task Manager, picker & tool ideas
- [Clash-Projects/LastWave-CLI](https://github.com/Clash-Projects/LastWave-CLI) — YouTube Music engine (GPL-3)
- [Clash-Projects/firebird](https://github.com/Clash-Projects/firebird) — stream cipher & InnerTube profile parts
- [Wallhaven](https://wallhaven.cc) — wallpapers · [LRCLIB](https://lrclib.net) & [LastWave Lyrics API](https://github.com/Clash-Projects/LastWaveLyricsAPI) — synced lyrics
- **Optional tools (not bundled)** — yt-dlp, mpv, voidtools Everything

> **Reference — original author screenshots**
>
> SmoothDeskEXT is built on these projects. Click to see each author's own screenshots and design for reference:
>
> - [laroping/smooth-desktop — See it](https://github.com/laroping/smooth-desktop#see-it) — original dark/light glass, Start and search screenshots
> - [fursonek/smooth — README screenshots](https://github.com/fursonek/smooth) — original glass bar, clipboard pill and light theme
> - [HuhDept/WinRust — See it](https://github.com/HuhDept/WinRust#see-it) — Files, Task Manager and tools the project takes inspiration from
> - [Clash-Projects/LastWave-CLI](https://github.com/Clash-Projects/LastWave-CLI) — YouTube Music engine and its original previews

## License

SmoothDeskEXT is free software under the **GNU General Public License v3.0**. See [LICENSE](LICENSE), [NOTICE](NOTICE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

More: [docs/DESIGN.md](docs/DESIGN.md) · [CHANGELOG.md](CHANGELOG.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [AGENTS.md](AGENTS.md)
