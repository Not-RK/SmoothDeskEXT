# SmoothDeskEXT — Agent Engineering & Handoff Guide

## 1. Hard Rules & Workflow
- **Repository:** `Not-RK/SmoothDeskEXT` (PUBLIC, default branch: `main`, GPL-3.0).
- **No Local Clone:** Edit files via GitHub API (`gh api`) or temporary scratch directory; keep the working directory clean of clones/binaries/secrets.
- **Privacy & Security (Strict):** NEVER commit personal usernames, real PC paths (`C:\Users\<name>\...`), local SSIDs, tokens, or secrets into the repo or `AGENTS.md` / `README.md`. Always use `%LOCALAPPDATA%`, `%APPDATA%`, `%USERPROFILE%`.
- **Single-Build Release Rule:**
  - `.github/workflows/ci.yml` only triggers on `pull_request` / `workflow_dispatch` (NOT on `main` push). After pushing to `main`, trigger it manually (`gh workflow run ci.yml --ref main`) or open a PR and wait for green before tagging.
  - `.github/workflows/release.yml` triggers ONLY on `v*` tag pushes and runs `cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell`, `cargo build --release -p smooth-shell`, `--version` + SHA256 verification, and publishes the GitHub Release.
  - NEVER push a `v*` tag or auto-install onto the user's PC without explicit confirmation.
  - **Release Checklist (before a `v*` tag):** 1) bump `[workspace.package] version` in `Cargo.toml`; 2) keep `Cargo.lock` in sync with the workspace version (run `cargo build` or update the six `smooth-*` `version` entries); 3) update `CHANGELOG.md`; 4) run the build workflow (`workflow_dispatch` or PR) and confirm green; 5) push the tag only after explicit user confirmation.
