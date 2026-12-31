//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search};

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char, &str)] = &[
    ("Display", "ms-settings:display", g::SCREEN, "resolution|brightness|scale|monitor|hdr|refresh rate"),
    ("Sound", "ms-settings:sound", g::SPEAKER, "audio|volume|microphone|output|input|mixer"),
    ("Notifications", "ms-settings:notifications", g::BELL, "notification|alerts|banners|do not disturb|dnd"),
    ("Focus", "ms-settings:quiethours", g::MOON, "focus assist|quiet hours|do not disturb"),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH, "pair|headphones|earbuds"),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4], "wireless|wifi|hotspot"),
    ("Network and internet", "ms-settings:network", g::NETWORK, "internet|adapter|data usage"),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE, "background|desktop background"),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH, "colors|accent|dark mode|light mode|transparency"),
    ("Start", "ms-settings:personalization-start", g::APPS, "start settings"),
    ("Taskbar", "ms-settings:taskbar", g::APPS, "taskbar settings"),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS, "apps and features|uninstall|programs"),
    ("Default apps", "ms-settings:defaultapps", g::APPS, "file association|browser"),
    ("Startup apps", "ms-settings:startupapps", g::APPS, "startup|boot"),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART, "update|check for updates"),
    ("Power and sleep", "ms-settings:powersleep", g::POWER, "battery|power mode|energy saver|sleep|screen timeout"),
    ("Storage", "ms-settings:storagesense", g::DISK, "disk space|cleanup|storage sense"),
    ("Clipboard", "ms-settings:clipboard", g::PASTE, "clipboard history"),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS, "pointer|cursor|scroll"),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD, "typing"),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE, "locale|country|keyboard layout"),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK, "timezone|time zone|clock"),
    ("Printers and scanners", "ms-settings:printers", g::FILE, "print|scanner"),
    ("Accounts", "ms-settings:yourinfo", g::PERSON, "user|sign in|profile|your info"),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD, "permissions"),
    ("Windows Security", "windowsdefender:", g::SHIELD, "defender|antivirus|virus|firewall"),
    ("Night light", "ms-settings:nightlight", g::NIGHT, "blue light|warm screen"),
    ("Accessibility", "ms-settings:easeofaccess-display", g::INFO, "ease of access|magnifier|narrator|high contrast"),
    ("About this PC", "ms-settings:about", g::INFO, "system info|specs|ram|cpu|device name"),
];

/// Additional Windows 11 Settings pages (English names, no locale table entry required).
const EXTRA_PAGES: &[(&str, &str, char, &str)] = &[
    ("Ethernet", "ms-settings:network-ethernet", g::ETHERNET, "lan|wired"),
    ("VPN", "ms-settings:network-vpn", g::SHIELD, "virtual private network"),
    ("Proxy", "ms-settings:network-proxy", g::GLOBE, "proxy settings"),
    ("Themes", "ms-settings:themes", g::BRUSH, "theme"),
    ("Lock screen", "ms-settings:lockscreen", g::LOCK, "lockscreen"),
    ("Fonts", "ms-settings:fonts", g::TEXT, "typeface"),
    ("Optional features", "ms-settings:optionalfeatures", g::APPS, "features"),
    ("Recovery", "ms-settings:recovery", g::RESTART, "reset this pc|advanced startup"),
    ("Activation", "ms-settings:activation", g::KEY, "product key|license"),
    ("Battery saver", "ms-settings:batterysaver", g::BATTERY[5], "battery|energy"),
    ("Multitasking", "ms-settings:multitasking", g::WINDOW, "snap windows|alt tab|virtual desktops"),
    ("Touchpad", "ms-settings:devices-touchpad", g::SETTINGS, "trackpad|gestures"),
    ("Microphone privacy", "ms-settings:privacy-microphone", g::MIC, "mic permission"),
    ("Camera privacy", "ms-settings:privacy-webcam", g::CAMERA, "webcam permission"),
    ("Location", "ms-settings:privacy-location", g::GLOBE, "gps|location permission"),
    ("Game Mode", "ms-settings:gaming-gamemode", g::APPS, "gaming"),
    ("For developers", "ms-settings:developers", g::TOOLS, "developer mode|sudo"),
];

pub fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = st.start_pins().contains(id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 700);
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
    h
}

