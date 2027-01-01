//! Work done away from the interface: files, network, pictures. Each job sends its result back.
use smooth_core::agents::Agent;
use smooth_core::color::Color;
use smooth_core::date::{self, Date};
use smooth_core::feeds::{self, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::{self, Event};
use smooth_core::removal::Remove;
use smooth_core::stash::{is_shot, Picture, StashKind};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use smooth_platform::util::{data_dir, hwnd, thread, to_local};
use smooth_platform::Post;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Everything that arrives from other threads.
pub enum Msg {
    Key(os::keys::Key),
    Gesture(smooth_core::gesture::Gesture),
    Track(Option<os::media::Track>),
    Players(Vec<os::media::Player>),
    Levels([f32; os::audio::BANDS]),
    Sound(os::audio::Sound),
    Net(os::net::Net),
    Screens(Vec<os::power::Screen>),
    Schemes((Option<os::power::Mode>, Vec<os::power::Plan>)),
    InUse(os::privacy::InUse),
    Notes(os::notify::Event),
    Told(String, bool),
    /// Whether an administrator could end the start with Windows.
    Autostart(bool),
    Tray(os::tray::Event),
    Windows(os::wins::Change),
    Stats(os::stats::Stats),
    Top(Vec<os::stats::Process>),
    Release(crate::update::Answer),
    FetchProgress(smooth_core::release::Version, u64, u64),
    /// The new version is here and works, or what went wrong.
    Fetched(Result<smooth_core::release::Version, String>),
    /// It has taken the place of this one, which can end.
    Swapped(Result<(), String>),
    /// Permanent mode was switched, or not.
    Permanent(crate::permanent::Outcome),
    /// How much memory the cleaning gave.
    Freed(u64),
    Copied(Copied),
    /// The pointer moves with something dragged out of the stash.
    Dragged,
    /// It has been let go; `true` when somebody took it.
    Taken(bool),
    Icon(String, Option<Pixels>),
    /// The id and the name of an app that is gone, or what went wrong.
    Uninstalled(String, String, Result<(), String>),
    Apps(Vec<os::apps::App>),
    /// Installed apps changed on this computer.
    AppsChanged,
    /// What is pinned to the Windows taskbar.
    Pins(Vec<smooth_core::tasks::Shortcut>),
    Name(String, String),
    Recent(Vec<(String, String)>),
    Files(String, Vec<os::files::Hit>),
    Weather(Option<Weather>),
    Towns(Vec<Town>),
    Events(Vec<Event>),
    Github(Vec<(Date, u8, u32)>),
    /// The threads of T3 Code, if they could be read.
    Agents(Option<Vec<Agent>>),
    /// A small picture of the desktop, its colour, and blurred ones for glass, by screen.
    Wallpaper(Pixels, Option<Color>, Vec<(isize, Pixels)>),
    Wallpapers(Vec<String>),
    Wallhaven(Vec<WallItem>, bool, bool),
    Lyrics(String, Vec<LyricLine>),
    MusicTrack(Option<os::media::Track>),
    MusicPaused,
    MusicDeps(bool, bool),
    MusicInstalling(bool),
    /// Icon theme pack download: progress line or result.
    IconPack(crate::themes::IconPackMsg),
    Yt(crate::music::YtMsg),
    Say(String, String),
    /// Windows shows another picture than before.
    OtherWallpaper,
    ChosenIcon(String, String),
    /// Colour under the pointer while picking; `true` when it was clicked.
    Picked(Option<(Color, i32, i32, bool)>),
}

/// A way back to the interface's thread, which it wakes up.
#[derive(Clone)]
pub struct Link {
    tx: Sender<Msg>,
    host: isize,
    woken: Arc<AtomicBool>,
}
impl Link {
    pub fn new(host: isize) -> (Link, Receiver<Msg>) {
        let (tx, rx) = channel();
        (Link { tx, host, woken: Default::default() }, rx)
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        // One wake-up is enough for any number of messages.
        if !self.woken.swap(true, SeqCst) {
            unsafe {
                let _ = PostMessageW(Some(hwnd(self.host)), crate::win::WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }
    /// Call before reading the messages.
    pub fn awake(&self) {
        self.woken.store(false, SeqCst);
    }
    pub fn post<T: 'static>(&self, wrap: fn(T) -> Msg) -> Post<T> {
        let me = Mutex::new(self.clone());
        Arc::new(move |v| me.lock().unwrap().send(wrap(v)))
    }
}

/// Loads pictures. Windows takes some 35 ms for one icon of a store app, hence several threads. What was asked
/// for last comes first: that is what is on the screen now.
pub struct Loader(Arc<(Mutex<Vec<(String, Option<isize>)>>, Condvar)>);
impl Loader {
    pub fn new(link: &Link) -> Loader {
        let all = Arc::new((Mutex::new(vec![]), Condvar::new()));
        for _ in 0..2 {
            let (all, link) = (all.clone(), link.clone());
            thread("pictures", move || loop {
                let mut list = all.1.wait_while(all.0.lock().unwrap(), |l: &mut Vec<(String, Option<isize>)>| l.is_empty()).unwrap();
                let Some((key, window)) = list.pop() else { continue };
                drop(list);
                let p = crate::icons::load(&key, window);
                link.send(Msg::Icon(key, p));
            });
        }
        Loader(all)
    }
    pub fn load(&self, key: String, window: Option<isize>) {
        self.0 .0.lock().unwrap().push((key, window));
        self.0 .1.notify_one();
    }
}

pub struct Copied {
    pub kind: StashKind,
    pub picture: Option<Picture>,
    /// A small version of a screenshot, to show at once.
    pub small: Option<Pixels>,
}

/// Reads what was copied, when told that something was. Programs may take their time to hand it over,
/// and a big picture takes a while to save.
pub fn clips(link: &Link) -> Sender<()> {
    let (tx, rx) = channel::<()>();
    let link = link.clone();
    thread("clipboard", move || {
        let mut sequence = 0;
        while rx.recv().is_ok() {
            // Of several in a row only the last is still there.
            while rx.try_recv().is_ok() {}
            // What we copied ourselves is already where it belongs.
            if os::clipboard::owner() == link.host {
                continue;
            }
            // Asked first: the program may be gone once its picture has been read.
            let from = os::clipboard::owner_program().unwrap_or_default();
            let plain = |kind| Some(Copied { kind, picture: None, small: None });
            let c = os::clipboard::read_changed(0, &mut sequence).and_then(|c| match c {
                os::clipboard::Clip::Text(t) => plain(StashKind::Text(t)),
                os::clipboard::Clip::Files(f) => plain(StashKind::Files(f)),
                os::clipboard::Clip::Image(p) => keep_picture(&p, None, &from),
                os::clipboard::Clip::Png(b) => keep_picture(&os::image::decode(&b, 0).ok()?, Some(&b), &from),
            });
            if let Some(c) = c {
                link.send(Msg::Copied(c));
            }
        }
    });
    tx
}
/// The longer side of a picture that is looked at closely.
pub const BIG: u32 = 720;
/// Save a picture that was copied. It gets a name that says something wherever it is dragged to, in a
/// folder of its own.
fn keep_picture(p: &Pixels, png: Option<&[u8]>, from: &str) -> Option<Copied> {
    let shot = is_shot(from, os::keys::since_snip());
    let dir = data_dir().join("stash");
    // The same picture gets the same name, so copying it twice keeps it once.
    let sum = p.bgra.as_chunks::<8>().0.iter().fold(p.w as u64 * 31 + p.h as u64, |h, c| (h.rotate_left(5) ^ u64::from_le_bytes(*c)).wrapping_mul(0x517c_c1b7_2722_0a95));
    let own = dir.join(format!("{sum:016x}"));
    // Versions before 0.4 had no folders.
    let old = own.with_extension("png");
    let there = || std::fs::read_dir(&own).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "png"));
    let path = match Some(old).filter(|o| o.exists()).or_else(there) {
        Some(p) => p,
        None => {
            std::fs::create_dir_all(&own).ok()?;
            let what = if shot { tr("Screenshot") } else { tr("Picture") };
            let path = own.join(format!("{what} {}.png", date::stamp(os::util::local_now())));
            match png {
                Some(b) => smooth_core::store::write_atomic(&path, b).ok()?,
                None => os::image::save_png(&path, p).ok()?,
            }
            path
        }
    };
    let k = (BIG as f32 / p.w.max(p.h) as f32).min(1.0);
    Some(Copied {
        picture: Some(Picture { w: p.w, h: p.h, bytes: path.metadata().map_or(0, |m| m.len()), shot }),
        small: shot.then(|| p.shrink((p.w as f32 * k) as u32, (p.h as f32 * k) as u32)),
        kind: StashKind::Image(path.to_string_lossy().into_owned()),
    })
}

#[derive(Clone, Copy)]
pub struct StatsAsk {
    pub network: bool,
    pub disks: bool,
    pub disk_activity: bool,
    /// Also list which programs take the most.
    pub top: bool,
}

/// Measures the computer when asked.
pub fn stats(link: &Link) -> Sender<StatsAsk> {
    let (tx, rx) = channel::<StatsAsk>();
    let link = link.clone();
    thread("stats", move || {
        let mut s = os::stats::Sampler::default();
        while let Ok(mut ask) = rx.recv() {
            while let Ok(next) = rx.try_recv() {
                ask = StatsAsk { top: ask.top || next.top, ..next };
            }
            // The list first: a disk that has to wake up can hold up the rest for seconds.
            if ask.top {
                link.send(Msg::Top(s.top(6)));
            }
            link.send(Msg::Stats(s.sample_requested(ask.disks, ask.disk_activity, ask.network)));
        }
    });
    tx
}

static APPS: AtomicU64 = AtomicU64::new(0);
pub fn apps(link: &Link) {
    let link = link.clone();
    let turn = APPS.fetch_add(1, SeqCst) + 1;
    thread("apps", move || {
        // Quick to read, so the bar does not wait for the list of apps to have its pins.
        link.send(Msg::Pins(os::apps::taskbar_pins()));
        let mut v = os::apps::installed();
        for g in os::apps::steam() {
            // Keep the Start shortcut and let the manifest supply the game folder.
            if let Some(a) = v.iter_mut().find(|a| smooth_core::tasks::same_steam_game(&a.id, &a.name, &g.id, &g.name)) {
                if a.id == g.id && a.place.is_empty() {
                    a.place = g.place;
                }
            } else {
                v.push(g);
            }
        }
        v.sort_by_key(|a| a.name.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect::<String>());
        // A newer scan has started in the meantime.
        if APPS.load(SeqCst) == turn {
            link.send(Msg::Apps(v));
        }
    });
}
/// Have the icons of all apps on the disk, so that Start has them at once. Costs something only the first
/// time and after a while, and then takes it easy.
pub fn keep_icons(ids: Vec<String>) {
    static TURN: AtomicU64 = AtomicU64::new(0);
    let turn = TURN.fetch_add(1, SeqCst) + 1;
    thread("icons", move || {
        os::util::low_priority();
        std::thread::sleep(Duration::from_secs(4));
        for id in ids {
            if TURN.load(SeqCst) != turn {
                return;
            }
            if crate::icons::keep(&id) {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        crate::icons::sweep();
    });
}
/// Remove an app, and tell when it is gone. An uninstaller asks questions and starts others to do the
/// work, so what counts is the list of Windows. After ten minutes nobody waits any more.
pub fn uninstall(link: &Link, a: os::apps::App) {
    let link = link.clone();
    thread("uninstall", move || {
        let there = || match &a.remove {
            Remove::Entry(e) => os::apps::listed(e),
            Remove::Steam(_) => os::apps::steam().iter().any(|g| g.id == a.id),
            _ => false,
        };
        let done = match os::apps::uninstall(&a.remove) {
            Ok(false) => return,
            Ok(true) => {
                let mut turns = 0;
                while there() {
                    turns += 1;
                    if turns > 300 {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
                Ok(())
            }
            Err(e) => Err(e),
        };
        link.send(Msg::Uninstalled(a.id, a.name, done));
    });
}
pub fn describe(link: &Link, exe: String) {
    let link = link.clone();
    thread("name", move || {
        let name = os::wins::describe(&exe);
        link.send(Msg::Name(exe, name));
    });
}
pub fn recent(link: &Link) {
    let link = link.clone();
    thread("recent", move || link.send(Msg::Recent(os::apps::recent(6))));
}
pub fn wallpapers(link: &Link) {
    let link = link.clone();
    thread("wallpapers", move || link.send(Msg::Wallpapers(os::wallpaper::choices(60))));
}

#[derive(Clone, Debug, PartialEq)]
pub struct WallItem {
    pub id: String,
    pub thumb: String,
    pub url: String,
}

static WALLHAVEN: AtomicU64 = AtomicU64::new(0);

pub fn wallhaven(link: &Link, query: String, sort: &str, page: u32, append: bool) {
    let link = link.clone();
    let sort = sort.to_string();
    let turn = WALLHAVEN.fetch_add(1, SeqCst) + 1;
    thread("wallhaven", move || {
        let q = query.trim();
        let sorting = if q.is_empty() { sort.as_str() } else { "relevance" };
        let mut url = format!("https://wallhaven.cc/api/v1/search?sorting={sorting}&purity=100&ratios=16x9,16x10,21x9&page={page}");
        if !q.is_empty() {
            url.push_str("&q=");
            url.push_str(&smooth_core::search::encode(q));
        }
        let (items, has_more) = os::web::get(&url)
            .ok()
            .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
            .and_then(|v| {
                let items: Vec<WallItem> = v
                    .get("data")?
                    .as_array()?
                    .iter()
                    .filter_map(|e| {
                        let w = e.get("dimension_x").and_then(|n| n.as_u64()).unwrap_or(1);
                        let h = e.get("dimension_y").and_then(|n| n.as_u64()).unwrap_or(0);
                        (w >= h).then(|| Some(WallItem { id: e.get("id")?.as_str()?.to_string(), thumb: e.get("thumbs")?.get("small")?.as_str()?.to_string(), url: e.get("path")?.as_str()?.to_string() })).flatten()
                    })
                    .collect();
                let cur = v.get("meta").and_then(|m| m.get("current_page")).and_then(|n| n.as_u64()).unwrap_or(page as u64);
                let last = v.get("meta").and_then(|m| m.get("last_page")).and_then(|n| n.as_u64()).unwrap_or(cur);
                let more = !items.is_empty() && cur < last;
                Some((items, more))
            })
            .unwrap_or_default();
        if WALLHAVEN.load(SeqCst) == turn {
            link.send(Msg::Wallhaven(items, append, has_more));
        }
    });
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricLine {
    pub time: f64,
    pub text: String,
}

static LYRICS: AtomicU64 = AtomicU64::new(0);

fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let mut out = vec![];
    for line in raw.lines() {
        let mut rest = line.trim();
        let mut times = vec![];
        while let Some(after) = rest.strip_prefix('[') {
            let Some(end) = after.find(']') else { break };
            let tag = &after[..end];
            if let Some((m, s)) = tag.split_once(':') {
                if let (Ok(mm), Ok(ss)) = (m.trim().parse::<f64>(), s.trim().parse::<f64>()) {
                    times.push(mm * 60.0 + ss);
                }
            }
            rest = after[end + 1..].trim_start();
        }
        let text = rest.trim();
        if !text.is_empty() && !times.is_empty() {
            for time in times {
                out.push(LyricLine { time, text: text.to_string() });
            }
        }
    }
    out.sort_by(|a, b| a.time.total_cmp(&b.time));
    out
}

fn clean_song_title(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let (mut paren, mut bracket) = (0usize, 0usize);
    for ch in raw.chars() {
        match ch {
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            _ if paren == 0 && bracket == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split('|').next().unwrap_or(&out).trim().to_string()
}

fn extract_lyrics(v: &serde_json::Value) -> Option<Vec<LyricLine>> {
    if let Some(s) = v.get("syncedLyrics").and_then(|x| x.as_str()) {
        let parsed = parse_lrc(s);
        if !parsed.is_empty() {
            return Some(parsed);
        }
    }
    v.get("plainLyrics")
        .and_then(|x| x.as_str())
        .map(|p| p.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| LyricLine { time: -1.0, text: l.to_string() }).collect())
        .filter(|v: &Vec<LyricLine>| !v.is_empty())
}

pub fn lyrics(link: &Link, title: String, artist: String) {
    let link = link.clone();
    let key = format!("{title} - {artist}");
    let turn = LYRICS.fetch_add(1, SeqCst) + 1;
    thread("lyrics", move || {
        let clean = clean_song_title(&title);
        let t_raw = smooth_core::search::encode(title.trim());
        let t_clean = smooth_core::search::encode(&clean);
        let a = smooth_core::search::encode(artist.trim());

        fn is_synced(lines: &[LyricLine]) -> bool {
            lines.iter().any(|line| line.time >= 0.0)
        }
        let fetch_obj = |url: &str| -> Option<Vec<LyricLine>> {
            os::web::get(url).ok().and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok()).and_then(|v| extract_lyrics(&v))
        };
        let pick_synced = |arr: &[serde_json::Value]| -> Option<Vec<LyricLine>> {
            let found: Vec<Vec<LyricLine>> = arr.iter().filter_map(extract_lyrics).collect();
            let timed = found.iter().find(|l| l.iter().any(|line| line.time >= 0.0)).cloned();
            timed.or_else(|| found.into_iter().next())
        };
        let keep = |best: &mut Option<Vec<LyricLine>>, found: Option<Vec<LyricLine>>| {
            let Some(found) = found else { return };
            if best.as_ref().is_none_or(|old| !old.iter().any(|line| line.time >= 0.0) && is_synced(&found)) {
                *best = Some(found);
            }
        };
        let have_timed = |best: &Option<Vec<LyricLine>>| best.as_ref().is_some_and(|lines| is_synced(lines));
        let q = smooth_core::search::encode(&format!("{clean} {}", artist.trim()).trim().to_string());
        let mut best: Option<Vec<LyricLine>> = None;

        // LastWave Lyrics API (clashgram.org) first: it has more songs than LRCLIB. Plain-only
        // answers are kept as a fallback, but the lookup goes on until timed lines are found.
        keep(&mut best, fetch_obj(&format!("https://clashgram.org/api/get?track_name={t_raw}&artist_name={a}")));
        if !have_timed(&best) && clean != title.trim() {
            keep(&mut best, fetch_obj(&format!("https://clashgram.org/api/get?track_name={t_clean}&artist_name={a}")));
        }
        if !have_timed(&best) {
            if let Some(arr) = os::web::get(&format!("https://clashgram.org/api/search?q={q}"))
                .ok()
                .and_then(|j| serde_json::from_str::<Vec<serde_json::Value>>(&j).ok())
            {
                keep(&mut best, pick_synced(&arr));
            }
        }
        if !have_timed(&best) {
            keep(&mut best, fetch_obj(&format!("https://lrclib.net/api/get?track_name={t_raw}&artist_name={a}")));
        }
        if !have_timed(&best) && clean != title.trim() {
            keep(&mut best, fetch_obj(&format!("https://lrclib.net/api/get?track_name={t_clean}&artist_name={a}")));
        }
        if !have_timed(&best) {
            if let Some(arr) = os::web::get(&format!("https://lrclib.net/api/search?q={q}"))
                .ok()
                .and_then(|j| serde_json::from_str::<Vec<serde_json::Value>>(&j).ok())
            {
                keep(&mut best, pick_synced(&arr));
            }
        }
        if LYRICS.load(SeqCst) == turn {
            link.send(Msg::Lyrics(key, best.unwrap_or_default()));
        }
    });
}

pub fn ocr_clipboard(link: &Link) {
    let link = link.clone();
    thread("ocr", move || {
        let px = match os::clipboard::read(0) {
            Some(os::clipboard::Clip::Image(p)) => Some(p),
            Some(os::clipboard::Clip::Png(b)) => os::image::decode(&b, 0).ok(),
            _ => None,
        };
        let Some(p) = px else {
            link.send(Msg::Say("Screen OCR".into(), "Take a screenshot first (Win+Shift+S)".into()));
            return;
        };
        match os::image::ocr(&p) {
            Ok(text) if !text.trim().is_empty() => {
                let len = text.trim().chars().count();
                os::clipboard::write(link.host, &os::clipboard::Clip::Text(text));
                link.send(Msg::Say("Screen OCR".into(), format!("Copied {len} characters to clipboard")));
            }
            _ => link.send(Msg::Say("Screen OCR".into(), "No text found in image".into())),
        }
    });
}

fn sweep_dir(dir: &std::path::Path) -> u64 {
    let mut freed = 0u64;
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            freed += sweep_dir(&p);
            let _ = std::fs::remove_dir(&p);
        } else if let Ok(m) = e.metadata() {
            let sz = m.len();
            if std::fs::remove_file(&p).is_ok() {
                freed += sz;
            }
        }
    }
    freed
}

pub fn clean_temp(link: &Link) {
    let link = link.clone();
    thread("clean-temp", move || {
        let mut dirs = vec![std::env::temp_dir()];
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let p = std::path::PathBuf::from(local).join("Temp");
            if !dirs.contains(&p) {
                dirs.push(p);
            }
        }
        let freed: u64 = dirs.iter().map(|d| sweep_dir(d)).sum();
        let mb = freed as f64 / (1024.0 * 1024.0);
        let msg = if mb >= 0.1 { format!("Freed {mb:.1} MB from Temp folders") } else { "Temp folders are already clean".into() };
        link.send(Msg::Say("Disk Clean".into(), msg));
    });
}

const MPV_PIPE: &str = r"\\.\pipe\smooth-mpv";
const NO_WIN: u32 = 0x0800_0000;

fn find_bin(names: &[&str], extra: &[String]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    for path in extra {
        if std::path::Path::new(path).is_file() {
            return Some(path.clone());
        }
    }
    for n in names {
        if let Ok(out) = std::process::Command::new("where.exe").arg(n).creation_flags(NO_WIN).output() {
            if out.status.success() {
                if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().map(str::trim).find(|l| !l.is_empty()) {
                    return Some(line.to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn locate_ytdlp() -> Option<String> {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let extra = [format!(r"{local}\Microsoft\WinGet\Links\yt-dlp.exe")];
    find_bin(&["yt-dlp.exe", "yt-dlp"], &extra)
}

pub(crate) fn locate_mpv() -> Option<String> {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let extra = [
        r"C:\Program Files\MPV Player\mpv.exe".to_string(),
        r"C:\Program Files\MPV Player\mpv.com".to_string(),
        r"C:\Program Files (x86)\MPV Player\mpv.exe".to_string(),
        format!(r"{local}\Programs\mpv\mpv.exe"),
        format!(r"{local}\Microsoft\WinGet\Links\mpv.exe"),
    ];
    find_bin(&["mpv.exe", "mpv.com", "mpv"], &extra)
}

fn mpv_ipc(line: &str) -> bool {
    use std::io::Write;
    std::fs::OpenOptions::new()
        .write(true)
        .open(MPV_PIPE)
        .and_then(|mut f| f.write_all(line.as_bytes()))
        .is_ok()
}

pub fn check_music_deps(link: &Link) {
    let link = link.clone();
    thread("music-deps", move || {
        let yt = locate_ytdlp().is_some();
        let mpv = locate_mpv().is_some();
        link.send(Msg::MusicDeps(yt, mpv));
    });
}

pub fn install_music_deps(link: &Link) {
    let link = link.clone();
    thread("music-install", move || {
        use std::os::windows::process::CommandExt;
        link.send(Msg::MusicInstalling(true));
        let mut pkgs = vec![];
        if locate_ytdlp().is_none() {
            pkgs.push(("yt-dlp", "yt-dlp.yt-dlp"));
        }
        if locate_mpv().is_none() {
            pkgs.push(("mpv", "shinchiro.mpv"));
        }
        if pkgs.is_empty() {
            link.send(Msg::MusicDeps(true, true));
            link.send(Msg::MusicInstalling(false));
            link.send(Msg::Say("Music Bridge".into(), "yt-dlp and mpv are already installed".into()));
            return;
        }
        link.send(Msg::Say("Music Bridge".into(), format!("Installing {} via winget...", pkgs.iter().map(|p| p.0).collect::<Vec<_>>().join(" & "))));
        let mut failed = vec![];
        for (name, id) in pkgs {
            let ok = std::process::Command::new("winget.exe")
                .args(["install", "-e", "--id", id, "--accept-package-agreements", "--accept-source-agreements", "--silent"])
                .creation_flags(NO_WIN)
                .status()
                .is_ok_and(|s| s.success());
            if !ok {
                failed.push(name);
            }
        }
        let (yt, mpv) = (locate_ytdlp().is_some(), locate_mpv().is_some());
        link.send(Msg::MusicDeps(yt, mpv));
        link.send(Msg::MusicInstalling(false));
        let msg = if yt && mpv {
            "Setup complete! Press Win+Shift+Y or type \"m <song>\" in Alt+Space".into()
        } else {
            format!("Install incomplete ({}) — try winget manually or restart", failed.join(", "))
        };
        link.send(Msg::Say("Music Bridge".into(), msg));
    });
}

pub fn music_play(link: &Link, query: String) {
    let link = link.clone();
    thread("music-play", move || {
        use std::os::windows::process::CommandExt;
        use std::time::Instant;
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        let (Some(yt), Some(mpv)) = (locate_ytdlp(), locate_mpv()) else {
            link.send(Msg::MusicDeps(locate_ytdlp().is_some(), locate_mpv().is_some()));
            link.send(Msg::Say("Music Bridge".into(), "Install yt-dlp & mpv in Settings -> Bar -> Music (or Home panel)".into()));
            return;
        };
        if mpv_ipc("{ \"command\": [\"quit\"] }\n") {
            std::thread::sleep(Duration::from_millis(120));
        }
        // Show instant loading state directly in the Music Pill and Home card.
        link.send(Msg::MusicTrack(Some(os::media::Track {
            app: "SmoothMusic".into(),
            title: format!("Loading: {q}…"),
            artist: "yt-dlp + mpv".into(),
            cover: None,
            playing: false,
            position: 0.0,
            duration: 0.0,
            at: Instant::now(),
            can_next: false,
            can_prev: false,
            can_seek: false,
            sources: 1,
        })));
        let search_arg = if q.starts_with("http://") || q.starts_with("https://") {
            q.clone()
        } else {
            format!("ytsearch1:{q}")
        };
        let meta = std::process::Command::new(&yt)
            .args(["--no-warnings", "--dump-single-json", "--no-playlist", &search_arg])
            .creation_flags(NO_WIN)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok());

        let (title, artist, duration, thumb_url, play_target) = if let Some(v) = &meta {
            let entry = v.get("entries").and_then(|e| e.as_array()).and_then(|a| a.first()).unwrap_or(v);
            let t = entry.get("title").and_then(|x| x.as_str()).unwrap_or(&q).to_string();
            let a = entry
                .get("artist")
                .or_else(|| entry.get("channel"))
                .or_else(|| entry.get("uploader"))
                .and_then(|x| x.as_str())
                .unwrap_or("YouTube")
                .to_string();
            let d = entry.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0);
            let th = entry.get("thumbnail").and_then(|x| x.as_str()).map(str::to_string);
            let url = entry.get("webpage_url").and_then(|x| x.as_str()).map(str::to_string).unwrap_or_else(|| format!("ytdl://{search_arg}"));
            (t, a, d, th, url)
        } else {
            (q.clone(), "yt-dlp + mpv".into(), 0.0, None, format!("ytdl://{search_arg}"))
        };

        let cover = thumb_url
            .and_then(|u| os::web::fetch(&u, 4 << 20, |_| {}).ok())
            .and_then(|b| os::image::decode(&b, 180).ok())
            .map(Arc::new);

        let launched = std::process::Command::new(&mpv)
            .args([
                "--no-video",
                "--really-quiet",
                "--force-window=no",
                "--ytdl=yes",
                &format!("--script-opts=ytdl_hook-ytdl_path={yt}"),
                &format!("--input-ipc-server={MPV_PIPE}"),
                &play_target,
            ])
            .creation_flags(NO_WIN)
            .spawn();

        if launched.is_ok() {
            link.send(Msg::MusicTrack(Some(os::media::Track {
                app: "SmoothMusic".into(),
                title,
                artist,
                cover,
                playing: true,
                position: 0.0,
                duration,
                at: Instant::now(),
                can_next: false,
                can_prev: false,
                can_seek: duration > 0.0,
                sources: 1,
            })));
        } else {
            link.send(Msg::MusicTrack(None));
            link.send(Msg::Say("Music Bridge".into(), "Could not start mpv".into()));
        }
    });
}

pub fn music_seek(secs: f64) {
    thread("music-seek", move || {
        let _ = mpv_ipc(&format!("{{ \"command\": [\"seek\", {secs:.1}, \"absolute\"] }}\n"));
    });
}

pub fn music_stop_quiet() {
    let _ = mpv_ipc("{ \"command\": [\"quit\"] }\n");
}

pub fn music_cmd(link: &Link, cmd: &'static str) {
    let link = link.clone();
    thread("music-cmd", move || {
        let payload = match cmd {
            "pause" => "{ \"command\": [\"cycle\", \"pause\"] }\n",
            "stop" => "{ \"command\": [\"quit\"] }\n",
            _ => return,
        };
        if mpv_ipc(payload) {
            if cmd == "stop" {
                link.send(Msg::MusicTrack(None));
            } else {
                link.send(Msg::MusicPaused);
            }
        } else if cmd == "stop" {
            link.send(Msg::MusicTrack(None));
        }
    });
}

pub fn download_wallpaper(link: &Link, id: String, url: String) {
    let link = link.clone();
    thread("wallhaven-dl", move || {
        let Ok(bytes) = os::web::fetch(&url, 20 << 20, |_| {}) else { return };
        let Some(home) = std::env::var_os("USERPROFILE") else { return };
        let dir = std::path::PathBuf::from(home).join(r"Pictures\Wallpapers");
        let _ = std::fs::create_dir_all(&dir);
        let ext = url.rsplit('.').next().filter(|e| matches!(*e, "jpg" | "jpeg" | "png" | "webp")).unwrap_or("jpg");
        let path = dir.join(format!("wallhaven-{id}.{ext}"));
        if smooth_core::store::write_atomic(&path, &bytes).is_ok() {
            let _ = os::wallpaper::set(&path.to_string_lossy());
            link.send(Msg::Wallpapers(os::wallpaper::choices(60)));
        }
    });
}

static QUERY: AtomicU64 = AtomicU64::new(0);
pub fn files(link: &Link, query: String) {
    let link = link.clone();
    let turn = QUERY.fetch_add(1, SeqCst) + 1;
    thread("files", move || {
        const MAX: usize = 8;
        // Something else may be typed in the meantime.
        let current = || QUERY.load(SeqCst) == turn;
        if let Some(path) = os::files::typed_path(&query) {
            let hits = os::files::at(&path, MAX);
            if current() {
                link.send(Msg::Files(query, hits));
            }
            return;
        }
        // Try voidtools Everything IPC first (instant across all drives, zero extra RAM/bundling).
        if let Some(ev) = os::files::everything(&query, MAX) {
            if !ev.is_empty() && current() {
                link.send(Msg::Files(query, ev));
                return;
            }
        }
        // Fallback: what is in memory first, then what only the index of Windows knows.
        let mut hits = os::files::quick(&query, MAX);
        if !hits.is_empty() && current() {
            link.send(Msg::Files(query.clone(), hits.clone()));
        }
        if hits.len() < MAX && current() {
            for h in os::files::search(&query, MAX).unwrap_or_default() {
                if hits.len() < MAX && !hits.iter().any(|x| x.path.eq_ignore_ascii_case(&h.path)) {
                    hits.push(h);
                }
            }
            if current() {
                link.send(Msg::Files(query.clone(), hits.clone()));
            }
        }
        if hits.len() < MAX && current() {
            let more = os::files::elsewhere(&query, MAX - hits.len());
            if !more.is_empty() && current() {
                hits.extend(more);
                link.send(Msg::Files(query, hits));
            }
        }
    });
}

pub fn weather(link: &Link, t: &Town) {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,weather_code,precipitation_probability&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=7",
        t.lat, t.lon
    );
    let link = link.clone();
    thread("weather", move || link.send(Msg::Weather(os::web::get(&url).ok().and_then(|j| feeds::weather(&j)))));
}
pub fn towns(link: &Link, name: &str) {
    // It knows `zh`, but not `zh-tw`.
    let lang = smooth_core::i18n::language_code().split('-').next().unwrap_or("en");
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=6&language={lang}&name={}", smooth_core::search::encode(name));
    let link = link.clone();
    thread("towns", move || link.send(Msg::Towns(os::web::get(&url).map(|j| feeds::towns(&j)).unwrap_or_default())));
}
/// Calendars from last year to next year; a calendar that cannot be fetched keeps its last copy.
pub fn calendars(link: &Link, urls: Vec<String>) {
    let link = link.clone();
    thread("calendars", move || {
        let today = Date::of(os::util::local_now());
        let dir = data_dir().join("calendars");
        let _ = std::fs::create_dir_all(&dir);
        let mut all = vec![];
        for u in &urls {
            let copy = dir.join(format!("{:016x}.ics", hash(u)));
            let text = match os::web::get(u) {
                Ok(t) if t.contains("BEGIN:VCALENDAR") => {
                    let _ = smooth_core::store::write_atomic(&copy, t.as_bytes());
                    t
                }
                _ => std::fs::read_to_string(&copy).unwrap_or_default(),
            };
            all.extend(ics::events(&text, today.add(-60), today.add(370), &to_local));
        }
        all.sort_by_key(|e| e.start);
        link.send(Msg::Events(all));
    });
}
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn github(link: &Link, user: &str) {
    if user.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return;
    }
    let url = format!("https://github.com/users/{user}/contributions");
    let link = link.clone();
    thread("github", move || {
        if let Ok(t) = os::web::get(&url) {
            link.send(Msg::Github(feeds::contributions(&t)));
        }
    });
}

pub fn agents(link: &Link) {
    let link = link.clone();
    thread("agents", move || {
        let rows = os::agents::root().and_then(|r| os::agents::read(&r));
        link.send(Msg::Agents(rows.map(|r| smooth_core::agents::agents(&r))));
    });
}

/// `screens`: the ones that need a blurred picture, as id, x, y, width, height.
pub fn wallpaper(link: &Link, main: (i32, i32), screens: Vec<(isize, i32, i32, i32, i32)>) {
    // A big picture takes longer than a small one. Only the last one asked for counts.
    static LAST: AtomicU32 = AtomicU32::new(0);
    let mine = LAST.fetch_add(1, SeqCst) + 1;
    let link = link.clone();
    thread("wallpaper", move || {
        let small = os::wallpaper::pixels(&os::wallpaper::current(main.0, main.1), 320, 180);
        let accent = smooth_core::color::accent(&small.rgba());
        let blurred = screens
            .into_iter()
            .map(|(id, x, y, w, h)| {
                let mut p = os::wallpaper::pixels(&os::wallpaper::current(x + w / 2, y + h / 2), (w / 8).max(1) as u32, (h / 8).max(1) as u32);
                p.blur(9);
                (id, p)
            })
            .collect();
        if LAST.load(SeqCst) == mine {
            link.send(Msg::Wallpaper(small, accent, blurred));
        }
    });
}

/// Let the user choose a picture for an app.
pub fn choose_icon(link: &Link, id: String) {
    let link = link.clone();
    thread("icon", move || {
        if let Some(p) = crate::pick::file() {
            link.send(Msg::ChosenIcon(id, p));
        }
    });
}