- **Translation Integrity Test:** `everything_has_a_translation` in `crates/shell/src/search.rs` scans every `tr("...")` literal in `crates/shell/src/` and fails if missing from `crates/core/src/i18n.rs`. Either register new strings in `crates/core/src/i18n.rs` or pass plain `&str` literals when not using `tr("...")`.
- **Install Paths (Windows):**
  - Binary (single folder only): `%LOCALAPPDATA%\Programs\SmoothDeskEXT\SmoothDeskEXT.exe`
  - Shortcut: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\SmoothDeskEXT.lnk`
  - Uninstall key: `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SmoothDeskEXT`
  - User data dir: `%LOCALAPPDATA%\SmoothDeskEXT\` (`config.toml`, `update.json`, `icons/`, `stash/`)
- **Communication Preference:** Concise Hinglish replies, bulleted summaries, numbered choices (`1`, `2`, `3`). Always paste verbatim test/build outputs when reporting results.

---

## 1.1 Multi-Agent Sync Protocol (OpenCode + Antigravity)
- **Single source of truth:** `origin/main` on GitHub. Never rely on chat history or local-only edits.
- **Auto-loaded rules:** Both OpenCode and Antigravity read this root `AGENTS.md` automatically. The user only states the task; no per-task prompt needs to be pasted.
- **Start of every task:** run `git fetch origin`, check `git log --oneline -5 origin/main`, read the Live State block below, then work from `origin/main` or a new task branch.
- **One agent at a time:** finish by committing and pushing (`origin/main` or task branch). For code changes, wait for CI green. Update the Live State block before handoff.
- **Hard limits:** never push `v*` tags, create releases, bump versions, auto-install, or fetch upstream tags without explicit user confirmation. Fetch upstream with `--no-tags` only.
- **Antigravity:** open a real git clone of `Not-RK/SmoothDeskEXT` (not a ZIP/copy), pull before work, commit and push when done.
- **OpenCode:** use the scratch clone (`%LOCALAPPDATA%\Temp\opencode\SmoothDeskEXT`) and push to `origin`.
- **Privacy:** never commit personal paths, usernames, SSIDs, tokens, or secrets.

### Live State (both agents update after each task)
- **Last updated:** 2026-12-31 (IST)
- **Last agent:** OpenCode
- **Latest release:** `v1.2.0` (on `main`)
- **Current task/branch:** none active — `feat/custom-visualizers` merged to `main` (2026-12-31); no version bump/tag/release yet (latest release stays `v1.2.0`)
- **Done on `main`:**
  - `v1.1.0`, `v1.1.1`, `v1.1.2`, **`v1.2.0`** released (`v1.2.0` live on GitHub Releases, release run `52947497535` green, `SmoothDeskEXT.exe` + `SHA256SUMS.txt` uploaded with full changelog).
  - **Batch 1 (`0b57762`):** Settings Search, Bluetooth Quick Connect + colored battery %, Lock Islands + Same Height, Round Corners Slider, Explorer Speedups & Crash-Safe Screenshots.
  - **Batch 2 (`feat/upstream-sync-b2` merged to `main`, CI `52936673120` green):** Battery Icon Styles, Custom Clock & Seconds Preview, Discord/Electron Notification Deep-Link, Windows Account DP, Full-Width Glass Bar Strip, Expanded 46-page Windows 11 Settings Search (`EXTRA_PAGES`), and 4×4 Start Drag-and-Drop Folders (`StartPins`, `StartFolder` sheet, `Field::FolderName`).
  - **Batch 3 (`feat/upstream-sync-b3` merged to `main`, CI `52941811218` green):** Precision Touchpad 3/4-Finger Gestures (`touchpad.rs`, `gesture.rs`), Mac-style Quick Look Spacebar tap/hold (`b4948f0`), Vertical/Upright Left & Right Bar placement (`0a706b9`, `e225c76`), 1.0.8 Polish (Permanent-mode startup toggle fix `a9de164`, typed-letter fade-in `8225ffa`, panel & rounded-corner glass shadows `761adfc`/`a28dec2`), 1.5s Instant Notification Polling (`notify.rs`), and interactive **What's new** guide cards in `Settings → About` (`Act::AboutTip`, `st.about_tip`).
  - **v1.2.0 Release Fixes (`3a83c70`, `4cccf55`, `b946a68`):** Fixed `Grab::Start` drag routing in `input.rs:125` so Start 4×4 drag-and-drop folders work, expanded About What's new to 7 cards, bumped `1.2.0` (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`).
  - **Custom Visualizer Themes (`feat/custom-visualizers` merged to `main` in `7fe003a` on 2026-12-31, post-merge CI `52962992522` green):** 9 built-in styles (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`), JSON themes in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`, invalid-theme warnings with reasons, auto-reload on opening the Custom theme picker, and `docs/VISUALIZERS.md` starter kit (now with a "Coordinate system and visibility" section, visible-by-default examples, and a copy-paste prompt + common-mistakes table for AI theme generators). No version bump, tag, or release was made.
- **Completed branch notes (`feat/custom-visualizers`, merged to `main`):**
  1. **Commits (`1482401`, `2d1444c`, `5d34d0f`, `385d294`, `d51ddc1`, `1efa04d`):**
     - `crates/core/src/visualizer.rs`: `VizBase` (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`), `VizShape` (`Rect`, `Circle`, `Ring`), `VizLayer`, `CustomViz`, `EXAMPLE_JSON`, `list()`, `load()`, `ensure_example()`, and sandboxed `compile_expr()` (supports `b0..b4`, `i`, `n`, `left`, `right`, `top`, `bottom`, `cx`, `cy`, `span`, `scale`, `Abs`, `Min`, `Max`, `Clamp`, `Sin`, `Cos`, `Sqrt`, `Pow`, `Floor`, `Ceil`, `Round`).
     - `crates/core/src/config.rs`: `VisualizerStyle` extended with `Rings, Mirror, Dots, Spark, Custom` + `Bar.visualizer_custom: String`.
     - `crates/compose/Cargo.toml` + `crates/compose/src/parts.rs`: `BarViz::custom()` + `BarViz::build()` supporting modes `0..=7` and custom `layers` with dynamic `color()` updates.
     - **Step A (`2d1444c`):** `State.custom_vizs` + `State.viz_version` + `State::active_custom_viz()`; startup loads `%LOCALAPPDATA%\SmoothDeskEXT\visualizers` via `ensure_example` + `list`; `Act::VizReload` / `Act::VizOpenFolder` re-read themes and bump `viz_version`.
     - **Step B (`2d1444c`):** `overlay.rs` maps `Rings|Mirror|Dots|Spark` to modes `4..=7`, `Custom` to `BarViz::custom()` (fallback to `Bars` if no theme), rebuild key includes custom id + `viz_version`, and honors `CustomViz.behind` (bottom vs top) plus `Rings` behind by default.
     - **Step C (`2d1444c`):** `views/settings.rs` `Page::Bar → Music` uses `Menu::VizStyle` (all 9 styles) and `Menu::VizCustom` (themes from `st.custom_vizs` with checkmark, `"Open folder"`, `"Reload"`), plus `"Open folder"` / `"Reload"` buttons under `Custom`; `views/menu.rs` adds both menu variants with plain literals (i18n-safe).
     - **Invalid-theme warnings (`5d34d0f`, test fix `385d294`):** `visualizer::scan()` returns `(themes, issues)`; `load_file()` rejects empty files, invalid JSON, invalid `#rrggbb` colours, and invalid layer expressions (shape-aware: `radius` for `rect`, `stroke` for `ring`, `x/y/w/h` always). `State.custom_viz_errors` + `State::reload_custom_vizs()`; Settings shows `"Skipped N invalid theme(s) - file: reason"` note under `Custom`, and `Menu::VizCustom` shows a red `"N invalid theme(s) skipped - see Settings"` row. Unit test `scan_keeps_valid_themes_and_reports_invalid_files` covers valid + empty + malformed JSON + bad expression + bad colour.
  2. **Verification done:**
     - CI `ci.yml` run `52953455202` **green** on `2d1444c` and run `52957379040` **green** on `385d294` (`397 passed; 0 failed; 5 ignored` + all auxiliary test binaries ok; `scan_keeps_valid_themes_and_reports_invalid_files ... ok`).
     - Dev artifact `artifact.yml` run `52954075096` green on `2d1444c`; run `52958199806` **green** on `385d294` (`SmoothDeskEXT-dev` id `18327166631`, 7.43 MB, retention 7 days, expires 2027-01-07).
     - CI `ci.yml` run `52961880387` **green** on `d51ddc1` (`150 passed` core incl. `two_layer_sunset_rings_theme_parses ... ok`, `397 passed; 0 failed; 5 ignored` shell); dev artifact `artifact.yml` run `52961884875` **green** on `d51ddc1` (`SmoothDeskEXT-dev` id `18328334215`, 7.43 MB, expires 2027-01-07).
     - Sample themes written to user's `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`: `sample-mirror-bars.json`, `sample-pulse-dots.json`, `sample-sunset-rings.json`; invalid test files `broken-empty.json`, `broken-json.json`, `broken-expr.json`, `broken-color.json` (delete after testing warnings).
     - **Auto-reload (`d51ddc1`):** opening `Menu::VizCustom` now calls `State::reload_custom_vizs()` and bumps `viz_version`, so edits to JSON themes show up in the picker without clicking Reload; unit test `two_layer_sunset_rings_theme_parses` covers the 2-layer `Sunset Rings` theme (`barbar.json`). User's `barbar.json` was verified valid JSON on disk; the earlier "invalid JSON" note came from stale app state before the file was fixed.
  3. **Merged to `main`:** user confirmed the dev artifact works ("do it for me"), so `docs/VISUALIZERS.md` + README visualizer line were added (`1efa04d`), then `feat/custom-visualizers` was merged into `main` with `--no-ff` (`7fe003a`). Post-merge CI `52962992522` **green** on `main` (`150 passed` core incl. `two_layer_sunset_rings_theme_parses ... ok`, `397 passed; 0 failed; 5 ignored` shell). No version bump/tag/release (still awaiting explicit user confirmation for any future release).
  4. **Custom-theme band-key fix (`a03546c` on `main`):** `compile_expr` mapped `b0..b4` to `p.b0..p.b4`, but `BarViz` stores the audio bands under property-set keys `a..e` (`BAR` in `parts.rs`), so any custom layer using audio bands failed to build and was silently skipped (`if let Ok(v) = made`). Fixed mapping to `p.a..p.e`, added test `band_names_compile_to_property_set_keys`, and added an overlay fallback to the built-in base style if a custom build still fails. CI `52965508160` **green** (`151 passed` core, `397 passed; 0 failed; 5 ignored` shell); artifact run `52965512284` **green** (`SmoothDeskEXT-dev`, id `18330436613`, 7,431,297 bytes, expires 2027-01-07T12:40:45Z). Docs updates `065463f` + `c61bce5` added the visibility section, visible-by-default examples, and AI theme prompt.
- **Do not touch:** `v1.0.10` / `v1.1.0` / `v1.1.1` / `v1.1.2` / `v1.2.0` tags; future releases/tags/version bumps without explicit user confirmation.

### Phase 2 Handoff — LastWave engine + native Music Widget (branch `integration/next-build`)
- **Single source of truth:** `origin/integration/next-build` (NOT `main`). `main` and `v1.0.10` stay untouched until the final pass.
- **Baseline already committed:** `crates/lastwave-{core,os,audio,ytmusic}` vendored from LastWave-CLI as standalone edition-2024 crates (versions `1.0.0`, explicit deps, crate-level `tests/` and `examples/` removed; root workspace `members = ["crates/*"]` picks them up); `crates/lastwave-audio/src/lib.rs` `program_path(name)` resolves mpv/yt-dlp/qjs beside the exe, then well-known Windows paths, then bare name (`program_path_in` unchanged); `LICENSE.lastwave` (GPL-3 text), `NOTICE`, `THIRD_PARTY_LICENSES.md`; SmoothDeskEXT keeps its own `LICENSE`.
- **CI / build:** OpenCode scratch clone has no local Rust toolchain — verify via `gh workflow run ci.yml --ref integration/next-build --repo Not-RK/SmoothDeskEXT` (always pass `--repo Not-RK/SmoothDeskEXT`; default `gh` repo resolves to upstream and 403s). Antigravity may run `cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell` locally on Windows if available, AND still trigger CI after push.
- **Remaining sub-steps (in order; commit + CI green after each):**
  1. **Shell deps + engine bridge:** add path deps `lastwave-core`, `lastwave-ytmusic`, `lastwave-audio` and `tokio` (`rt-multi-thread`, `sync`, `time`) to `crates/shell/Cargo.toml`; add `mod music;` in `crates/shell/src/main.rs` (alphabetical, between `layout` and `overlay`); create `crates/shell/src/music.rs`: named background-thread tokio runtime, `Paths::resolve()`, `YtMusic::new`, async `search`/`lyrics`/`tracks_by_uri`, lazy `Player::spawn_with_args` on first play (fails cleanly if mpv missing → surface error to UI), forward `PlayerEvent`s + search/lyrics/track results via a new `Send` `Msg` variant (e.g. `Msg::Yt(YtMsg)`), cover/thumbnails via `smooth_platform` `os::web::fetch` + `os::image::decode` (or an `icons.rs` URL loader key; `lastwave-os` has no web/image), `Player::shutdown()` on disable/quit, `jobs::locate_mpv/locate_ytdlp` (make `pub(crate)`) for probing/install wording. Keep separate YT state so the old bridge (`st.track`/`st.cover`/`st.lyrics`) stays intact while the widget is OFF.
  2. **State + Music widget view:** add `What::Music`, `Field::Music`, `Act` variants for YT controls (play/toggle/next/prev/stop/lyrics/tab/result/queue skip), `State` `yt_*` fields (search query/results/catalog, current track, playing, position_ms, duration_ms, queue, lyrics, tab, error, loading), and `crates/shell/src/views/music.rs`: search field (`Field::Music`, Enter runs search, no auto-play), now-playing card (cover, title/artist, play/pause, next/prev, seek via `Act::Slide(Slide::Seek)`, Stop, Lyrics), scrolling body (`ui.out.body = Some((rect, total))`) with tabs/sections for Results (thumbnail/title/artist/duration, click selects & plays), Queue (up next), Lyrics. Update every exhaustive `What`/`Field`/`Act` match and `views/mod.rs` (module, `topic`, `title`, `topics`, `key`, `size`, `shadow`, `radius`, `draw`, `body_in_view`, `body`), `render.rs` fixture `"music"`. New UI strings stay plain literals (not `tr("...")`) unless registered in `i18n.rs`.
  3. **Hotkey `Win+Shift+Y`:** `win.rs` `HOTKEY_MUSIC = 3` + `hotkey_music(host, on)` (`MOD_WIN | MOD_SHIFT | MOD_NOREPEAT`, `'Y'`) → `Ev::Above(Key::MusicWidget)`; `crates/platform/src/keys.rs` `Key::MusicWidget`, `MUSIC_WIDGET` atomic, hook bit 13 + `music_widget: bool` in `On`/hook construction/`decide`/tests, `pack`/`unpack`; `input.rs` `Key::MusicWidget => toggle(self, What::Music, false)`; `app.rs` `take_keys` registers native hotkey only while widget is ON and active (`on`), sets `keys::MUSIC_WIDGET.store(on && !native_music, Relaxed)` and adds `!native_music` to the hook-start condition; gating check `win+shift+Y` without alt/ctrl in hook `decide`. `App::set()` hotkey closure `g()` must include `c.bar.yt_music_widget`.
  4. **Commands (`search.rs`):** `music` / `>music` opens `What::Music`; `m <song>` / `>m <song>` opens widget and runs the search for `<song>` (never auto-plays the first result); add `("Music", g::HEADPHONES, Act::Open(What::Music))` to `commands` array (17→18) and update tests; `the_obvious_answer_comes_first` must keep passing.
  5. **Config + Settings:** `Bar.yt_music_widget: bool` default `false` in `crates/core/src/config.rs` (+ default/parse tests); on `Settings → Bar` add an expandable `Music` section holding Visualizer options + `YT Music Widget` ON/OFF toggle + mpv/yt-dlp installed/missing status with `Install` / `Recheck` (`Act::MusicInstall` / `Act::MusicCheck`; trigger `jobs::check_music_deps` when entering `Page::Bar` too, not only `Page::Home`); keep the old `Music Bridge` block on `Page::Home` for OFF mode; Home → Music toggle visually disabled/non-interactive when widget ON; optionally add `Win + Shift + Y` row to `Page::Keys` shortcut list.
  6. **ON/OFF behaviour:** ON → hide old greeting-bar/Home music UI (`views/home.rs` `has_media` AND `!st.cfg.bar.yt_music_widget`), old bar Media pill (`views/bar.rs`, `state.rs` `pill()`, `views/mod.rs` `key`), old visualizer gating (`overlay.rs`), and route transport/seek to the YT engine; `App::set()` on OFF→ON starts the engine, calls `jobs::music_stop_quiet()` and clears old `st.track`/`st.cover`/`st.lyrics`; ON→OFF shuts the engine down, clears YT state and closes `What::Music` if open. Never both music UIs active; single `mpv` owner. OFF restores old music behaviour.
  7. **Wrap-up:** `jobs.rs` wording/hints (`m <song>`), `AGENTS.md` Live State update, commit + push checkpoint, CI green. Phase 3 (full integration + Windows manual checklist) and version/changelog/docs only after that; tags/releases only on explicit user confirmation.
- **Locked widget spec:** `Win+Shift+Y` toggles the Music widget (final; hook fallback if native hotkey is taken); `m lofi` shows a results list instead of auto-playing; LastWave YT Music engine only (no TUI, no WebView, single mpv owner, GPL/NOTICE attribution kept); widget keeps old features (cover art, title/artist, play/pause, next/prev, seek, Stop, lyrics) plus new YT Music features (search, top results with thumbnail/title/artist/duration, select-to-play, queue).

---

## 2. Upstream Sources & Attribution
| Component | Source / Upstream | Role in `SmoothDeskEXT` |
| :--- | :--- | :--- |
| Desktop shell, compositor, Start, Quick Settings | [`laroping/smooth-desktop`](https://github.com/laroping/smooth-desktop) | Fork base & main UI architecture |
| Glass bar & motion design | [`fursonek/smooth`](https://github.com/fursonek/smooth) | Original Smooth design |
| Explorer, Task Manager, Win32 picker & style engine | [`HuhDept/WinRust`](https://github.com/HuhDept/WinRust) | `crates/common`, `crates/files`, `crates/tasks`, `crates/picker` + OCR/TempClean/Toss inspirations |
| Online wallpapers | [Wallhaven API](https://wallhaven.cc) | Landscape (`16x9,16x10,21x9`) catalogue in `jobs.rs` + `views/widgets.rs` |
| Synced lyrics | [LRCLIB](https://lrclib.net) + [`Clash-Projects/LastWaveLyricsAPI`](https://github.com/Clash-Projects/LastWaveLyricsAPI) (`clashgram.org`) | Waterfall synced lyrics lookup in `jobs.rs` |
| Optional external user tools (never bundled) | `yt-dlp`, `mpv`, voidtools `Everything` | Music audio stream (`\\.\pipe\smooth-mpv`), fast NTFS search (`EVERYTHING_IPC`) |

---

## 3. Repository & Crate Structure
```text
Cargo.toml                  # Workspace root (current version: 1.0.10)
.github/workflows/ci.yml    # PR / manual test workflow
.github/workflows/release.yml # Single v* tag release pipeline (test + release exe + SHA256)
crates/
├── core/src/               # Pure Rust domain logic (no Win32 UI)
│   ├── config.rs           # TOML config structs & defaults (Look, Bar, General, SearchCfg, VisualizerStyle, PartsStyle)
│   ├── release.rs          # GitHub Release JSON parser (`Not-RK/SmoothDeskEXT`, `SmoothDeskEXT.exe`, `Memory`)
│   ├── i18n.rs             # Translation table checked by `everything_has_a_translation`
│   └── search.rs, calc.rs, quickadd.rs, color.rs, feeds.rs
├── compose/src/            # DirectComposition + Direct2D visual layer
│   ├── parts.rs            # GPU-composited visuals: `Wave`, `BarViz` (4 taskbar visualizer modes), `Frame`, `Marquee`
│   └── gfx.rs, glass.rs, painter.rs, play.rs
├── motion/src/             # Spring physics & motion curves
├── shapes/src/             # Geometry, rect, colors
├── platform/src/           # Win32 / WinRT OS bridges
│   ├── files.rs            # `typed_path`, `drive_or_folder`, `everything` (WM_COPYDATA IPC), `quick`, `search`
│   ├── keys.rs             # Low-level key hook (`WH_KEYBOARD_LL`) + `Key` enum (`Find`, `Wall`, etc.)
│   ├── net.rs              # Wi-Fi/Bluetooth; `saved_profiles` (`WlanGetProfileList`) fallback without Location
│   ├── media.rs            # Windows SMTC `Track` model & session listener
│   ├── audio.rs            # WASAPI 5-band audio levels (`BANDS = 5`) & volume
│   ├── image.rs, wins.rs, wallpaper.rs, web.rs, power.rs, notify.rs, stats.rs, tray.rs
├── common/src/             # `winrust-common` shared style/theme library
│   ├── home.rs             # `home::Look` (`light`, `accent`, `glass`, `tint`, `style`)
│   └── style/
│       ├── mod.rs          # `Style` enum (`Normal`, `Mac` [Glass], `Sakura`, `Lagoon`, `Ruby`, `Win11Dark`, `Win11Light`)
│       ├── windows_looks.rs # Resolves host `home::Look` -> active style + opacity for companion windows
│       └── backdrop.rs     # GDI/GDI+ backdrop painter (glows, gradients, Glass frosted ambient glow)
├── files/src/              # `rust-explorer` (`--files` / class `RustExplorer`)
├── tasks/src/              # `rtaskmgr-win32` (`--tasks` / class `NativeWindowsGuiWindow`)
├── picker/src/             # `winrust-picker` shared UI helper
└── shell/src/              # `SmoothDeskEXT.exe` binary (`smooth-shell`)
    ├── main.rs             # CLI flags (`--try`, `--files`, `--tasks`, `--quit`, `--install`, `--handover`, `--version`)
    ├── app.rs              # Main event loop (`Msg`, `Tick`, `tune`, `update_now`, `take_keys`, `leave`)
    ├── state.rs            # UI `State`, `Act` enum, `What` enum, `Page` enum
    ├── acts.rs             # Action dispatcher (Media, MusicPlay/Cmd/Stop/Check/Install, Lyrics, OCR, CleanTemp)
    ├── input.rs            # Keyboard/pointer/drag handlers, `filter_switcher`, `Slide::Seek`, `Key::*` routing
    ├── jobs.rs             # Background threads: Everything+local file search, Wallhaven, Lyrics, OCR, CleanTemp, yt-dlp/mpv bridge
    ├── search.rs           # Launcher scoring (`What::Find` / `What::Start`): `wp`, `m <song>`, `d:`, `>`, `?`
    ├── layout.rs           # Taskbar island layout (`hide_idle_pill` panel exception, `ShowDesktop` inline placement)
    ├── overlay.rs          # Per-monitor DirectComposition overlay, `BarViz` mount, `grows_from`, panel positioning
    ├── parts.rs            # Companion app host integration (`share_accent`, `restyle`, `look()`)
    ├── install.rs          # Self-installer/uninstaller & `--keys-install` scheduled task
    ├── update.rs           # OTA updater (`Stage`, live progress callback, AV retry, `--handover`, `clean`)
    ├── win.rs              # Win32 window proc + native `RegisterHotKey` (`HOTKEY_FIND`, `HOTKEY_WALL`)
    └── views/
        ├── bar.rs          # Taskbar islands (`Pill`, `Apps`, `Status`, `ShowDesktop`, `Wallpaper`, etc.)
        ├── home.rs         # Home popup (header, media card + `Lyrics` + `×` Stop, timer, stash/todo/notes, calendar)
        ├── settings.rs     # All 10 settings tabs (`Look` -> `Files & Tasks style`, `Bar` -> `Music visualizer`, `Home` -> `Music Bridge`)
        ├── switcher.rs     # `Alt+Tab` live window grid + always-visible search bar
        ├── quick.rs        # Quick Settings (`Copy text` OCR, Wi-Fi saved profiles fallback)
        └── widgets.rs      # Wallhaven 2-tab catalogue (`Local` | `Wallhaven`, `Toplist`/`New`/`Hot`, infinite `Load more`)
```

---

## 4. Custom Modifications & Feature Map

### Performance & Defaults
- **RAM / Thread Tuning:** `crates/shell/src/jobs.rs` (`Loader` 4 → 2 threads); `notify` / `audio` poll intervals tuned.
- **Default Bar Order:** `crates/core/src/config.rs` (`["pill", "apps", "status", "show-desktop", "wallpaper"]`).
- **Pill Visibility:** `Hide pill when idle` (`config.rs` `hide_idle_pill`, `settings.rs`), fixed in `crates/shell/src/layout.rs` so Start/Home panels still expand `Pill`, and in `overlay.rs` (`grows_from`) so panels float when `Pill` is absent.

### Search, Hotkeys & Switcher
- **Ad-Free Launcher + `>` Commands + Shortcuts:** `crates/shell/src/search.rs` & `crates/platform/src/files.rs`:
  - `wp` / `>wp` → opens the Local/Wallhaven panel (`overlay.rs` centers it only when the `Wallpaper` island is absent from the bar, `p.from.w <= 1.0`; otherwise it grows from the island). Title uses `tr("Wallpaper")` + `tr("Command")`; subtitle `Local & Wallhaven` matches the plain tab labels in `widgets.rs`.
  - `d:`, `e:`, `downloads`, `desktop`, `documents`, `pictures`, `videos`, `music` → `drive_or_folder()`.
  - `>` commands (`>lock`, `>sleep`, `>clean`, `>ocr`, `>pause`, `>stop`, etc.) + Windows Settings capped to 3.
  - Web fallback `"Search with <engine>"` shown only when local results are empty or via `? <query>`.
- **voidtools Everything IPC:** `crates/platform/src/files.rs` (`everything()`, pure Win32 `WM_COPYDATA` to `EVERYTHING_TASKBAR_NOTIFICATION`), called first in `crates/shell/src/jobs.rs` (`files()`) with seamless fallback to `quick()` / `search()` / `elsewhere()`.
- **Native Hotkeys:** `crates/shell/src/win.rs` & `app.rs` (`take_keys()`): `RegisterHotKey` for `Alt+Space` (`HOTKEY_FIND`, falls back to `WH_KEYBOARD_LL` if taken) and `Win+Shift+W` (`HOTKEY_WALL` → `Key::Wall` in `keys.rs` & `input.rs`, also falls back to the `WH_KEYBOARD_LL` hook via `keys::WALL` when `RegisterHotKey` fails).
- **`Alt+Tab` Search:** `crates/shell/src/views/switcher.rs` keeps compact search bar visible on 2+ windows; `crates/shell/src/input.rs` (`filter_switcher()`) matches multi-word tokens across app name + title.

### Media, Visualizer, Lyrics & Companion Apps
- **Taskbar Music Visualizer:** `config.rs` (`VisualizerStyle`: `Glow`, `Bars`, `Wave`, `Border`), `crates/compose/src/parts.rs` (`BarViz`), `overlay.rs` (`viz`), `settings.rs` (**Settings → Bar** toggle & picker). Only active while `track.playing == true`; `0%` idle CPU.
- **Music Bridge (`yt-dlp` + `mpv`):**
  - Search `m <song>` (`search.rs`), dependency check & 1-click `winget` setup (`jobs.rs` `check_music_deps`/`install_music_deps`, `settings.rs` **Settings → Home panel**).
  - Streams audio headless (`--no-video`, `--input-ipc-server=\\.\pipe\smooth-mpv`), renders `Loading…` + metadata + thumbnail directly into `st.track` (`app.rs` `Msg::MusicTrack` / `Msg::MusicPaused`), routes Play/Pause (`acts.rs`) and Seek (`input.rs`), adds `×` Stop button beside `Lyrics` (`views/home.rs`), auto-cleans `mpv` in `app.rs` (`leave()`).
- **Smart Lyrics Waterfall:** `crates/shell/src/jobs.rs` (`lyrics()`): title cleaner (`clean_song_title`) → `lrclib.net/api/get` → `lrclib.net/api/search` → `clashgram.org/api/get`.
- **Companion Style Sync (`RustExplorer` & `rtaskmgr`):** `config.rs` (`PartsStyle`: `Default`, `Glass`, `Sakura`, `Lagoon`, `Ruby`), `common/src/home.rs`, `common/src/style/windows_looks.rs` (fixes hardcoded dark `Style::Normal` + light-flag overwrite), `common/src/style/backdrop.rs` (adds frosted accent ambient glow for `Style::Mac`), `shell/src/parts.rs`, `app.rs` (triggers `parts::restyle()` on all `look` changes), `settings.rs` (**Settings → Appearance → Files & Tasks style**).
- **Home Alignment Polish:** `crates/shell/src/views/home.rs` (header clock/gear alignment, `Lyrics` flush right, 4px progress/transport gap, balanced bottom padding).

### System, Installer & OTA
- **Saved Wi-Fi Fallback:** `crates/platform/src/net.rs` (`saved_profiles` via `WlanGetProfileList` + `WlanConnect` when `ERROR_ACCESS_DENIED` blocks scan without Location), `views/quick.rs`.
- **Productivity Tools:** Screen OCR (`jobs.rs` `ocr_clipboard`), Disk `Clean Temp` (`jobs.rs` `clean_temp`), Window Toss (`wins.rs` `toss_next`).
- **Clean Installer & Fixed OTA:** `crates/shell/src/install.rs` (`SmoothDeskEXT.exe`, `Programs\SmoothDeskEXT`, `SmoothDeskEXT.lnk`, Uninstall key `SmoothDeskEXT`); `crates/shell/src/update.rs` & `app.rs` & `settings.rs` (live `%` + `MB` progress in `Stage::Fetching`, AV lock 4× retry in `place()`, ready/fail toast, cleans stray exe in data dir).

---

## 5. Intentional Removals / Behavior Changes vs Upstream
- Removed forced `"Search with <engine>"` clutter on every query (`search.rs`; kept only on empty local results or explicit `? <query>`).
- Removed hardcoded corner-pinning of `ShowDesktop` (`layout.rs` commit `631be459`; stays inline with the bar).
- Removed automatic CI workflow runs on `main` pushes (`ci.yml` commit `70ebe1d8`) to avoid duplicate builds alongside tag-triggered releases.

---

## 6. Release Status
- **Latest Live Build:** `v1.0.10` (`https://github.com/Not-RK/SmoothDeskEXT/releases/tag/v1.0.10`) - published, non-draft/non-prerelease, OTA-ready (`SmoothDeskEXT.exe` 11,508,224 bytes + `SHA256SUMS.txt`, asset `digest: sha256:cfc0e2195bb93291acf700542214edf4c7c3e8b9b8357c15311e1950184be566`).
- **Included in `v1.0.10` (tag `v1.0.10` at `a8eac89`; release run `52544057032` green, CI run `52543267691` green):**
  - `97fe6cf`: Settings sheet is movable by dragging its top edge (clamped on screen, 1:1 follow while dragging, kept across page switches).
  - `4a7aeea`: `Show desktop` merged into the right end of the Status pill as a Windows 11 style thin divider + narrow strip (hover highlight, tooltip, click shows desktop; toggle under Settings → Bar → Islands).
  - `a8eac89`: version bump to `1.0.10` + `CHANGELOG.md` entries.
  - OTA: `v1.0.10` verified against live `/releases/latest` (`tag_name=v1.0.10`, non-draft/non-prerelease) and downloaded exe SHA-256 matches `SHA256SUMS.txt` (`cfc0e219...e566`).
- **Previous release:** `v1.0.9` (`https://github.com/Not-RK/SmoothDeskEXT/releases/tag/v1.0.9`) at `71a3fbc` (`SmoothDeskEXT.exe` digest `sha256:166b66b8bf7768cd94b6ce436659c30c8bce0d485e1d93e214164c914111baa3`). Included in `v1.0.9` (release run `52537879233` green):
  - `98661962`: `Glass` (`Style::Mac`) frosted accent ambient glow backdrop (`backdrop.rs`)
  - `0aa64ee3` + `c630132c`: `Alt+Space` → `wp` / `>wp` centered Wallpaper panel shortcut
  - `0da971b1` + `f6ad03c1` + `c9a80915` + `6616c128`: `Win + Shift + W` global Wallpaper hotkey
  - `631be459`: `ShowDesktop` inline placement (`layout.rs`)
  - `8f322eb`: README features refresh; `e272eb8`: AGENTS.md engineering & handoff guide
  - Post-1.0.8 fixes: CI/release also run `-p smooth-shell` and `-p smooth-platform` tests, `Cargo.lock` synced to workspace version, `Win+Shift+W` hook fallback (`keys::WALL` + `app.rs`), translated `wp` row title, `everything_has_a_translation` no longer mistakes `push_str("&q=")` for a translation call, Home media hover glow kept 4 px clear of the player button, `CHANGELOG.md` 1.0.1-1.0.9 entries + this release checklist.
  - OTA: `general.updates` defaults to `true`; `update.rs` checks GitHub `/releases/latest`, requires `SmoothDeskEXT.exe` with `sha256:` asset digest and size `1..=64 MiB`, picks it only when `Version(tag) > own`, verifies SHA-256, trial-runs `--version`, then swaps on idle with rollback. `v1.0.9` release was verified OTA-eligible against the live API, and downloaded exe SHA-256 matches `SHA256SUMS.txt` (`166b66b8...baa3`, 11,494,912 bytes).
  - Next steps: bump `Cargo.toml` + `Cargo.lock` + `CHANGELOG.md` for the next version, get CI green, and push the next `v*` tag ONLY after explicit user confirmation; `release.yml` re-runs all tests, builds `SmoothDeskEXT.exe`, writes `SHA256SUMS.txt`, and publishes the GitHub Release (keeping it non-draft/non-prerelease so OTA picks it up).
