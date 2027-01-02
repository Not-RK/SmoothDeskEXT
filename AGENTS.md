# SmoothDeskEXT — Agent Engineering & Handoff Guide

> Single source of truth for both AI agents (OpenCode + Antigravity). Read this whole file before editing anything, then check `origin/main` and the Live State block below.

## 1. Hard Rules & Workflow
- **Repository:** `Not-RK/SmoothDeskEXT` (PUBLIC, default branch: `main`, GPL-3.0).
- **Working copy:** edit via GitHub API (`gh api`) or a temporary scratch clone (`%LOCALAPPDATA%\Temp\opencode\SmoothDeskEXT`); keep the working directory clean of binaries/secrets. Antigravity uses a real git clone.
- **Always pass `--repo Not-RK/SmoothDeskEXT` to `gh`** (the default `gh` repo may resolve to an upstream fork and 403).
- **Privacy & Security (Strict):** NEVER commit personal usernames, real PC paths (`C:\Users\<name>\...`), local SSIDs, tokens, screenshots, or secrets into the repo, `AGENTS.md`, `README.md`, or docs. Always use `%LOCALAPPDATA%`, `%APPDATA%`, `%USERPROFILE%`. Do not capture the user's screen without explicit permission.
- **Single-Build Release Rule:**
  - `.github/workflows/ci.yml` runs on `pull_request` and `workflow_dispatch` only (NOT on `main` push). After pushing to `main`, trigger it manually: `gh workflow run ci.yml --repo Not-RK/SmoothDeskEXT --ref main`. It uses `Swatinem/rust-cache@v2` and the stable Rust preinstalled on `windows-latest` (no `rustup update` step).
  - `.github/workflows/artifact.yml` is `workflow_dispatch` only; it builds a 7-day `SmoothDeskEXT-dev` artifact for the user to test: `gh workflow run artifact.yml --repo Not-RK/SmoothDeskEXT --ref main`, then `gh run download <run-id> --repo Not-RK/SmoothDeskEXT -n SmoothDeskEXT-dev`. Also cached with `Swatinem/rust-cache@v2` and no `rustup update` step.
  - `.github/workflows/release.yml` triggers ONLY on `v*` tag pushes and runs three jobs: `test` (same test command) and `release` (`cargo build --release -p smooth-shell`, `--version` + SHA256 verification, uploads `SmoothDeskEXT-release` artifact with `dist/SmoothDeskEXT.exe` + `dist/SHA256SUMS.txt`) **in parallel**, then `publish` (`ubuntu-latest`, `needs: [test, release]`, `contents: write`, downloads the artifact and runs `gh release create "$TAG" dist/... --repo "$GITHUB_REPOSITORY" --verify-tag --title "SmoothDeskEXT ${TAG#v}" --generate-notes`). The Release is only created when both `test` and `release` are green. Top-level permissions are read-only; only `publish` has `contents: write`.
  - NEVER push a `v*` tag, create a release, bump versions, auto-install/update the user's PC, or fetch upstream tags without explicit user confirmation. Fetch upstream with `--no-tags` only.
  - **Release Checklist (before a `v*` tag):** 1) bump `[workspace.package] version` in `Cargo.toml`; 2) keep `Cargo.lock` in sync with the workspace version; 3) update `CHANGELOG.md`; 4) run CI and confirm green; 5) push the tag only after explicit user confirmation.
- **Test command (all workflows):**
  `cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell`
  OpenCode's scratch clone has no local Rust toolchain — verify via GitHub Actions (`ci.yml` / `artifact.yml`). Antigravity may run cargo locally if available and must still trigger CI after push.
