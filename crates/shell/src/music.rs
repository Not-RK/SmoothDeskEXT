//! LastWave YouTube Music engine bridge.
//! Runs `YtMusic` and `Player` on a named background tokio runtime and forwards results/events
//! back to the UI thread via `Msg::Yt`.
#![allow(dead_code)]

use crate::jobs::{self, Link, Msg};
use lastwave_core::{
    catalog::Track,
    home::Home,
    lyrics::{Lyrics, LyricsQuery},
    paths::Paths,
    player::PlayerEvent,
};
use lastwave_ytmusic::{Player, YtMusic};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use tokio::sync::mpsc;

/// The signed-in YouTube Music account as the interface shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YtUser {
    pub name: String,
    pub email: Option<String>,
    pub handle: Option<String>,
}

impl YtUser {
    /// First letter of the name, for the avatar circle.
    pub fn initial(&self) -> String {
        self.name
            .trim()
            .chars()
            .find(|c| c.is_alphanumeric())
            .and_then(|c| c.to_uppercase().next())
            .map(String::from)
            .unwrap_or_else(|| "Y".into())
    }
}

/// Counts of the signed-in account's library, for Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YtLibrary {
    pub liked: u32,
    pub playlists: usize,
    pub albums: usize,
    pub artists: usize,
}

/// Messages of the background browser-cookie sign-in.
pub enum YtAuthMsg {
    /// Several Google accounts are signed in to the browser; pick one by index.
    Choose { seq: u64, accounts: Vec<(String, String)>, pick: std::sync::mpsc::Sender<usize> },
    Done { seq: u64, result: Result<YtUser, String> },
}

/// Messages sent from the background LastWave runtime to the shell UI thread.
pub enum YtMsg {
    Event(PlayerEvent),
    Search { query: String, tracks: Result<Vec<Track>, String> },
    QueueTracks { tracks: Result<Vec<Track>, String> },
    Lyrics { uri: String, lyrics: Result<Option<Lyrics>, String> },
    Cover { uri: String, pixels: Option<Pixels> },
    Home { result: Result<Home, String> },
    Account { result: Result<Option<YtUser>, String> },
    Library { result: Result<Option<YtLibrary>, String> },
    Auth(YtAuthMsg),
    SignedOut(Result<(), String>),
    Error(String),
}

pub struct YtEngine {
    rt: tokio::runtime::Runtime,
    paths: Paths,
    client: YtMusic,
    player: Arc<Mutex<Option<Player>>>,
    link: Link,
    search_seq: Arc<AtomicU64>,
}

