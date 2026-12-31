# SmoothDeskEXT

Lightweight Windows 11 glass bar, Start, File Explorer, Task Manager, and productivity shell.

## Features
- **Windows 11 Start & `Win+X`:** Compact `640px` Start (`4×4` Pinned grid, alphabetical `All apps` `View: List`/`Grid` toggle, quick footer icons) + native `Win+X` right-click menu
- **Universal Music Hub (`Win+Shift+Y`):** Dedicated `Music` bar island with Hover-to-Peek, unified mini-player (Browser/SMTC + YouTube Music search, queue, & synced lyrics via `yt-dlp`/`mpv`), and 9-style GPU taskbar visualizer (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom` JSON themes - see [docs/VISUALIZERS.md](docs/VISUALIZERS.md), `0%` idle CPU)
- **Status Pill Context Menus:** Individual Windows 11-style right-click menus on Network, Sound, and Battery icons
- **Launcher, `Alt+Tab` & Wallhaven:** Native `Alt+Space` ad-free launcher (`Everything` IPC, `>` commands, `m <song>`, `wp` / `Win+Shift+W`), `Alt+Tab` search, and Wallhaven (`Local` | `Wallhaven`, `16x9`/`16x10`/`21x9`)
- **Resizable Settings & Quick Tools:** Non-topmost resizable Settings, Screen OCR, Disk `Clean Temp`, Window Toss, spinning Wi-Fi refresh + saved Wi-Fi fallback, and Companion Style Sync (`Glass`/`Sakura`/`Lagoon`/`Ruby`)
- **Clean Install & Live OTA:** Single-folder install, live `%`/`MB` progress, and SHA-256 verified updates via [GitHub Releases](https://github.com/Not-RK/SmoothDeskEXT/releases)

## Download
- [Latest Release](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)

## Credits & License
Licensed under **GNU GPLv3** ([LICENSE](LICENSE), [NOTICE](NOTICE)). Built upon & inspired by:
- [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop) & [fursonek/smooth](https://github.com/fursonek/smooth) — base Windows 11 shell & glass compositor
- [HuhDept/WinRust](https://github.com/HuhDept/WinRust) — Explorer, Task Manager & feature inspirations
- LastWave YT Music engine ([LICENSE.lastwave](LICENSE.lastwave)) — native YouTube Music & `mpv` playback
- [Wallhaven](https://wallhaven.cc), [LRCLIB](https://lrclib.net), & [Lastwave Lyrics](https://clashgram.org) ([Clash-Projects/LastWaveLyricsAPI](https://github.com/Clash-Projects/LastWaveLyricsAPI)) — wallpaper & synced lyrics APIs