- **Translation Integrity Test:** `everything_has_a_translation` in `crates/shell/src/search.rs` scans every `tr("...")` literal in `crates/shell/src/` and fails if missing from `crates/core/src/i18n.rs` (language files in `crates/core/src/lang/*.txt`). Either register new strings in `i18n.rs`/lang files or pass plain `&str` literals when not using `tr("...")`. Visualizer UI strings are plain literals.
- **Install / Data Paths (Windows):**
  - Binary (single folder only): `%LOCALAPPDATA%\Programs\SmoothDeskEXT\SmoothDeskEXT.exe`
  - Shortcut: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\SmoothDeskEXT.lnk`
  - Uninstall key: `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\SmoothDeskEXT`
  - User data dir: `%LOCALAPPDATA%\SmoothDeskEXT\` (`config.toml`, `update.json`, `icons/`, `stash/`, `visualizers/`)
- **Communication Preference:** Concise Hinglish replies, tables/bullets, numbered choices (`1`, `2`, `3`). Always paste verbatim test/build outputs when reporting results.

---

## 1.1 Multi-Agent Sync Protocol (OpenCode + Antigravity)
- **Single source of truth:** `origin/main` on GitHub. Never rely on chat history or local-only edits.
- **Auto-loaded rules:** Both OpenCode and Antigravity read this root `AGENTS.md` automatically. The user only states the task; no per-task prompt needs to be pasted.
- **Start of every task:** run `git fetch origin`, check `git log --oneline -5 origin/main`, read the Live State block below, then work from `origin/main` or a new task branch.
- **One agent at a time:** finish by committing and pushing (`origin/main` or task branch). For code changes, wait for CI green. Update the Live State block before handoff.
- **Hard limits:** never push `v*` tags, create releases, bump versions, auto-install, or fetch upstream tags without explicit user confirmation.
- **Antigravity:** open a real git clone of `Not-RK/SmoothDeskEXT` (not a ZIP/copy), pull before work, commit and push when done.
- **OpenCode:** use the scratch clone (`%LOCALAPPDATA%\Temp\opencode\SmoothDeskEXT`) and push to `origin`.
- **Privacy:** never commit personal paths, usernames, SSIDs, tokens, or secrets; never screenshot the user's screen without asking.

### Live State (both agents update after each task)
- **Last updated:** 2027-01-02 (IST)
- **Last agent:** Antigravity
- **Latest release:** `v1.6.0` (on `main`, release run `53285427426` green) — 4-mode Touchpad Gestures (`Default` | `Windows` | `Custom` | `Off` + Middle click), Performance Mode (`Auto` | `On` | `Off` with low-end auto-detect, Visualizer kept ON), `force_glass` bypass, Wallhaven disk cache (`cache/wallhaven`, 24h auto-prune + RAM eviction), and 15px blur cap. Also includes **`v1.5.0`** (release run `53269672972` green): `laroping/smooth-desktop` (`accaff62`) Glass Explorer, Glass Menus, Smooth Terminal, Compact + Resizable Start Menu, Clipboard QR codes, Bar Edge Glow toggle, Permanent mode 6s autostart retry, and `fursonek/smooth` `0.7.2` bugfixes.
- **Current task/branch:** `main` (clean; `feat/upstream-sync-b4` and `feat/touchpad-modes` merged to `main`).
- **Pending for next update:** Increase WinHTTP receive timeout in `crates/platform/src/web.rs` (currently `10_000 ms` on 20 MB OTA `SmoothDeskEXT.exe` download) to `60_000 ms` + surface non-empty error text when WinHTTP returns an empty `.message()`.
  - **Music pill sizing:** `Bar` config fields `pill_fixed` (default `false`), `pill_fixed_w` (default `248.0`, clamped `PILL_W_MIN=150.0`..`PILL_W_MAX=260.0`, repaired on parse), `lyrics_on_pill` (default `true`); `Bar::music_pill_width(measured, min, max)` drives `views/bar.rs::music_island` (dynamic hugs lyric/title, fixed keeps width); `Slide::PillWidth` in `input.rs`.
  - **Settings -> Bar -> Music** (`views/settings.rs`, inside `st.bar_music_open`): "Music pill size" Dynamic/Fixed + "Fixed pill width" slider (px) + "Show live lyric on pill" toggle; "YouTube Music account" card with the direct cookie paste flow (`Act::YtCookieOpen`/`YtCookieApply`/`YtCookieClose`/`YtAccountOpen`/`YtAccountClose`/`YtAuthCancel`/`YtSignOut`/`YtRefresh`, `State::yt_auth: Option<YtAuth>` with `Working`/`Failed`, `music::sign_in_with_cookie` + `music::sign_out`, `YtEngine::{fetch_home,fetch_account,fetch_library,fetch_playlists}`, `YtUser`/`YtLibrary`); "Add YouTube cookie" opens the paste card in the music panel, "Replace cookie" when signed in, "Try again"/"Dismiss" on failure; sign-in reloads the YT engine and clears playback; sign-out resets YT state and local history.
  - **YouTube Music panel** (`views/music.rs`, 488x448): `MusicTab::Home` default with Quick dial grid, Recent songs (`st.yt_recent`) and recommendations; tabs `Home | Results (contextual while searching) | Queue | History | Playlist`; Lyrics tab removed (pill lyric and `What::Lyrics` sheet stay); History (`st.yt_history`, `YtHistoryEntry`, max `YT_HISTORY_MAX = 150`, persisted by `store::save` to `file("yt_history.json")`, cleared on sign-out and via Clear); Playlist lists the signed-in account's library playlists (`PlaylistInfo`, `yt_fetch_playlists`, click plays `Act::YtPlay(uri, None)`, signed-out empty state with Add cookie); signed-out PFP click opens the cookie paste card (`Field::YtCookie`, masked, non-copyable, Apply/Cancel, Working/Failed inline, draft kept on failure); signed-in PFP click opens the account sheet (`Replace cookie`, `Sign out`, `Open settings`, `Close`); compact 52 px now-playing footer (cover, title/artist, prev `Act::LyricsPrev`, play/pause, next, Queue, thin progress).
  - **Close YT service (2026-12-31):** music panel header has a `Close YT service` button (`Act::YtServiceAsk`) that replaces the panel body with an in-panel confirmation ("End YouTube Music service?" - Cancel / End service; `st.yt_close_ask`), so nothing behind it is clickable. `Act::YtServiceEnd` -> `App::close_yt_service()` ends the `YtEngine` (tokio runtime `shutdown_timeout`), `music::kill_child_tools()` terminates only `mpv`/`mpv.com`/`yt-dlp` children of this process, clears YT playback/Home/Results, sets `st.yt_service_stopped = true` (engine stays off; late YT messages are dropped in `handle_yt`), and the panel shows "YouTube Music service is closed" with `Act::YtStartService`. Opening Music/refreshing/sign-in/playing restarts the service.
  - **Cookie-only sign-in (2027-01-01):** old browser/yt-dlp cookie reading, account picker and `Act::YtSignIn`/`YtSignInPick` are removed. User clicks PFP (signed out) or Settings "Add YouTube cookie" -> URL-bar-style paste card -> pastes the `Cookie` request header -> clicks Apply (not auto). `music::sign_in_with_cookie(link, header, seq, cancel)` parses it with `lastwave_ytmusic::auth::from_cookie_header` (`Jar::from_header` accepts a bare cookie list, a `Cookie:` line, or a whole "Copy request headers" block - newline-separated or flattened to spaces by the one-line field - taking only the `cookie:` header and rejecting control characters; Ctrl+V into `Field::YtCookie` uses `TextBox::insert_up_to` with a 16,384-char limit instead of the normal 2,000), checks with `signin.check()` ("Checking your cookie with YouTube…"; tries `X-Goog-AuthUser` 0..10 until YouTube names an account, keeping the found index and origin user; failure returns plain friendly text), and saves DPAPI-encrypted `ytmusic-cookies.dpapi` under `%LOCALAPPDATA%\lastwave\secrets\` via `signin.save(&paths)`; a failure keeps the draft and shows inline. Cancel bumps `st.yt_auth_seq`, so stale answers are ignored. **Privacy:** cookies stay local (DPAPI), are only sent to YouTube Music, and are never uploaded or logged; `music::sweep_stale_cookie_exports()` still removes leftovers older than 180 s at app startup and on Close YT service.
  - **Lyrics sheet** (`views/lyrics.rs`, 322 px, min 220): header cover/title/artist + `LIVE LYRICS` chip + pin button (`Act::LyricsPin`); mini-player row (prev/restart >3 s `Act::LyricsPrev` or `Cmd::Prev`, play/pause, next); clickable seek bar (`Slide::Seek`, SMTC seek only when `can_seek`); clickable synced lyric rows (`Act::SeekTo` -> `acts::seek_to_secs`); footer pin hint + source.
  - **Merged dock (2027-01-01):** `Bar.merged_dock: bool` default `false` (Settings -> Bar -> "Merge islands into one dock"); `layout::merged(st)`/`layout::gap(st)` close horizontal-bar gaps to 0 (upright bars unchanged); `overlay.rs` draws one continuous flat `Glass` dock (`Overlay::dock`) behind the visible islands, and `views/bar.rs::draw` adds thin vertical dividers between neighbouring islands; `Glass::set_bare` hides each island's own body (backdrop/tint/rim/shadow/still/frost/halo) while keeping content, and `style()` restores it when merged turns off.
  - **Next-UI A–E dev build (2027-01-01, `953f386`):** CI run `53023589655` **green** (`153 passed` core, `88 passed` shell lib, `397 passed; 0 failed; 5 ignored` shell bin); artifact run `53024286857` **green** (`SmoothDeskEXT-dev`, artifact id `18354381545`, exe 18,846,720 bytes, SHA-256 `f13ecc1dac0fe32339dfb0ea27990fc1f91cbc9ef0fd562d3642594707232762`, expires 2027-01-07T19:24:12Z). Delivered locally as `dist-next-ui\SmoothDeskEXT.exe`.
  - **Native YT live lyrics fix (2027-01-01, `607f929`):** timed lyrics for the signed-in native YouTube Music widget were missing because `lastwave-ytmusic/src/lyrics.rs::youtube()` asked the Android client with the account's `Cookie`/`Authorization: SAPISIDHASH`/`X-Goog-AuthUser` headers; YouTube returns `timedLyricsData` only to anonymous mobile requests. `innertube.rs` now has `call_as_anonymous` (visitor + `SOCS=CAI` only, never touches the sign-in cookie jar, ensures a visitorData token for Android), `youtube()` uses it, and `lyrics()` waterfall is YT timed -> LastWave API (`clashgram.org/api/get` -> `/search`) -> LRCLIB -> YT plain text. `jobs.rs::lyrics()` (SMTC/browser path) now tries LastWave API before LRCLIB and keeps plain text only as fallback until timed lines are found. CI run `53103416964` **green** (`153 passed` core, `88 passed` shell lib, `397 passed; 0 failed; 5 ignored` shell bin); artifact run `53103876998` **green** (`SmoothDeskEXT-dev`, artifact id `18386144834`, 7,586,108 bytes, exe 18,874,368 bytes, SHA-256 `ca43358dbb5c468539acf02a3727193c0be2f77ec91fb4af667b242c09193856`, expires 2027-01-08T07:02:43Z). Delivered locally as `dist-next-ui\SmoothDeskEXT.exe`.
  - **Merged-dock visualizer + cookie paste fix (2027-01-01, `56c1d5f` + `d975bc0`):**
    - *Merged-dock visualizer:* `layout::union(Option<Rect>, Rect)` / `layout::dock_radius(Rect)`; `overlay.rs` builds the dock rect (union of visible `What::Island(_)` surfaces) once before the viz block and, when `merged`, passes `BarViz` a single full-dock pill with the dock glass's radius, so Glow (0), Border (3) and Rings (4) outlines/glow follow the whole merged dock instead of drawing per-island outlines; non-merged keeps per-island pills. `compose/src/parts.rs` modes 0|3|4 use the averaged five bands `((p.a + p.b + p.c + p.d + p.e) / 5.0)` whenever `pills.len() == 1` (the merged dock pill), so the outline pulses with the whole mix. Bars/Wave/Mirror/Dots/Spark and custom presets already span the pills' bounds, so the single pill makes them cover the whole dock too.
    - *Cookie paste sign-in:* `cookies.rs::from_header` accepts a bare list, a `Cookie:` line (case-insensitive, trimmed), a newline-separated header block, or a one-line flattened "Copy request headers" block (`flattened_cookie` finds the `cookie:` label and stops the last cookie value at the space before the next header); control characters are rejected. `TextBox::insert` caps at 2,000 chars; added `TextBox::insert_up_to` and `input.rs` Ctrl+V uses 16,384 for `Field::YtCookie` so a whole header block isn't truncated. `innertube.rs` `Authorization` is multi-scheme space-joined `SAPISIDHASH` (from `SAPISID`, fallback `__Secure-3PAPISID`) + `SAPISID1PHASH` (`__Secure-1PAPISID`) + `SAPISID3PHASH` (`__Secure-3PAPISID`), each `{scheme} {time}_{sha1}[_u]`; `user_session_id` comes from `responseContext/mainAppWebResponseContext/datasyncId` (`USER||` -> `USER`, `DELEGATED||USER` -> `USER`), captured on own Web requests and cleared on `set_identity`/`renew`; with an ID the hash input is `"{user} {time} {sid} {origin}"` and the token ends `_u`. `auth.rs::SignIn::check` tries `X-Goog-AuthUser` indices `0..account::MAX_ACCOUNTS` (10, now `pub(crate)`) via `library::asked` when identity is the default, keeping the found identity + origin user; an explicitly chosen non-default identity is checked directly. User-facing `lastwave login ytmusic` strings replaced with plain UI-friendly literals in `innertube.rs` (401/403 expiry), `library.rs`, `lib.rs`, `pages.rs`; shell `music.rs` shows the error as-is (`No cookies were found in what was pasted...` for an empty jar). Unit tests added in `cookies.rs` (mixed-case `Cookie:`, block, flattened block), `innertube.rs` (hash vectors incl. `_u`, scheme fallback, `user_session_id`), `auth.rs` (pasted block), `core/edit.rs` (`insert_up_to`); `lastwave-ytmusic`'s own unit tests still cannot run in CI because `tests/fixtures/*.json` are absent from the repo (the crate builds normally as a dependency).
    - CI run `53108402004` **green** (`154 passed` core (+1), `5 passed` garbage, `7 passed` motion, `91 passed; 4 ignored` platform, `4 passed` shapes, `89 passed` shell lib (+1), `397 passed; 0 failed; 5 ignored` shell bin); artifact run `53108404720` **green** (`SmoothDeskEXT-dev`, artifact id `18389326439`, 7,589,224 bytes, exe 18,880,000 bytes, SHA-256 `57d8653964d9c641ddee5c701b12d79c38c2bd8862caf64e8d85507ae7176d95`, expires 2027-01-08T07:45:19Z). Delivered locally as `dist-next-ui\SmoothDeskEXT.exe`.
  - **App right-click menu** (`views/menu.rs::Menu::App`): adds `tr("App settings")` (already translated; `ms-settings:appsfeatures-app?{family}` or `ms-settings:appsfeatures`) and Pin to Start / Unpin from Start (`Act::StartPin(id, !start)`), grouped Win11-style; no fake jump-list/recent items.
  - **In-app icon theme downloads (2027-01-01, `5619068` + `e08fcff`):** Settings -> Appearance -> Icons -> **Get icon themes** lists `icontheme::catalog()` (Colloid, Reversal, Candy Icons, Numix Circle + Numix base, Paper, Papirus). `crates/shell/src/themes.rs` downloads each pack's GitHub `codeload` zip with `smooth_platform::web::fetch` (progress shown in Settings), extracts via `zip` (now a shell dependency) into `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes.tmp\<id>` using `icontheme::zip_destination()` rules, checks `index.theme`, then swaps into `icon-themes\<dest>`; `Act::IconThemeGet(String)`, `Msg::IconPack(IconPackMsg)`, `State.icon_pack_progress`, `App::icon_pack_msg` reloads packs and auto-applies the new theme via `set()`; picker menu has **Get icon themes**. Nothing GPL is bundled: packs are fetched on demand from their authors' repositories. Catalog test: `catalog_packs_and_zip_rules_map_into_themes`. CI run `53117514162` **green** (`161 passed` core (+1), `5 passed` garbage, `7 passed` motion, `92 passed; 4 ignored` platform, `4 passed` shapes, `89 passed` shell lib, `397 passed; 0 failed; 5 ignored` shell bin; no new warnings); artifact run `53118225096` **green** (`SmoothDeskEXT-dev`, artifact id `18393004513`, 8,259,771 bytes, exe 20,379,648 bytes, SHA-256 `ab2968ee299664662ae6f7f11606d9f713368d63abd8ebb98629c7091b16926e`, expires 2027-01-08T09:21:35Z). Delivered locally as `dist-next-ui\SmoothDeskEXT.exe`.
  - **Icon theme packs (2027-01-01, `941c478`):** `Bar.icon_theme: String` (default empty = original icons); Settings -> Look -> Icons has **Icon theme** picker, **Icon theme folder** / **Icon themes** Reload buttons, skipped-pack note. Freedesktop icon themes live in `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes\<Theme>\index.theme` (user-downloaded only; GPL artwork such as Papirus/Tela/Fluent/Numix is never bundled). `crates/core/src/icontheme.rs` parses `index.theme`/`Directories`/`ScaledDirectories`/`Inherits` (incl. `48x48@2x`, `apps/symbolic` layouts), resolves symlink-as-text files, looks up app ids/aliases and maps every `g::` Fluent glyph to freedesktop symbolic names; `crates/platform/src/image.rs::svg` rasterises SVG with `resvg` 0.51 (`default-features = false`, pure Rust); `crates/compose/src/painter.rs` draws tinted `GlyphArt` symbols for `Painter::icon`/`icon_rotated`/`Ui::sign`; `crates/shell/src/icons.rs` checks the active theme before Windows icons and keeps themed pictures separate in the disk cache. `Cargo.lock` at HEAD is already stale vs the workspace (CI resolves without `--locked`; resvg/usvg/tiny-skia are added on CI), regenerate it with the next release bump. CI run `53113266196` **green** (`160 passed` core (+6), `5 passed` garbage, `7 passed` motion, `92 passed; 4 ignored` platform (+1), `4 passed` shapes, `89 passed` shell lib, `397 passed; 0 failed; 5 ignored` shell bin; same pre-existing shell/compose/rust-explorer warnings, no new warnings); artifact run `53113838535` **green** (`SmoothDeskEXT-dev`, artifact id `18390124695`, 8,192,364 bytes, exe 20,250,112 bytes, SHA-256 `56a752fcfe917a27f98e05acc8fc924e2449af25f3e9b1a4b88ef43925b89394`, expires 2027-01-08T08:39:42Z). Delivered locally as `dist-next-ui\SmoothDeskEXT.exe`.
- **Previous release:** `v1.3.0` released (tag on `4e3dc94`, release run `52985278742` green, post-bump CI `52984270546` green); live beat-synced lyrics UX, README "Synced lyrics - 1, 2, 3" section, README feature GIF clips + linked upstream screenshots are all in `v1.3.0`
- **v1.4.0 release (2027-01-01, tag `v1.4.0` on `0b8a68a`):** explicit user approval ("everything is working fine now release this to ota"); `feat/next-ui` fast-forward merged to `main`; bumped `1.4.0` (`Cargo.toml`, `Cargo.lock` six `smooth-*` crates, `CHANGELOG.md` `## 1.4.0`), Settings -> About What's new in 1.4.0 (9 cards: icon theme packs, Get icon themes, merged glass dock, YT cookie sign-in, Home/History/Playlist tabs, Close YT service, pill size + Lyrics sheet, live synced lyrics, custom visualizer themes), README feature list synced. Pre-release CI `53127155751` green (`161 passed` core, `5` garbage, `7` motion, `92 passed; 4 ignored` platform, `4` shapes, `89` shell lib, `397 passed; 0 failed; 5 ignored` shell bin; same pre-existing warnings, no new warnings). Release run `53127712966` green (published 2027-01-01T11:01:09Z, non-draft/non-prerelease): `SmoothDeskEXT.exe` **20,378,112 bytes**, SHA-256 `1a8460caf346eb3c99cc8b9c488abf6348f3608a2f08c8225ed69e438bafe5ed`; `SHA256SUMS.txt` (85 bytes, sha256 `220b19db744e9829b48d7a19408265af72e8195bf26ed092299a3db87d8e8208`) matches; `SmoothDeskEXT --version` prints `SmoothDeskEXT 1.4.0`.
- **Actions speedup (`perf/actions-speedup`, `31abe05` merged to `main`):** `release.yml` split into parallel `test` + `release` jobs with `publish` gated on both (`needs: [test, release]`), read-only top-level permissions, `fetch-depth: 1`, banked artifact hand-off (`SmoothDeskEXT-release`: `dist/SmoothDeskEXT.exe` + `dist/SHA256SUMS.txt`) to `ubuntu-latest` publish with `--repo "$GITHUB_REPOSITORY"` so no checkout is needed; `ci.yml` and `artifact.yml` gained `Swatinem/rust-cache@v2`; all workflows dropped `rustup update stable --no-self-update && rustup default stable` (rely on `windows-latest` preinstalled stable; saves ~18s and stabilizes the rust-cache key). Branch verification: CI `53129122368` green (cold first cache build 421s: test 376s), artifact `53129126551` green (cold after rustc env hash change 495s: build 450s). GitHub Actions caches are branch-scoped, so the first run on `main` (CI `53130176728`, green) took 304s (test 266s) before saving a cache usable by later `main` runs; artifact `53130182359` on `main`.
- **README simplification (2027-01-01, approved by user "looks good update this"):** removed the cluttered text/ASCII banner and long galleries; the cleaned promo image (Wallpaper + YouTube Music + Lyrics sheet; bottom-right Gemini sparkle inpainted) is the hero `docs/images/hero.webp`. Showcase uses `docs/images/banner-wide.webp` (full width) plus `promo-interfaces.webp` and `promo-lyrics.webp` (2-column table); all four are `.webp` (~0.6 MB total). Deleted all 17 old `docs/images/` files (~19 MB: upstream screenshots, animated tour, feature GIFs). Credits are simple lines with author repos plus a `Reference — original author screenshots` blockquote linking `laroping/smooth-desktop#see-it`, `fursonek/smooth`, `HuhDept/WinRust#see-it`, and `Clash-Projects/LastWave-CLI`; hero line also links the three main author repos. Local-only (uncommitted): `readme-mockup.html` + `readme-mockup-assets/` in the workspace, raw cleaned PNGs in Downloads.
- **Done on `main`:**
  - `v1.1.0`, `v1.1.1`, `v1.1.2`, **`v1.2.0`** released (`v1.2.0` live on GitHub Releases, release run `52947497535` green, `SmoothDeskEXT.exe` + `SHA256SUMS.txt` uploaded with full changelog). `Cargo.toml` version is `1.2.0`.
  - **Batch 1 (`0b57762`):** Settings Search, Bluetooth Quick Connect + colored battery %, Lock Islands + Same Height, Round Corners Slider, Explorer Speedups & Crash-Safe Screenshots.
  - **Batch 2 (`feat/upstream-sync-b2` merged to `main`, CI `52936673120` green):** Battery Icon Styles, Custom Clock & Seconds Preview, Discord/Electron Notification Deep-Link, Windows Account DP, Full-Width Glass Bar Strip, Expanded 46-page Windows 11 Settings Search (`EXTRA_PAGES`), and 4×4 Start Drag-and-Drop Folders (`StartPins`, `StartFolder` sheet, `Field::FolderName`).
  - **Batch 3 (`feat/upstream-sync-b3` merged to `main`, CI `52941811218` green):** Precision Touchpad 3/4-Finger Gestures (`touchpad.rs`, `gesture.rs`), Mac-style Quick Look Spacebar tap/hold (`b4948f0`), Vertical/Upright Left & Right Bar placement (`0a706b9`, `e225c76`), 1.0.8 Polish (Permanent-mode startup toggle fix `a9de164`, typed-letter fade-in `8225ffa`, panel & rounded-corner glass shadows `761adfc`/`a28dec2`), 1.5s Instant Notification Polling (`notify.rs`), and interactive **What's new** guide cards in `Settings → About` (`Act::AboutTip`, `st.about_tip`).
  - **v1.2.0 Release Fixes (`3a83c70`, `4cccf55`, `b946a68`):** Fixed `Grab::Start` drag routing in `input.rs` so Start 4×4 drag-and-drop folders work, expanded About What's new to 7 cards, bumped `1.2.0` (`Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`).
  - **Custom Visualizer Themes (`feat/custom-visualizers` merged to `main` in `7fe003a`, post-merge CI `52962992522` green):** 9 styles (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`), JSON themes in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`, invalid-theme warnings with reasons, auto-reload on opening the Custom theme picker, and `docs/VISUALIZERS.md` starter kit. Details in the "Custom Visualizer Themes" section below.
  - **Custom-theme band-key fix (`a03546c` on `main`):** `compile_expr` mapped `b0..b4` to `p.b0..p.b4`, but `BarViz` stores the audio bands under property-set keys `a..e` (`BAR` in `crates/compose/src/parts.rs`), so any custom layer using audio bands failed to build and was silently skipped (`if let Ok(v) = made`). Fixed mapping to `p.a..p.e`, added test `band_names_compile_to_property_set_keys`, and added an overlay fallback to the built-in base style if a custom build still fails. CI `52965508160` **green** (`151 passed` core, `397 passed; 0 failed; 5 ignored` shell); artifact run `52965512284` **green** (`SmoothDeskEXT-dev`, id `18330436613`, 7,431,297 bytes, expires 2027-01-07T12:40:45Z). User confirmed: **"Working now"**.
  - **Docs updates:** `1efa04d` added `docs/VISUALIZERS.md` + README visualizer line; `065463f` explained `behind`-mode layers hidden inside the pill row; `c61bce5` added the coordinate-system/visibility section, visible-by-default examples, and the AI theme prompt + common-mistakes table; `44fe218` recorded the band-key fix. `839a3eb` made `EXAMPLE_JSON` and the Sunset Rings test use visible `top - ...` placement; `8f3e4f5` refreshed `AGENTS.md` + `docs/VISUALIZERS.md` (file maps, flow, gotchas, redundancy notes). CI `52967642319` **green** on `8f3e4f5` (`151 passed` core, `397 passed; 0 failed; 5 ignored` shell).
  - **Live lyrics UX (`9a4f940`, CI `52981683255` green):** new `crates/shell/src/views/lyrics.rs` (`What::Lyrics` floating sheet, `Lines`/`Now`/`NowLine`, `karaoke()` fill, 4 unit tests); Music island (`views/bar.rs::music_island`) sings the current synced line (`title · artist` over karaoke fill) while playing; hover = soft peek, left-click = pin/unpin (`Act::LyricsPeek`, `st.lyrics_pinned`), right-click = Music Hub (`What::Music`); Music Hub Lyrics tab uses the same karaoke fill + "Finding lyrics." pending state; `app.rs` `want_lyrics()` / `yt_fetch_current_lyrics()` fetch per track (SMTC via LRCLIB, YT via LastWave) with `lyrics_pending` / `yt_lyrics_pending` and stale-answer guards, `Tick::Lyrics` (33ms) / `Tick::Second` karaoke timer; `overlay.rs` always floats the Lyrics sheet from the Music island (`grows_from(Lyrics)=None`, `panel_owner(Lyrics)=Some(Island::Music)`). README now has the "Synced lyrics - 1, 2, 3" section. Test counts: 151 core, 87 shell lib (incl. 4 lyrics tests), 397 shell bin passed.
  - **README showcase (`7b49b00`, CI `52968405473` green):** README rewritten with badges, generated `docs/images/hero.webp`, animated `docs/images/showcase.webp` tour, screenshot gallery (`dark`, `light`, `settings`, `files`, `tasks`, `search`, `clipboard`, `banner`), generated `docs/images/visualizer-aurora.webp` custom-theme preview, full modifications list, and complete upstream credits. Generated images live in `docs/images/` (no personal screenshots); base screenshots are upstream Smooth Desktop visuals.
  - **README feature GIF clips + upstream links (`b73211b`):** six real SmoothDeskEXT clips cut from the user's approved recording (muted, looped, personal name masked, Explorer/Start skipped) live in `docs/images/` as `music-hub.gif`, `wallpaper.gif`, `visualizer-styles.gif`, `visualizer-live.gif`, `vertical-bar.gif`, `custom-settings.gif` (~12.5 MB total) and are shown in the README "Feature clips" gallery. The upstream Smooth Desktop tour + screenshots moved under "Upstream visuals & original screenshots" with every image and repo name linking to `laroping/smooth-desktop`, `fursonek/smooth`, and `HuhDept/WinRust` so readers can browse the original authors' screenshots. Source recording and local `readme-preview/` MP4 stay uncommitted.
  - **v1.3.0 release (tag `v1.3.0` on `4e3dc94`, release run `52985278742` green, post-bump CI `52984270546` green):** explicit user confirmation to release; bumped `1.3.0` (`Cargo.toml`, `Cargo.lock` six smooth-* crates, `CHANGELOG.md`), Settings -> About What's new now 9 cards (live synced lyrics + custom visualizer themes), tag `v1.3.0` pushed. GitHub Release `SmoothDeskEXT 1.3.0` is live (non-draft, non-prerelease, published 2026-12-31T15:00:33Z): `SmoothDeskEXT.exe` 18,471,936 bytes + `SHA256SUMS.txt` (`fdba16b0fa6fbbd1047aacf1656821e58c02eede2ba1bee06d6c1ab507fd5330`).
- **Do not touch:** `v1.0.10` / `v1.1.0` / `v1.1.1` / `v1.1.2` / `v1.2.0` / `v1.3.0` / `v1.4.0` / `v1.5.0` / `v1.6.0` tags; future releases/tags/version bumps without explicit user confirmation.
- **Next steps:** v1.4.0 is live on GitHub Releases (`releases/latest`), so OTA `update.rs` picks it up. Windows Explorer icon theming via Windhawk (Resource Redirect) was discussed and **dropped by the user** (2027-01-01) — do not implement Explorer/Windhawk integration. Optional future improvement: regenerate a fresh `Cargo.lock` via CI and commit it (currently stale vs workspace; CI resolves without `--locked`). Repo README images are the four cleaned promo `.webp` files under `docs/images/` (`hero`, `banner-wide`, `promo-interfaces`, `promo-lyrics`); local-only assets under `readme-preview/` (`showcase-preview.mp4`, `telegram-banner.*`, `smoothdesk-promo.*`), `readme-mockup.html`, and `readme-mockup-assets/` stay uncommitted. When adding new README images, convert to `.webp` (the four current images total ~0.6 MB) and keep Credits + the author reference links intact. For any new feature work start from `origin/main`, update this Live State, verify via CI, and keep release changes for explicit confirmation.

---

## 2. Upstream Sources & Attribution
| Component | Source / Upstream | Role in `SmoothDeskEXT` |
| :--- | :--- | :--- |
| Desktop shell, compositor, Start, Quick Settings | [`laroping/smooth-desktop`](https://github.com/laroping/smooth-desktop) | Fork base & main UI architecture |
| Glass bar & motion design | [`fursonek/smooth`](https://github.com/fursonek/smooth) | Original Smooth design |
| Explorer, Task Manager, Win32 picker & style engine | [`HuhDept/WinRust`](https://github.com/HuhDept/WinRust) | `crates/common`, `crates/files`, `crates/tasks`, `crates/picker` + OCR/TempClean/Toss inspirations |
| LastWave YT Music engine | [`Clash-Projects/LastWave-CLI`](https://github.com/Clash-Projects/LastWave-CLI) | Vendored `crates/lastwave-{core,os,audio,ytmusic}` (GPL-3, `LICENSE.lastwave`, `NOTICE`, `THIRD_PARTY_LICENSES.md`) |
| Online wallpapers | [Wallhaven API](https://wallhaven.cc) | Landscape (`16x9,16x10,21x9`) catalogue in `jobs.rs` + `views/widgets.rs` |
| Synced lyrics | [LRCLIB](https://lrclib.net) + [`Clash-Projects/LastWaveLyricsAPI`](https://github.com/Clash-Projects/LastWaveLyricsAPI) (`clashgram.org`) | Waterfall synced lyrics lookup in `jobs.rs` / `music.rs` |
| Optional external user tools (never bundled) | `yt-dlp`, `mpv`, voidtools `Everything` | Music audio stream (`\\.\pipe\smooth-mpv`), fast NTFS search (`EVERYTHING_IPC`) |

---

## 3. Repository & Crate Structure
```text
Cargo.toml                    # Workspace root (current version: 1.2.0)
README.md                     # Public feature overview (links docs/VISUALIZERS.md)
CHANGELOG.md                  # Release history (1.2.0 is latest)
AGENTS.md                     # This agent guide
docs/
├── DESIGN.md                 # Upstream UI/design notes
├── VISUALIZERS.md            # Music visualizer theme schema, geometry, examples, AI prompt, repo map
└── images/                   # README/design screenshots (.webp)
licenses/winrust/             # Upstream WinRust licenses
LICENSE / LICENSE.lastwave / NOTICE / THIRD_PARTY_LICENSES.md
.github/workflows/
├── ci.yml                    # PR + manual test workflow
├── artifact.yml              # Manual 7-day SmoothDeskEXT-dev artifact build
└── release.yml               # v* tag release pipeline (parallel test + release exe/SHA256, gated publish)
crates/
├── core/src/                 # Pure Rust domain logic (no Win32 UI)
│   ├── config.rs             # TOML config structs & defaults (Look, Bar, General, SearchCfg, VisualizerStyle, PartsStyle)
│   ├── visualizer.rs         # Custom visualizer schema, scan/load/validate, compile_expr(), EXAMPLE_JSON, tests
│   ├── release.rs            # GitHub Release JSON parser (`Not-RK/SmoothDeskEXT`, `SmoothDeskEXT.exe`, `Memory`)
│   ├── i18n.rs + lang/*.txt  # Translation table checked by `everything_has_a_translation`
│   └── search.rs, calc.rs, quickadd.rs, color.rs, feeds.rs, layout.rs, start.rs, store.rs, tasks.rs, ...
├── compose/src/              # DirectComposition + Direct2D visual layer
│   ├── parts.rs              # GPU visuals: `Wave`, `BarViz` (8 built-in modes + custom layers), `Frame`, `Marquee`
│   └── gfx.rs, glass.rs, painter.rs, play.rs, thumbs.rs, effect.rs
├── motion/src/               # Spring physics & motion curves
├── shapes/src/               # Geometry, rect, colors
├── platform/src/             # Win32 / WinRT OS bridges
│   ├── files.rs              # `typed_path`, `drive_or_folder`, `everything` (WM_COPYDATA IPC), `quick`, `search`
│   ├── keys.rs               # Low-level key hook (`WH_KEYBOARD_LL`) + `Key` enum (`Find`, `Wall`, `MusicWidget`, ...)
│   ├── net.rs                # Wi-Fi/Bluetooth; `saved_profiles` fallback without Location
│   ├── media.rs              # Windows SMTC `Track` model & session listener
│   ├── audio.rs              # WASAPI 5-band audio levels (`BANDS = 5`) & volume
│   ├── util.rs               # `data_dir()` = `%LOCALAPPDATA%\SmoothDeskEXT`
│   └── image.rs, wins.rs, wallpaper.rs, web.rs, power.rs, notify.rs, stats.rs, tray.rs, touchpad.rs, ...
├── common/src/               # `winrust-common` shared style/theme library
│   ├── home.rs               # `home::Look` (`light`, `accent`, `glass`, `tint`, `style`)
│   └── style/                # `Style` enum (Normal, Mac, Sakura, Lagoon, Ruby, Win11Dark, Win11Light), windows_looks, backdrop
├── lastwave-core/            # Vendored LastWave engine (catalog, player, lyrics, paths, service)
├── lastwave-os/              # Vendored LastWave OS layer (windows/media, power, secrets, settings)
├── lastwave-audio/           # Vendored LastWave audio transport (mpv IPC over `\\.\pipe\smooth-mpv`)
├── lastwave-ytmusic/         # Vendored LastWave YouTube Music client (search, home, library, player)
├── files/src/                # `rust-explorer` (`--files` / class `RustExplorer`)
├── tasks/src/                # `rtaskmgr-win32` (`--tasks` / class `NativeWindowsGuiWindow`)
├── picker/src/               # `winrust-picker` shared UI helper
└── shell/src/                # `SmoothDeskEXT.exe` binary (`smooth-shell`)
    ├── main.rs               # CLI flags (`--try`, `--files`, `--tasks`, `--quit`, `--install`, `--handover`, `--version`)
    ├── app.rs                # Main event loop (`Msg`, `Tick`, `tune`, `update_now`, `take_keys`, `leave`)
    ├── state.rs              # UI `State`, `Act`/`What`/`Page`/`Menu` enums, `custom_vizs`, `viz_version`, `reload_custom_vizs()`
    ├── acts.rs               # Action dispatcher (Media, Music, Lyrics, OCR, CleanTemp, VizReload/VizOpenFolder, Menu open auto-reload)
    ├── music.rs              # LastWave YT Music engine bridge (background tokio runtime, search/play/queue/lyrics)
    ├── jobs.rs               # Background threads: Everything+local search, Wallhaven, Lyrics, OCR, CleanTemp, yt-dlp/mpv bridge
    ├── search.rs             # Launcher scoring (`What::Find` / `What::Start`): `wp`, `m <song>`, `d:`, `>`, `?`
    ├── layout.rs             # Taskbar island layout (`hide_idle_pill` panel exception, `ShowDesktop` inline placement)
    ├── overlay.rs            # Per-monitor DirectComposition overlay, `BarViz` mount, `viz` key, `behind` placement
    ├── parts.rs              # Companion app host integration (`share_accent`, `restyle`, `look()`)
    ├── install.rs, update.rs # Self-installer/uninstaller, OTA updater (`Stage`, live progress, `--handover`, `clean`)
    ├── win.rs                # Win32 window proc + native `RegisterHotKey` (`HOTKEY_FIND`, `HOTKEY_WALL`, `HOTKEY_MUSIC`)
    └── views/
        ├── bar.rs          # Taskbar islands (`Pill`, `Apps`, `Status`, `Music`, `ShowDesktop`, `Wallpaper`, etc.)
        ├── home.rs         # Home popup (header, media card + `Lyrics` + `×` Stop, timer, stash/todo/notes, calendar)
        ├── music.rs        # Music hub (`Win+Shift+Y`): mini-player, YT search/results/queue/lyrics tabs
        ├── settings.rs     # Settings tabs (Look, Bar → Music visualizer + custom theme pickers, Home, About, ...)
        ├── menu.rs         # Dropdown menus (`Menu::VizStyle`, `Menu::VizCustom`, status/network/sound/battery menus, ...)
        ├── switcher.rs     # `Alt+Tab` live window grid + always-visible search bar
        ├── quick.rs        # Quick Settings (`Copy text` OCR, Wi-Fi saved profiles fallback)
        ├── start.rs, find.rs, clock.rs, welcome.rs, widgets.rs, clips.rs
        └── mod.rs          # View registry, `draw`, `topic`, `title`, `key`, `size`, `shadow`, `radius`
```

---

## 4. Custom Visualizer Themes — Where Everything Lives

User-facing docs: **`docs/VISUALIZERS.md`** (schema, coordinate system/visibility, examples, AI prompt, invalid-theme warnings, troubleshooting, repo map). Keep it in sync with any schema/behaviour change.

### 4.1 Where to place what
| What | Location |
|---|---|
| Theme JSON files | `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<name>.json` |
| Theme id | File stem without `.json`; saved in `config.toml` `[bar] visualizer_custom` |
| Starter example | `example-neon-rings.json`, auto-written by `ensure_example()` only when the folder has no valid themes |
| Config keys | `[bar] visualizer` (bool), `visualizer_style` (`glow|bars|wave|border|rings|mirror|dots|spark|custom`), `visualizer_custom` (theme id) |
| In-app UI | **Settings -> Bar -> Music**: visualizer toggle, **Visualizer style** dropdown, **Custom theme** dropdown, **Open folder**, **Reload** |
| Invalid theme warnings | Red `N invalid theme(s) skipped - see Settings` row in `Menu::VizCustom`; `Skipped N invalid theme(s) - file: reason` note in Settings |

### 4.2 Source map (where to edit what)
| File | Responsibility |
|---|---|
| `crates/core/src/visualizer.rs` | `VizBase` (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark` + `mode()` → `0..=7`), `VizShape` (`Rect`, `Circle`, `Ring`), `VizLayer`, `CustomViz` (+ `repair()`), `EXAMPLE_JSON`, `scan()` → `(valid, issues)`, `list()`, `load()`, `ensure_example()`, `load_file()` validation, `compile_expr()` sandboxed compiler. Tests: `example_json_parses_and_compiles`, `band_names_compile_to_property_set_keys`, `unsafe_identifiers_are_rejected`, `two_layer_sunset_rings_theme_parses`, `scan_keeps_valid_themes_and_reports_invalid_files`. |
| `crates/core/src/config.rs` | `VisualizerStyle` enum + `Bar.visualizer`, `Bar.visualizer_style`, `Bar.visualizer_custom`. |
| `crates/compose/src/parts.rs` | `BarViz::new()`, `BarViz::custom()`, `BarViz::build()`: built-in modes `0..=7`, custom `layers` rendering (`rect`/`circle`/`ring`, repeat 1..=48, max 16 layers), `BAR = [a, b, c, d, e]` property-set keys, `set()` smoothing, `color()` updates. |
| `crates/shell/src/state.rs` | `State.custom_vizs`, `State.custom_viz_errors`, `State.viz_version`, `reload_custom_vizs()`, `active_custom_viz()`, `Act::VizReload`, `Act::VizOpenFolder`, `Menu::VizStyle`, `Menu::VizCustom`. |
| `crates/shell/src/acts.rs` | `Act::VizReload` / `VizOpenFolder`; opening `Menu::VizCustom` calls `reload_custom_vizs()` + bumps `viz_version` (auto-reload without clicking Reload). |
| `crates/shell/src/overlay.rs` | Maps `VisualizerStyle` → `(mode, custom_id, custom_viz)`, builds `BarViz::custom()` (fallback to built-in base on error), rebuild key `(mode, custom_id, viz_version, pill bounds)`, honors `custom_viz.behind` (`InsertAtBottom` vs `InsertAtTop`), gates on `visualizer && music_playing() && !kept_off && side.shows(Island::Apps)`. |
| `crates/shell/src/views/settings.rs` | `Page::Bar` → Music section: toggle, style dropdown, custom theme dropdown, Open folder/Reload buttons, invalid-theme note (up to 6 details). |
| `crates/shell/src/views/menu.rs` | `Menu::VizStyle` (9 plain-literal rows) and `Menu::VizCustom` (display `name`, checkmark on active, red invalid summary row, Open folder, Reload). |
| `docs/VISUALIZERS.md` | User + contributor guide. |

### 4.3 How it flows
1. Startup (`app.rs`) and `reload_custom_vizs()` call `visualizer::ensure_example()` + `scan(dir)` → valid themes in `st.custom_vizs`, skipped files in `st.custom_viz_errors`.
2. Picker (`views/settings.rs` / `views/menu.rs`) lists themes by JSON `"name"`; selecting stores the file stem in `bar.visualizer_custom`.
3. `overlay.rs` resolves `VisualizerStyle::Custom` → `st.active_custom_viz()` (saved id or first valid theme) → `BarViz::custom()`, which draws `layers` if non-empty, otherwise falls back to `base` mode.
4. `BarViz::set()` animates `BAR` keys `a..e`; `compile_expr()` maps user `b0..b4` to `p.a..p.e`.

### 4.4 Gotchas (do not regress)
- **Band keys:** `b0..b4` MUST compile to `p.a..p.e` (not `p.b0..p.b4`); `BarViz` stores bands under `BAR = a..e`. Mismatch = every custom layer using audio silently fails to build. Covered by `band_names_compile_to_property_set_keys`.
- **Geometry:** `x`/`y` are top-left; `behind: true` draws under pill glass, so `cy`-centred layers are hidden. Bottom bar → `y = top - gap*scale - h`; top bar → `y = bottom + gap*scale`; or `behind: false` to draw on top. `docs/VISUALIZERS.md` has the diagram + AI prompt.
- **Validation:** empty file, invalid JSON, bad colour (not `#rrggbb`), or invalid expression (unknown identifier, bad char, >256 chars) → file skipped with reason; valid themes still load.
- **UI strings:** visualizer labels/notes are plain literals (not `tr("...")`) to stay i18n-safe.
- **Example theme:** `EXAMPLE_JSON` uses `behind: true` + `top - ...` placement so the generated example is visible by default.

### 4.5 Adding a new built-in style (checklist)
1. `crates/core/src/config.rs`: add variant to `VisualizerStyle`.
2. `crates/core/src/visualizer.rs`: add `VizBase` variant + `mode()` mapping.
3. `crates/compose/src/parts.rs`: add `BarViz::build()` match arm for the new mode.
4. `crates/shell/src/overlay.rs`: map the style to its mode.
5. `crates/shell/src/views/settings.rs` + `views/menu.rs`: add label rows (plain literals).
6. Update `docs/VISUALIZERS.md` + this file, run CI, confirm green.

---

## 5. Custom Modifications & Feature Map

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
- **Native Hotkeys:** `crates/shell/src/win.rs` & `app.rs` (`take_keys()`): `RegisterHotKey` for `Alt+Space` (`HOTKEY_FIND`, falls back to `WH_KEYBOARD_LL` if taken), `Win+Shift+W` (`HOTKEY_WALL` → `Key::Wall`), and `Win+Shift+Y` (`HOTKEY_MUSIC` → Music widget), each with hook fallback via `keys.rs` & `input.rs`.
- **`Alt+Tab` Search:** `crates/shell/src/views/switcher.rs` keeps compact search bar visible on 2+ windows; `crates/shell/src/input.rs` (`filter_switcher()`) matches multi-word tokens across app name + title.

### Media, Music Hub, Visualizer, Lyrics & Companion Apps
- **Taskbar Music Visualizer:** 9 styles (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`) in `crates/core/src/config.rs` (`VisualizerStyle`) + `crates/core/src/visualizer.rs` (custom theme schema/compiler) + `crates/compose/src/parts.rs` (`BarViz`) + `crates/shell/src/overlay.rs` (`viz`) + `crates/shell/src/views/settings.rs` & `views/menu.rs` (pickers). Custom JSON themes live in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`; see `docs/VISUALIZERS.md` and section 4 above. Only active while `music_playing()` is true; `0%` idle CPU.
- **Universal Music Hub (`Win+Shift+Y`):** `crates/shell/src/music.rs` (LastWave engine bridge) + `crates/shell/src/views/music.rs` (mini-player + YT search/results/queue/lyrics) + `crates/lastwave-{core,os,audio,ytmusic}` (vendored, GPL-3). `Settings -> Bar -> Music` has the `YT Music Widget` toggle + `yt-dlp`/`mpv` status/Install/Recheck (`jobs.rs` `check_music_deps`/`install_music_deps`).
- **Music Bridge (`yt-dlp` + `mpv`, legacy OFF mode):** Search `m <song>` (`search.rs`); streams audio headless (`--no-video`, `--input-ipc-server=\\.\pipe\smooth-mpv`), renders metadata + thumbnail into `st.track` (`app.rs` `Msg::MusicTrack`/`Msg::MusicPaused`), routes Play/Pause (`acts.rs`) and Seek (`input.rs`), `×` Stop beside `Lyrics` (`views/home.rs`), auto-cleans `mpv` in `app.rs` (`leave()`). Never both music UIs active; single `mpv` owner.
- **Smart Lyrics Waterfall:** `crates/shell/src/jobs.rs` (`lyrics()`): title cleaner (`clean_song_title`) → LastWave API (`clashgram.org/api/get` raw then cleaned → `clashgram.org/api/search`) → LRCLIB (`lrclib.net/api/get` raw then cleaned → `lrclib.net/api/search`); plain-only answers are kept as fallback until timed lines are found.
- **Native YT lyrics (`lastwave-ytmusic`):** `lyrics.rs::youtube()` asks the Android client anonymously (`InnerTube::call_as_anonymous`, visitor + `SOCS=CAI`, no account `Cookie`/`Authorization`/`X-Goog-AuthUser`, Set-Cookie ignored) because YouTube only returns `timedLyricsData` to unauthenticated mobile clients; `lyrics()` then tries LastWave API (`clashgram.org/api/get` → `/search`), LRCLIB, and keeps YouTube plain text only as the last resort. `parse_lrc` in `lastwave-core/src/lyrics.rs` is now `pub`.
- **Live Lyrics UX:** `crates/shell/src/views/lyrics.rs` (floating lyrics sheet + `karaoke()` fill) + `views/bar.rs` (`music_island`) + `views/music.rs` (Lyrics tab) + `app.rs` (`want_lyrics`, `yt_fetch_current_lyrics`, `Tick::Lyrics`). Hover = peek (`open_soft(What::Lyrics)`), left-click = pin/unpin (`Act::LyricsPeek`), right-click = Music Hub. Always floats from the Music island (`grows_from` returns `None`).
- **Companion Style Sync (`RustExplorer` & `rtaskmgr`):** `config.rs` (`PartsStyle`: `Default`, `Glass`, `Sakura`, `Lagoon`, `Ruby`), `common/src/home.rs`, `common/src/style/windows_looks.rs`, `common/src/style/backdrop.rs`, `shell/src/parts.rs`, `app.rs` (triggers `parts::restyle()` on all `look` changes), `settings.rs`.
- **Home Alignment Polish:** `crates/shell/src/views/home.rs` (header clock/gear alignment, `Lyrics` flush right, 4px progress/transport gap, balanced bottom padding).

### Icon Themes
- **Freedesktop icon theme packs:** Place `index.theme` packs under `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes\<Theme>\` (Papirus, Numix Circle + Numix base as a separate pack folder, Colloid etc.; Catppuccin Iconify JSON has no `index.theme` and is not supported). `crates/core/src/icontheme.rs`: parser/resolver/alias table/`glyph_names()` + 6 tests (`app_aliases_and_direct_names`, `glyph_names_cover_ui_symbols`, `inherits_hicolor_and_symlinked_files`, `parses_index_and_picks_by_size_and_kind`, `scan_finds_packs_and_reports_broken_ones`, `symbolic_names_prefer_symbolic_folders_and_candidates`), pure logic only; `crates/platform/src/image.rs::svg` (resvg, premultiplied BGRA); `crates/compose/src/painter.rs` (`GlyphArt`, `Shared::set_glyph_theme`/`clear_glyphs`, `themed_icon` tinted cache); `crates/shell/src/icons.rs` (`set_theme`/`themed`/`glyph_art`, theme-aware disk-cache key); `crates/shell/src/acts.rs` (`refresh_icon_theme`), `app.rs` (startup hook + `set()` theme change + `build()` SIZE change), `state.rs` (`reload_icon_themes`, `icon_themes`, `icon_theme_errors`), `views/settings.rs` (`Page::Look` Icons section), `views/menu.rs` (`Menu::IconTheme`). Lookup order: manual `bar.icons` override -> theme pack (app id / exe stem / aliases) -> `Inherits` chain -> `hicolor` -> Windows icon. UI glyphs are tinted with the call-site colour; missing symbol falls back to the Fluent font glyph. All new UI labels/notes are plain literals (i18n-safe).
- **Built-in downloader:** `icontheme::catalog()` (in `crates/core/src/icontheme.rs`) lists Colloid, Reversal, Candy Icons, Numix Circle (+ Numix base), Paper and Papirus with their `codeload.github.com` zips, size limits and path rules (`src/`/`links/` or repo theme folder -> `icon-themes/<id>`). `crates/shell/src/themes.rs` downloads, stages under `icon-themes.tmp`, validates `index.theme` and swaps folders; `App::icon_pack_msg` (`acts.rs`) refreshes and applies the pack. GPL artwork is never bundled in repo/exe.

### System, Installer & OTA
- **Saved Wi-Fi Fallback:** `crates/platform/src/net.rs` (`saved_profiles` via `WlanGetProfileList` + `WlanConnect` when `ERROR_ACCESS_DENIED` blocks scan without Location), `views/quick.rs`.
- **Productivity Tools:** Screen OCR (`jobs.rs` `ocr_clipboard`), Disk `Clean Temp` (`jobs.rs` `clean_temp`), Window Toss (`wins.rs` `toss_next`).
- **Clean Installer & Fixed OTA:** `crates/shell/src/install.rs` (`SmoothDeskEXT.exe`, `Programs\SmoothDeskEXT`, `SmoothDeskEXT.lnk`, Uninstall key `SmoothDeskEXT`); `crates/shell/src/update.rs` & `app.rs` & `settings.rs` (live `%` + `MB` progress in `Stage::Fetching`, AV lock 4× retry in `place()`, ready/fail toast, cleans stray exe in data dir).

---

## 6. Intentional Removals / Behavior Changes vs Upstream
- Removed forced `"Search with <engine>"` clutter on every query (`search.rs`; kept only on empty local results or explicit `? <query>`).
- Removed hardcoded corner-pinning of `ShowDesktop` (`layout.rs` commit `631be459`; stays inline with the bar).
- Removed automatic CI workflow runs on `main` pushes (`ci.yml` commit `70ebe1d8`) to avoid duplicate builds alongside tag-triggered releases; use `workflow_dispatch` for post-push checks.

---

## 7. Release Status
- **Latest Live Build:** `v1.4.0` (`https://github.com/Not-RK/SmoothDeskEXT/releases/tag/v1.4.0`) - release run `53127712966` green (tag `v1.4.0` on `0b8a68a`, published 2027-01-01T11:01:09Z, non-draft/non-prerelease), `SmoothDeskEXT.exe` (20,378,112 bytes, SHA-256 `1a8460caf346eb3c99cc8b9c488abf6348f3608a2f08c8225ed69e438abafe5ed`) + `SHA256SUMS.txt` uploaded and matching. `Cargo.toml` version `1.4.0`.
- **In v1.4.0:** icon theme packs (`941c478`), in-app icon theme downloads (`5619068` + `e08fcff`), merged glass dock + visualizer following the dock (`953f386`, `56c1d5f`), YouTube Music cookie-paste sign-in + Home/History/Playlist tabs (`5ffdee7`, `b4ff98c`, `8752fb9`, `d975bc0`, `cf99e1d`), music pill sizing + Lyrics sheet mini-player, Close YT service, anonymous timed YouTube lyrics + LastWave fallback (`607f929`), 9 Settings What's new in 1.4.0 cards, README feature list.
- **Previous releases:** `v1.3.0` (live beat-synced lyrics + Lyrics sheet, custom visualizer themes + 4 styles, README GIF clips) - release run `52985278742`; `v1.2.0` (custom clock, vertical bar, Start folders, touchpad gestures), `v1.1.2`, `v1.1.1` (Start redesign, Music hub, resizable Settings, `artifact.yml`), `v1.1.0` (LastWave YT Music widget), `v1.0.10` (movable Settings, Show desktop in Status pill), `v1.0.9`.
- **Next release steps (ONLY after explicit user confirmation, updated for `31abe05`):** bump `Cargo.toml` + `Cargo.lock` + `CHANGELOG.md`, update Settings -> About What's new cards, get CI green, push `v*` tag; `release.yml` now runs `test` and `release` (build + `--version` + SHA256 + `SmoothDeskEXT-release` artifact) in parallel, and `publish` (ubuntu-latest) creates the non-draft/non-prerelease Release only after both pass. Old timing (single job): ~9-14 min; expected new timing ~max(test, release) + ~30s publish with warm caches. The new `publish` job has only been syntax-checked (PyYAML) and gate-reviewed on a branch; the first tag after `31abe05` is its end-to-end test. If `publish` fails, the exe is still on the release run's `SmoothDeskEXT-release` artifact and the release can be published manually with `gh release create`.

---

## 8. Quick Reference: Where to Get / Place What
| Need | Where |
|---|---|
| User-facing visualizer docs / theme schema / AI prompt | `docs/VISUALIZERS.md` |
| Design notes | `docs/DESIGN.md` |
| README showcase assets (`hero.webp`, `banner-wide.webp`, `promo-interfaces.webp`, `promo-lyrics.webp`) | `docs/images/` |
| Release history | `CHANGELOG.md` |
| Custom theme JSON to use | `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<name>.json` |
| App config to inspect/edit | `%LOCALAPPDATA%\SmoothDeskEXT\config.toml` (`[bar] visualizer*` keys, `[bar] icon_theme`) |
| Custom icon theme packs to use | `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes\<Theme>\index.theme` (Freedesktop icon themes; empty `bar.icon_theme` = original icons) |
| One-click icon theme downloads | Settings -> Appearance -> Icons -> **Get icon themes** (Colloid, Reversal, Candy Icons, Numix Circle, Paper, Papirus; fetched from GitHub into `icon-themes`) |
| Dev build for user testing | GitHub Actions run of `artifact.yml` → artifact `SmoothDeskEXT-dev` (`gh run download <run-id> --repo Not-RK/SmoothDeskEXT -n SmoothDeskEXT-dev`) |
| CI test command | `cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell` |
| Visualizer tests | `crates/core/src/visualizer.rs` `#[cfg(test)] mod tests` (run via `smooth-core`) |
| Icon theme tests | `crates/core/src/icontheme.rs` `#[cfg(test)] mod tests` (via `smooth-core`); `crates/platform/src/image.rs` `svg_is_rasterised` (via `smooth-platform`) |

### Known redundancy / cleanup notes (not urgent)
- `LICENSE.lastwave` is byte-identical to `LICENSE` (both GPL-3); it is referenced by `NOTICE`, `THIRD_PARTY_LICENSES.md`, and `README.md` for LastWave attribution, so keep or replace references with `LICENSE` deliberately.
- Per-crate `LICENSE-APACHE` / `LICENSE-MIT` copies in `crates/{compose,motion,shapes}` are identical (standard Cargo layout).
- `ci.yml` and `release.yml` repeat the same test command intentionally (release re-verifies before publishing).
- Visualizer example JSON is duplicated in `docs/VISUALIZERS.md` and `visualizer.rs` (`EXAMPLE_JSON` + `two_layer_sunset_rings_theme_parses`); keep them in sync when changing schema/geometry.
- Style labels (`Glow..Custom`) are repeated in `views/settings.rs`, `views/menu.rs`, and `overlay.rs`; could be centralized later if drift becomes likely.
- `README.md` references exactly four `docs/images/*.webp` files (`hero`, `banner-wide`, `promo-interfaces`, `promo-lyrics`, ~0.6 MB total), all cleaned AI-made SmoothDeskEXT promo visuals; upstream author screenshots are not bundled — they are linked from the hero line and the Credits "Reference — original author screenshots" blockquote. The 17 old upstream screenshots/tour/feature GIFs were removed from `docs/images/` on 2027-01-01.
- `README.md` duplicates the feature list and `CHANGELOG.md` summaries (README is the public overview; keep both in sync for releases).