impl YtEngine {
    pub fn new(link: Link) -> Result<Self, String> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .thread_name("lastwave-yt")
            .build()
            .map_err(|e| format!("Failed to start music runtime: {e}"))?;
        let paths = Paths::resolve().map_err(|e| format!("Failed to resolve music paths: {e}"))?;
        let client = YtMusic::new(&paths).map_err(|e| format!("Failed to init YT Music: {e}"))?;
        Ok(Self {
            rt,
            paths,
            client,
            player: Arc::new(Mutex::new(None)),
            link,
            search_seq: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn deps_status() -> (bool, bool) {
        (jobs::locate_ytdlp().is_some(), jobs::locate_mpv().is_some())
    }

    pub fn search(&self, query: String) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        let seq = self.search_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let current_seq = self.search_seq.clone();
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let res = client
                .search(&q)
                .await
                .map(|r| r.tracks)
                .map_err(|e| format!("Search failed: {e}"));
            if current_seq.load(Ordering::SeqCst) == seq {
                link.send(Msg::Yt(YtMsg::Search { query: q, tracks: res }));
            }
        });
    }

    pub fn play(&self, context_uri: String, track_uri: Option<String>) {
        let existing = self.player.lock().unwrap().clone();
        if let Some(player) = existing {
            if let Err(e) = player.play(context_uri.clone(), track_uri.clone()) {
                // Player channel died; clear it and re-spawn below.
                *self.player.lock().unwrap() = None;
                let _ = e;
            } else {
                return;
            }
        }
        let client = self.client.clone();
        let paths = self.paths.clone();
        let player_slot = self.player.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            if jobs::locate_mpv().is_none() {
                // Still let Player::spawn_with_args try in case mpv is on PATH,
                // or surface its clean error message.
            }
            let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<PlayerEvent>();
            let extra_args: Vec<String> = std::env::var("LASTWAVE_MPV_ARGS")
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_owned)
                .collect();
            match Player::spawn_with_args(client, &paths, u16::MAX, ev_tx, extra_args).await {
                Ok(player) => {
                    *player_slot.lock().unwrap() = Some(player.clone());
                    let link_ev = link.clone();
                    tokio::spawn(async move {
                        while let Some(ev) = ev_rx.recv().await {
                            link_ev.send(Msg::Yt(YtMsg::Event(ev)));
                        }
                    });
                    if let Err(e) = player.play(context_uri, track_uri) {
                        link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
                    }
                }
                Err(e) => {
                    link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
                }
            }
        });
    }

    pub fn toggle(&self, has_track: bool) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.toggle(has_track) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn pause(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            let _ = player.pause();
        }
    }

    pub fn next(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.next() {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn previous(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.previous() {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn seek(&self, position_ms: u32) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            let _ = player.seek(position_ms);
        }
    }

    pub fn skip_to(&self, uri: String) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.skip_to(&uri) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn add_to_queue(&self, uri: String) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.add_to_queue(&uri) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn stop(&self) {
        if let Some(player) = self.player.lock().unwrap().take() {
            player.shutdown();
        }
    }

    /// Stops playback and mpv, then ends the runtime so in-flight yt-dlp lookups are dropped
    /// (their child processes are killed on drop).
    pub fn shutdown(self) {
        self.stop();
        self.rt.shutdown_timeout(std::time::Duration::from_millis(400));
    }

    pub fn fetch_queue(&self, uris: Vec<String>) {
        if uris.is_empty() {
            self.link.send(Msg::Yt(YtMsg::QueueTracks { tracks: Ok(Vec::new()) }));
            return;
        }
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let res = client
                .tracks_by_uri(&uris)
                .await
                .map_err(|e| format!("Queue lookup failed: {e}"));
            link.send(Msg::Yt(YtMsg::QueueTracks { tracks: res }));
        });
    }

    pub fn fetch_lyrics(&self, uri: String, title: String, artist: String, album: String, duration_ms: u32) {
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let query = LyricsQuery {
                uri: &uri,
                title: &title,
                artist: &artist,
                album: &album,
                duration_ms,
            };
            let res = client
                .lyrics(&query)
                .await
                .map_err(|e| format!("Lyrics lookup failed: {e}"));
            link.send(Msg::Yt(YtMsg::Lyrics { uri, lyrics: res }));
        });
    }

    pub fn fetch_cover(&self, uri: String, url: String) {
        let link = self.link.clone();
        os::util::thread("yt-cover", move || {
            let pixels = os::web::fetch(&url, 2 << 20, |_| {})
                .ok()
                .and_then(|bytes| os::image::decode(&bytes, 256).ok());
            link.send(Msg::Yt(YtMsg::Cover { uri, pixels }));
        });
    }

    /// YouTube Music's Home feed for the Quick dial grid.
    pub fn fetch_home(&self) {
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let result = client.home(None).await.map_err(|e| format!("{e}"));
            link.send(Msg::Yt(YtMsg::Home { result }));
        });
    }

    /// Who the saved sign-in belongs to; `None` when signed out.
    pub fn fetch_account(&self) {
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let result = if !client.signed_in() {
                Ok(None)
            } else {
                client
                    .account()
                    .await
                    .map(|a| a.map(|a| YtUser { name: a.name, email: a.email, handle: a.handle }))
                    .map_err(|e| format!("{e}"))
            };
            link.send(Msg::Yt(YtMsg::Account { result }));
        });
    }

    /// Liked songs, playlists, albums and artists of the signed-in account.
    pub fn fetch_library(&self) {
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            if !client.signed_in() {
                link.send(Msg::Yt(YtMsg::Library { result: Ok(None) }));
                return;
            }
            let result: Result<Option<YtLibrary>, String> = async {
                let liked = client.liked_count().await.map_err(|e| format!("{e}"))?;
                let playlists = client.library_playlists().await.map(|v| v.len()).unwrap_or(0);
                let albums = client.saved_albums().await.map(|v| v.len()).unwrap_or(0);
                let artists = client.followed_artists().await.map(|v| v.len()).unwrap_or(0);
                Ok(Some(YtLibrary { liked, playlists, albums, artists }))
            }
            .await;
            link.send(Msg::Yt(YtMsg::Library { result }));
        });
    }
}