/// Everything that can be answered at once. Files arrive later, from `file_hit`.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return vec![];
    }
    let mut v = vec![];
    if let Some(p) = smooth_platform::files::typed_path(q) {
        // Until the disk has answered, so that Enter opens it at once and does not ask the web.
        let at = std::path::Path::new(&p);
        let (name, dir) = (at.file_name().unwrap_or(at.as_os_str()).to_string_lossy(), at.parent().map(|d| d.to_string_lossy()).unwrap_or_default());
        return vec![hit(&name, &dir, IconRef::Glyph(g::FILE), tr("File"), Act::Url(p.clone()), 58)];
    }
    // Music widget shortcuts (`music`/`>music` open widget; `m <song>`/`>m <song>` open with search results, never auto-play).
    let mq = q.strip_prefix('>').map(str::trim).unwrap_or(q);
    if mq.eq_ignore_ascii_case("music") {
        return vec![hit("Music", "YouTube Music", IconRef::Glyph(g::HEADPHONES), tr("Command"), Act::Open(What::Music), 995)];
    }
    if let Some(song) = mq.strip_prefix("m ").or_else(|| mq.strip_prefix("M ")).map(str::trim).filter(|s| !s.is_empty()) {
        return vec![hit(&format!("Search: {song}"), "YouTube Music", IconRef::Glyph(g::HEADPHONES), tr("Command"), Act::YtOpenSearch(song.to_string()), 995)];
    }
    // Drive letters (`d:`) and common user folders (`downloads`, `desktop`, ...).
    if let Some((label, path)) = smooth_platform::files::drive_or_folder(q) {
        let icon = if path.len() <= 3 { g::DISK } else { g::FOLDER };
        let mut h = hit(&label, &path, IconRef::Glyph(icon), tr("Folder"), Act::Url(path.clone()), 995);
        h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(path))];
        v.push(h);
        return v;
    }
    // Explicit web prefix (`? query`).
    if let Some(web_q) = q.strip_prefix('?').map(str::trim).filter(|s| !s.is_empty()) {
        let e = st.cfg.search.engine;
        return vec![hit(web_q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(web_q)), 1000)];
    }
    // Quick wallpaper panel shortcut (`wp` / `>wp` -> Local + Wallhaven panel, even without bar island).
    if q.eq_ignore_ascii_case("wp") || q.eq_ignore_ascii_case(">wp") {
        return vec![hit(&tr("Wallpaper"), "Local & Wallhaven", IconRef::Glyph(g::PICTURE), tr("Command"), Act::Open(What::Widget(smooth_core::config::Island::Wallpaper)), 995)];
    }
    let commands: [(&'static str, char, Act); 18] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Music", g::HEADPHONES, Act::Open(What::Music)),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("OCR (Copy text)", g::PICTURE, Act::Ocr),
        ("Clean temp files", g::DELETE, Act::CleanTemp),
        ("Pause music", g::SPEAKER, Act::MusicCmd("pause")),
        ("Stop music", g::SPEAKER, Act::MusicCmd("stop")),
        ("Wallpaper", g::PICTURE, Act::Url("ms-settings:personalization-background".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    // Raycast/PowerToys-style command mode (`>` or `>lock`, `>clean`, `>ocr`).
    if let Some(cmd_q) = q.strip_prefix('>').map(str::trim) {
        for (name, glyph, act) in commands {
            if name == "Weather" && st.weather.is_none() {
                continue;
            }
            if cmd_q.is_empty() {
                v.push(hit(name, smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, 500));
            } else if let Some(s) = search::score(cmd_q, tr(name)).max(search::score(cmd_q, name)) {
                v.push(hit(name, smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s));
            }
        }
        sort(&mut v);
        return v;
    }
    if let Some(x) = calc::eval(q, smooth_platform::util::decimal_comma()) {
        let s = calc::show(x);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() {
            continue;
        }
        let label = if smooth_core::i18n::known(name) { tr(name) } else { name };
        if let Some(s) = search::score(q, label).max(search::score(q, name)) {
            v.push(hit(label, smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    let mut page_hits = vec![];
    for (name, url, glyph, also) in PAGES.iter().chain(EXTRA_PAGES) {
        let label = if smooth_core::i18n::known(name) { tr(name) } else { name };
        let best = [label, name]
            .into_iter()
            .filter_map(|t| search::score(q, t))
            .chain(also.split('|').filter(|a| !a.is_empty()).filter_map(|a| search::score(q, a).map(|s| s - 10)))
            .max();
        if let Some(s) = best {
            page_hits.push(hit(label, tr("Windows settings"), IconRef::Glyph(*glyph), tr("Settings"), Act::Url(url.to_string()), s - 45));
        }
    }
    sort(&mut page_hits);
    page_hits.truncate(3);
    v.extend(page_hits);
    v.extend(crate::tools::hits(st, q));
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    if let Some(u) = search::as_url(q) {
        v.push(hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940));
    }
    // Keep search clean: only fall back to web search when nothing local matched.
    if v.is_empty() {
        let e = st.cfg.search.engine;
        v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
    }
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    // Files come in the order of how well they answer, which stays.
    let len = |h: &Hit| if matches!(h.icon, IconRef::File(_)) { 0 } else { h.title.len() };
    v.sort_by(|a, b| b.score.cmp(&a.score).then(len(a).cmp(&len(b))));
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    if !v.is_empty() {
        v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
        sort(&mut v);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(smooth_core::start::StartPins::from_bar(&["notepad".into()]));
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    // Only whole translation calls count: `push_str("&q=")` also ends in the call prefix.
                    let mut rest = s.as_str();
                    while let Some(at) = rest.find("tr(\"") {
                        let whole = !rest[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
                        let after = &rest[at + 4..];
                        if whole {
                            if let Some(end) = after.find("\")") {
                                out.push(after[..end].to_string());
                            }
                        }
                        rest = after;
                    }
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        all.extend(crate::tools::TOOLS[..crate::tools::IN_MENU].iter().map(|t| t.name.to_string()));
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn a_path_is_not_for_the_web() {
        let path = r"C:\Some where\Green Meadow - promo.mp4";
        let v = results(&state(), path);
        assert!(v.len() == 1 && v[0].title == "Green Meadow - promo.mp4" && matches!(&v[0].act, Act::Url(u) if u == path));
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
    #[test]
    fn music_commands_open_widget_without_autoplay() {
        let st = state();
        for q in ["music", ">music"] {
            let v = results(&st, q);
            assert!(!v.is_empty() && matches!(v[0].act, Act::Open(What::Music)), "query={q}");
        }
        for q in ["m lofi", ">m lofi"] {
            let v = results(&st, q);
            assert!(!v.is_empty() && matches!(&v[0].act, Act::YtOpenSearch(s) if s == "lofi"), "query={q}");
        }
    }
}
