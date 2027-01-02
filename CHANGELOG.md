# Changes

## 1.6.0

### New

- **4-Mode Touchpad Gestures (`Settings -> Shortcuts`):** Choose between **Default** (built-in 10 gestures), **Windows** (reads `HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad` and mirrors native 3/4-finger actions including **3-finger tap = Middle click** via `SendInput`), **Custom** (per-gesture action mapping), or **Off**, plus an **Invert swipe direction** toggle.
- **Performance Mode (`Settings -> General`):** `Auto` | `On` | `Off` mode with low-end hardware auto-detection (CPU cores ≤ 2, RAM < 4 GB, or Microsoft Basic Render Driver). Disables live blur, heavy shadows, spring delays, Genie, and edge glow while **keeping the Music Visualizer ON**.
- **Keep Glass When Windows Transparency Is Off (`Settings -> Appearance`):** `look.force_glass` keeps frosted wallpaper glass blur active in the shell and companion apps even if Windows Transparency effects are turned off.

### Better

- **Wallhaven Disk Cache + Zero Idle RAM:** Wallhaven thumbnails are cached on disk under `%LOCALAPPDATA%\SmoothDeskEXT\cache\wallhaven\` (auto-pruned after 24 hours) for instant reopen and evicted from RAM when the panel closes.
- **Adaptive Blur Radius Cap:** Caps D2D blur radius at `15.0 * scale` (max `22px`) for smoother high-DPI GPU performance.

## 1.5.0

### New

- **Glass Explorer & Glass Menus (upstream sync):** Ported `laroping/smooth-desktop` Glass Explorer overhaul (split/dual-pane view, frosted glass backdrop, album cover details, rounded glass right-click menus).
- **Smooth Terminal:** Built-in glass terminal (`--terminal`) supporting PowerShell & Command Prompt tabs in one frosted window.
- **Compact & Resizable Start Menu:** Balanced Compact default (`540 × 600 px`) with Settings-style right-edge, bottom-edge, and bottom-right corner drag resize (`search.start_size` persisted to `config.toml`) and proportional icon/tile scaling.
- **Clipboard QR Codes (`Win+V`):** Generate scannable QR codes directly inside the clipboard panel for any copied URL/link.
- **Bar Edge Glow Toggle:** `Settings -> Bar -> Glow at the edge` lets you turn off the auto-hide screen-edge bloom.

### Better

- **Fresh Environment Launch:** `WM_SETTINGCHANGE` (`Environment`) now refreshes the shell's environment block so newly installed CLI tools / updated `PATH` entries work immediately without restarting SmoothDeskEXT.
- **App Click Cycle:** Clicking an app icon cycles cleanly to the next window even when another window sits behind it.
- **Faster Clipboard Search:** `Win+V` text indexing now slices directly without extra char-by-char allocation.

### Fixed

- **Permanent Mode Autostart Race:** Added a 6-second delayed verification & retry pass in `autostart.rs` for `Run` `.exe` entries and UWP Store startup tasks so OEM Control Centers (keyboard LED / power mode) initialize reliably after reboot.
- **Full-Screen Desktop Bar Visibility:** Fixed bar staying visible on the desktop when a full-screen window sits behind it (`desktop_shown()`).
- **Screenshot Keyboard Focus:** Restores focus to the previous foreground window after closing the screenshot overlay.

## 1.4.0

### New

- **Icon theme packs:** replace app icons and interface symbols with Freedesktop icon themes placed in `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes\<Theme>\index.theme` (`Settings -> Appearance -> Icons`). Reads `index.theme`, `Directories`, `ScaledDirectories`, `Inherits` (incl. `48x48@2x` and `apps/symbolic`), resolves symlink-as-text entries, rasterises SVGs with `resvg`, tints symbolic UI icons with the call-site colour and falls back to the original Fluent glyph when a symbol is missing. Config key `[bar] icon_theme` (empty = original icons); manual overrides still win for app icons.
- **One-click icon theme downloads:** Settings -> Appearance -> Icons -> **Get icon themes** lists Colloid, Reversal, Candy Icons, Numix Circle (+ Numix base), Paper and Papirus and downloads them from their authors' public GitHub repositories into `icon-themes`, with progress, staging-folder validation, reload and auto-apply. Nothing is bundled with the app, keeping GPL-3.0 artwork out of the build. The icon theme picker menu also has **Get icon themes**.
- **Merged glass dock:** `Settings -> Bar -> Merge islands into one dock` joins the bar islands into one continuous glass pill with thin dividers; the bar visualizer (and custom themes) now follow the whole merged dock instead of each island.
- **YouTube Music account + Home, History & Playlist tabs:** the music panel now opens on a Home tab with Quick dial, recent songs and recommendations, plus `Home | Results | Queue | History | Playlist` tabs and a compact now-playing footer. Sign in by pasting the `Cookie` request header from a signed-in `music.youtube.com` tab into the in-panel paste card (masked, 16k-char paste limit, Apply/Cancel); the cookie is stored DPAPI-encrypted under `%LOCALAPPDATA%` only, never uploaded or logged. Signed-in account sheet: Replace cookie, Sign out, Open settings.
- **Close YouTube Music service:** a `Close YT service` button in the music panel header with an in-panel confirmation ends the YouTube Music engine (shutting down its `mpv`/`yt-dlp` children) and lets you restart it from the panel whenever you want.
- **Music pill sizing + Lyrics sheet controls:** Settings -> Bar -> Music gains **Music pill size** (Dynamic / Fixed), a **Fixed pill width** slider and a **Show live lyric on pill** toggle. The floating **Lyrics** sheet has a mini-player row (previous / play-pause / next), a clickable seek bar, clickable synced lyric lines and a pin button.
- **App right-click menu:** adds **App settings** (Windows Apps settings) and **Pin to Start / Unpin from Start**, grouped Windows 11 style.

### Better

- Timed lyrics for signed-in YouTube Music are fetched anonymously, with the LastWave API tried before LRCLIB and YouTube plain text kept only as a fallback, so karaoke lyrics work again while signed in.
- Cookie sign-in now accepts a bare cookie list, a `Cookie:` line, a newline-separated header block, or a flattened "Copy request headers" block, and signs requests with multi-scheme `SAPISIDHASH` / `SAPISID1PHASH` / `SAPISID3PHASH` headers while finding the right `X-Goog-AuthUser` account index.

### Fixed

- Merged-dock visualizer styles (Glow, Border, Rings) now outline the whole dock with one averaged band value instead of drawing per-island pills.
- Pasted cookie sign-in no longer fails when the whole request header block is pasted into the one-line field.
- Stale browser cookie exports are swept at startup and on service close; old browser cookie reading and the account picker are removed.

## 1.3.0

### New

- **Live synced lyrics:** the Music island now sings the current timed lyric line with a karaoke fill, with a small `title · artist` line above it. Hover or left-click the Music island to peek or pin a floating **Lyrics** sheet (cover, title, artist, play/pause, `LIVE LYRICS`, five centred lines around the current one, elapsed / total time, progress bar and pin hint); right-click opens the Music Hub. Works with YouTube Music lyrics and any Windows media session (SMTC) player (Spotify, browser, ...) via LRCLIB with LastWave Lyrics fallback, including `Finding lyrics.` and `No lyrics for this track` states. The Music Hub's **Lyrics** tab uses the same karaoke fill.
- **Custom visualizer themes + 4 new styles:** 9 styles now (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`). Custom JSON themes live in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<name>.json` with layers (`rect`/`circle`/`ring`), live audio expressions (`b0..b4`), DPI-aware `behind` / on-top placement, invalid-theme warnings, auto-reload when the picker opens, Open folder / Reload buttons, and `docs/VISUALIZERS.md`.

### Better

- Custom visualizer themes are re-read every time the Custom theme picker opens; invalid themes are skipped with a clear reason instead of breaking the app.
- README showcase now has six real SmoothDeskEXT feature GIF clips (Music Hub, Wallpaper panel, visualizer styles, live custom visualizer, vertical bar, custom visualizer settings) and an attributed upstream screenshots section linking to the original projects.
- README explains synced lyrics in a `Synced lyrics - 1, 2, 3` section.
- Settings -> About **What's new** cards now cover live lyrics and custom visualizer themes.

### Fixed

- Custom visualizer layers using audio bands (`b0..b4`) now compile (band keys mapped to `p.a..p.e`), and a failed custom build falls back to the built-in style instead of silently disappearing.

## 1.2.0

### New

- **4×4 Start Drag-and-Drop Folders:** Drag pinned apps onto one another in Start to create folders, click to rename, drag out to ungroup, and manage via right-click menu.
- **Expanded 46-Page Windows 11 Settings Search:** Search Windows 11 settings (Touchpad, Ethernet, VPN, Proxy, Game Mode, Privacy, Recovery, etc.) directly in `Alt+Space` / Start.
- **Precision Touchpad Gestures:** Native 3-finger and 4-finger touchpad swipes and taps with Windows gesture gating (`Settings -> General`).
- **Vertical / Upright Bar:** Place the bar along the Left or Right screen edge (`Settings -> Bar -> Place on the screen`) with upright clock and floating panels.
- **Mac-Style Quick Look:** Tap `Space` in Files to preview a file (stays open on tap, closes on long press/release).
- **Battery Icon Styles & Custom Clock:** Choose Classic, Ring, or Pill battery icons (`Settings -> Bar`), plus custom clock patterns with seconds preview (`Settings -> General`).
- **Full-Width Glass Bar Strip:** Optional continuous glass strip behind the bar (`Off` / `When a window fills the screen` / `Always`).
- **Settings Search, Bluetooth Quick Connect & Colored Battery %:** Search inside Settings, left/right-click Bluetooth quick connect, and color-coded battery percentage.
- **Lock Islands, Same Height & Round Corners Slider:** Lock island positions, equalize island heights, and adjust corner roundness (`0%`–`100%`).
- **Discord / Electron Notification Deep-Link & Windows Account DP:** Click Discord/Electron notifications to jump directly to the chat, and display your Windows account picture in Start.
- **1.5s Instant Notification Polling:** Fast `wpndatabase.db` change detection without waiting for Windows.
- **Settings → About "What's new":** Interactive guide cards with 1-click jump buttons to explore new features.

### Better & Fixed

- Fixed `Grab::Start` drag routing in `input.rs` so Start 4×4 drag-and-drop folders work smoothly.
- Fixed switching off startup with Windows after Permanent mode.
- Added typed-letter fade-in animation and rounded glass corner shadows.
- Explorer speedups and crash-safe screenshot handling.

## 1.1.2

### New

- Individual Windows 11-style right-click menus on the Status pill icons:
  - **Network:** `Diagnose network problems`, `Perform speed test`, `Network and Internet settings`
  - **Sound:** `Troubleshoot sound problems`, `Open volume mixer`, `Sound settings`
  - **Battery:** `Power and sleep settings`

## 1.1.1

### New

- Windows 11-style Start Menu layout (compact `640px` panel with 4×4 Pinned grid, alphabetical `All apps` `View: List` / `Grid` toggle, and quick footer icons for Documents, Downloads, File Explorer, Settings, Lock, Power) + native `Win+X` right-click menu on the Start button.
- Universal `Music` bar island (`Island::Music`) with compact Headphones idle icon (and `Hide Music island when idle` option) plus Hover-to-Peek (`220ms`) into the unified `What::Music` hub (top mini-player for Browser/SMTC or YT Music + YouTube Music search/results/queue/lyrics below).
- Resizable Settings sheet (right/bottom edge + bottom-right corner grip with live content reflow) and non-topmost behavior so normal app popups can appear above Settings.
- Spinning Wi-Fi Refresh icon in Quick Settings (`0%` idle CPU).

### Better

- Removed the legacy `Music` and `Music Bridge` rows from `Settings -> Home panel` so all music controls live under `Settings -> Bar -> Music`.
- Added `.github/workflows/artifact.yml` for on-demand `SmoothDeskEXT-dev` builds.

### Fixed

- Greeting `Pill` no longer shows duplicate `Pill::Media` when `Island::Music` or `YT Music Widget` is active.
- Taskbar audio visualizer now animates reliably for YT Music (`mpv`) and third-party/browser players.
- Wallhaven wallpapers now apply reliably from background download threads (COM initialization + `SPI_SETDESKWALLPAPER` fallback).

## 1.1.0

### New

- Native YouTube Music widget powered by the vendored LastWave YT Music engine (`crates/lastwave-{core,os,audio,ytmusic}`): search, cover art, title/artist, play/pause, next/prev, seek, Stop, queue, and synced lyrics.
- Global `Win+Shift+Y` hotkey (with keyboard-hook fallback) to toggle the Music widget.
- Launcher commands `music` / `>music` and `m <song>` / `>m <song>` open the Music widget with search results without auto-playing.
- Expandable `Settings -> Bar -> Music` section with `YT Music Widget` ON/OFF toggle, Visualizer options, and `yt-dlp` / `mpv` status + Install / Recheck controls.
- Upstream Smooth Desktop `v1.0.5` sync: smooth glass corners, dark-edge flash prevention, ungrouped Start folders, and split status-clock / date-time panel.

### Better

- Enabling `YT Music Widget` cleanly hides the old Home/Pill/Visualizer music UI and stops any legacy `mpv` IPC session; disabling it shuts down the YT engine and restores the legacy music UI.

## 1.0.10

### New

- The Settings sheet can be moved by dragging its top edge, like a title bar; it stays on the screen and keeps its place while switching pages.
- `Show desktop` now sits inside the clock and status pill at its right end, as a thin Windows 11 style divider and narrow strip (hover highlight, tooltip, click shows the desktop). The `Show desktop` switch under Settings → Bar → Islands still turns it on or off.

## 1.0.9

### New

- `Alt+Space` → `wp` / `>wp` opens the Local & Wallhaven wallpaper panel; it centers when the `Wallpaper` island is not on the bar.
- Global `Win+Shift+W` hotkey toggles the wallpaper panel, with a keyboard-hook fallback when the native hotkey is already taken.

### Better

- Glass style (`Style::Mac`) companion windows (built-in File Explorer and Task Manager) paint the same frosted accent ambient glows as the shell.
- `Show Desktop` stays inline in the bar order instead of being pinned to the screen corner.
- `CHANGELOG.md` now includes 1.0.1–1.0.8, and `AGENTS.md` documents the release checklist.
- CI and release workflows now also run `smooth-shell` and `smooth-platform` tests.

### Fixed

- The `wp` search row uses the translated `Wallpaper` title.
- `everything_has_a_translation` no longer mistakes `push_str("&q=")` for a translation call.
- The Home media card's `Open the player` hover glow no longer touches the `Another player` button.
- `Cargo.lock` workspace versions now match `Cargo.toml`.

## 1.0.8

### New

- Music Bridge: stream audio with `yt-dlp` + `mpv` from the launcher (`m <song>`), with one-click dependency setup in Settings.
- Live cover art, metadata and synced lyrics (`lrclib.net`, then `clashgram.org`) in the Home media card, with a Stop button and playback/seek routed to `mpv`.

### Better

- The build workflow no longer runs on `main` pushes; releases build only from `v*` tags.

## 1.0.7

### New

- Over-the-air updates show live progress (`%`, `MB`) in Settings, a ready toast, and a failure alert.

### Better

- OTA downloads stream progress, retry when antivirus locks the new exe (4 attempts), and clean stray exe files from the data folder.

## 1.0.6

### New

- Music Bridge: `m <song>` stream search, `>pause` / `>stop` commands, dependency check and 1-click `winget` setup.
- Companion style picker (`Auto` / `Glass` / `Sakura` / `Lagoon` / `Ruby`) for the built-in File Explorer and Task Manager, synced with the shell look (glass, tint, accent).

## 1.0.5

### Better

- `Bars` visualizer style is now crisp equalizer bars instead of dots.
- Home panel header clock/gear, `Lyrics` button, media spacing and bottom padding are aligned.

## 1.0.4

### Better

- Start and other Pill-owned panels stay visible with `Hide pill when idle` while a panel is open, and float when `Pill` is removed from the bar order.

## 1.0.3

### New

- Taskbar music visualizer with 4 GPU-composited styles (`Glow`, `Bars`, `Wave`, `Border`), active only while music plays; toggle and style picker in Settings → Bar.

## 1.0.2

### New

- `Alt+Space` uses the native `RegisterHotKey` with keyboard-hook fallback.
- `Alt+Tab` switcher keeps a compact search bar for 2+ windows and matches multi-word tokens across app name and title.
- Search prefers voidtools `Everything` IPC, adds drive/folder shortcuts (`d:`, `downloads`, …) and `>` commands.
- Wi-Fi shows saved profiles when Windows Location permission blocks live scans.

### Better

- Installer uses SmoothDeskEXT paths, exe name and uninstall key.

## 1.0.1

### New

- Rebranded to SmoothDeskEXT with its own exe, installer and GitHub Releases-based OTA updates.
- Screen OCR, Disk Temp Clean, Window Toss, on-demand synced lyrics, Pill hide option, 2-tab Wallhaven catalogue filtered to landscape ratios, and lighter RAM/thread defaults.

## 1.0.0

The first version of Smooth Desktop. It starts from Smooth 0.6.0 and the explorer and task manager of WinRust, and makes one program of them.

### New

- A file explorer with tabs, thumbnails, archives, search, renaming of many files and undo. Win+E, folders and shortcuts open in it.
- A look into the selected file with the space bar: pictures, Photoshop files, music and videos.
- A task manager with processes, performance, startup, services and rules. Ctrl+Shift+Esc opens it.
- The menu of the desktop, and pasting there, work like in the explorer.
- New versions install themselves while you are away, without a question. The switch is "Auto-update" under Settings â†’ About.
- Commands and tools of Windows in the search.

### Better

- One look and one way of moving for everything. Tabs, menus, dialogs and lists follow exact time, so nothing jumps.
- The text cursor glides and fades instead of blinking.
- The explorer opens without waiting for drives. Their names and free space are read in the background.
- Icons stand exactly in the middle of their highlight, and gaps are equal.
- Cut files fade at once, also while another program keeps the clipboard busy.
- Less memory and processor time at rest.

### Not here

- The limits of AI plans.

# Changes of Smooth, before this version

What follows was written for [Smooth](https://github.com/fursonek/smooth), by its authors.

## 0.6.0

### New

- Alt+Space opens a quick search in any program: one line in the upper part of the screen, with what it finds below. It can be switched
  off under Settings â†’ Shortcuts.
- Smooth speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings â†’ General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. Smooth also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings â†’ Bar â†’
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open Smooth in full-screen games too. They follow what you chose under Settings â†’ Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing Smooth leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, Smooth is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when Smooth starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- Smooth joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings â†’ Bar â†’ Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings â†’ Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings â†’ Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings â†’ Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings â†’ Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