/// Reads the YouTube login cookie a browser on this PC already has (the default browser first,
/// then the others), asks YouTube which accounts it belongs to, lets the user pick when the
/// browser has several signed in, checks the chosen one and saves it in place of the old
/// sign-in. Nothing is opened: when no browser has a YouTube sign-in the error says so.
/// `seq` lets the interface ignore answers of an old attempt, `cancel` stops the work.
pub fn sign_in_from_browser(link: Link, browser_name: Option<String>, seq: u64, cancel: Arc<AtomicBool>) {
    os::util::thread("yt-signin", move || {
        let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(rt) => rt,
            Err(e) => {
                link.send(Msg::Yt(YtMsg::Auth(YtAuthMsg::Done { seq, result: Err(format!("Failed to start sign-in: {e}")) })));
                return;
            }
        };
        rt.block_on(async move {
            let done = |result: Result<YtUser, String>| {
                link.send(Msg::Yt(YtMsg::Auth(YtAuthMsg::Done { seq, result })));
            };
            if jobs::locate_ytdlp().is_none() {
                return done(Err("yt-dlp isn't installed on this PC. Install it from Required tools below, then try again.".into()));
            }
            let paths = match Paths::resolve() {
                Ok(p) => p,
                Err(e) => return done(Err(format!("Couldn't find the data folder: {e}"))),
            };
            let default = browser_name
                .and_then(|name| lastwave_ytmusic::auth::browsers().into_iter().find(|b| b.name == name))
                .or_else(lastwave_ytmusic::auth::default_browser);
            // Use the YouTube login cookie a browser already has; no browser or page is opened.
            let mut list = lastwave_ytmusic::auth::browsers();
            if let Some(first) = default {
                list.retain(|b| b.name != first.name);
                list.insert(0, first);
            }
            if list.is_empty() {
                return done(Err("No supported browser profile was found on this PC.".into()));
            }
            let mut last = String::new();
            let mut found = None;
            for browser in list.iter_mut() {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                match lastwave_ytmusic::auth::from_browser(&paths, browser).await {
                    Ok(Some(signin)) => {
                        found = Some((signin, browser.name.clone()));
                        break;
                    }
                    Ok(None) => last = format!("{} isn't signed in to YouTube.", browser.name),
                    Err(e) => last = format!("{e}"),
                }
            }
            let Some((signin, name)) = found else {
                let why = if last.is_empty() { String::new() } else { format!(" {last}") };
                return done(Err(format!(
                    "No YouTube sign-in cookie was found.{why} Sign in at music.youtube.com in your browser, then click Sign in again."
                )));
            };
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let accounts = match signin.accounts().await {
                Ok(a) if !a.is_empty() => a,
                Ok(_) => return done(Err(format!("YouTube didn't list a Google account for {name}."))),
                Err(e) => return done(Err(format!("YouTube didn't accept {name}'s cookies: {e}"))),
            };
            let chosen = if accounts.len() == 1 {
                0
            } else {
                let (tx, rx) = std::sync::mpsc::channel::<usize>();
                let labels: Vec<(String, String)> = accounts
                    .iter()
                    .map(|a| (a.name.clone(), a.email.clone().or_else(|| a.handle.clone()).unwrap_or_default()))
                    .collect();
                link.send(Msg::Yt(YtMsg::Auth(YtAuthMsg::Choose { seq, accounts: labels, pick: tx })));
                match rx.recv_timeout(std::time::Duration::from_secs(180)) {
                    Ok(i) if i < accounts.len() => i,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return done(Err("Timed out choosing a Google account.".into())),
                    // Canceled: leave the old sign-in alone.
                    _ => return,
                }
            };
            if accounts.len() > 1 {
                signin.choose(&accounts[chosen]);
            }
            let account = accounts[chosen].clone();
            match signin.check().await {
                Ok(u) => {
                    // Canceled while YouTube was checking the account: don't replace the saved
                    // sign-in behind the user's back.
                    if cancel.load(Ordering::Relaxed) {
                        return;
                    }
                    let user = YtUser {
                        name: if account.name.trim().is_empty() { u.name } else { account.name.clone() },
                        email: account.email.clone(),
                        handle: account.handle.clone(),
                    };
                    match signin.save(&paths) {
                        Ok(()) => done(Ok(user)),
                        Err(e) => done(Err(format!("Couldn't save the sign-in: {e}"))),
                    }
                }
                Err(e) => done(Err(format!("YouTube didn't accept that account: {e}"))),
            }
        });
    });
}

/// Removes temporary browser cookie exports that an earlier run left behind (for example after a
/// crash or a forced exit), so no browser cookie dump stays on disk. Only files older than three
/// minutes are touched: a yt-dlp cookie export times out after 120 s, so an export in progress is
/// never removed. Call this only while the music engine is not playing (startup, service close).
pub fn sweep_stale_cookie_exports() {
    const EXPORT_GRACE: std::time::Duration = std::time::Duration::from_secs(180);
    let Ok(paths) = Paths::resolve() else { return };
    let secret = paths.ytmusic_cookies();
    let Some(dir) = secret.file().parent() else { return };
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !(name.starts_with("browser-export-") && name.ends_with(".txt")) {
            continue;
        }
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > EXPORT_GRACE);
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Ends `mpv` and `yt-dlp` child processes this program started that are still alive after the
/// engine went down, so "Close YouTube Music service" leaves nothing running in the background.
pub fn kill_child_tools() {
    let me = std::process::id();
    let parents = winrust_common::proc::parent_ids();
    let tools = ["mpv.exe", "mpv.com", "yt-dlp.exe", "yt-dlp"];
    for (pid, name) in winrust_common::proc::list() {
        if parents.get(&pid) == Some(&me) && tools.iter().any(|t| name.eq_ignore_ascii_case(t)) {
            winrust_common::proc::kill(pid);
        }
    }
}

/// Forgets the saved YouTube Music cookies in the background.
pub fn sign_out(link: Link) {
    os::util::thread("yt-signout", move || {
        let result = match Paths::resolve() {
            Ok(paths) => lastwave_ytmusic::auth::sign_out(&paths).map_err(|e| format!("{e}")),
            Err(e) => Err(format!("{e}")),
        };
        link.send(Msg::Yt(YtMsg::SignedOut(result)));
    });
}
