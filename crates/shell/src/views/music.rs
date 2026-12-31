//! YouTube Music panel: compact Home with Quick dial and songs, search results, queue, local
//! history, account playlists, the cookie sign-in card, the account sheet, a universal mini-player
//! for YouTube Music or Windows SMTC, and the account avatar.
use crate::state::*;
use crate::ui::*;
use lastwave_core::catalog::{PlaylistInfo, Track};
use lastwave_core::home::HomeItem;
use smooth_core::{rect, Rect};

pub const W: f32 = 488.0;
pub const H: f32 = 448.0;
const PAD: f32 = 14.0;
const ROW: f32 = 54.0;
const SONG_ROW: f32 = 36.0;
const DIAL_COLS: usize = 6;
const DIAL_H: f32 = 74.0;
const DIAL_GAP: f32 = 6.0;
const SECTION_H: f32 = 22.0;
/// Header row of the History and Playlist lists: section title plus the gap under it.
const LIST_HEAD: f32 = 30.0;
const FOOTER_H: f32 = 52.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W, H.min(ctx.h - 24.0))
}

/// One card of the Quick dial grid.
struct Dial {
    title: String,
    image: Option<String>,
    act: Act,
}

/// One song row under the Quick dial grid.
struct SongRow {
    title: String,
    sub: String,
    image: Option<String>,
    uri: String,
    context: String,
    duration_ms: u32,
    queued: bool,
    active: bool,
}

struct HomeData {
    dial: Vec<Dial>,
    songs_title: String,
    songs: Vec<SongRow>,
}

fn dial_act(item: &HomeItem) -> Act {
    if item.is_song() {
        Act::YtPlay(item.context_uri.clone(), Some(item.uri.clone()))
    } else {
        Act::YtPlay(item.context_uri.clone(), None)
    }
}

fn home_data(st: &State) -> HomeData {
    let mut dial = Vec::new();
    if let Some(home) = &st.yt_home {
        let mut shelves: Vec<&lastwave_core::home::Shelf> = home.shelves.iter().filter(|s| s.shortcuts).collect();
        if shelves.is_empty() {
            shelves = home.shelves.iter().filter(|s| !s.songs).collect();
        }
        'outer: for shelf in shelves {
            for item in &shelf.items {
                dial.push(Dial { title: item.title.clone(), image: item.image_url.clone(), act: dial_act(item) });
                if dial.len() >= 12 {
                    break 'outer;
                }
            }
        }
    }
    let queued = |uri: &str| st.yt_queue_uris.iter().any(|u| u == uri) || st.yt_queue.iter().any(|t| t.uri == uri);
    let active = |uri: &str| st.yt_track.as_ref().is_some_and(|t| t.uri == uri);
    let mut songs_title = "Quick picks".to_string();
    let mut songs = Vec::new();
    if !st.yt_recent.is_empty() {
        songs_title = "Recent songs".to_string();
        for t in &st.yt_recent {
            songs.push(SongRow {
                title: t.name.clone(),
                sub: if t.artists.is_empty() { "YouTube Music".to_string() } else { t.artists.join(", ") },
                image: t.image_url.clone(),
                uri: t.uri.clone(),
                context: t.uri.clone(),
                duration_ms: t.duration_ms,
                queued: queued(&t.uri),
                active: active(&t.uri),
            });
        }
    } else if let Some(shelf) = st.yt_home.as_ref().and_then(|h| h.shelves.iter().find(|s| s.songs)) {
        if !shelf.title.trim().is_empty() {
            songs_title = shelf.title.clone();
        }
        for item in shelf.items.iter().take(6) {
            songs.push(SongRow {
                title: item.title.clone(),
                sub: item.subtitle.clone(),
                image: item.image_url.clone(),
                uri: item.uri.clone(),
                context: item.context_uri.clone(),
                duration_ms: 0,
                queued: queued(&item.uri),
                active: active(&item.uri),
            });
        }
    }
    HomeData { dial, songs_title, songs }
}

fn home_height(d: &HomeData) -> f32 {
    let mut h = 0.0;
    if !d.dial.is_empty() {
        let rows = d.dial.len().div_ceil(DIAL_COLS);
        h += SECTION_H + rows as f32 * DIAL_H + rows.saturating_sub(1) as f32 * DIAL_GAP + 10.0;
    }
    if !d.songs.is_empty() {
        h += SECTION_H + d.songs.len() as f32 * SONG_ROW + 4.0;
    }
    h
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);

    // Header: YouTube Music mark, name, refresh, Close YT service and the account avatar.
    let mut head = a.cut_top(30.0);
    let logo = head.cut_left(24.0).center(24.0, 24.0);
    ui.p.fill(logo, 7.0, c.accent);
    ui.sign(g::HEADPHONES, logo.center(14.0, 14.0), 13.0, c.on_accent);
    head.cut_left(8.0);
    let av = head.cut_right(28.0).center(28.0, 28.0);
    // Signed out the avatar opens the cookie paste card; signed in it opens the account sheet.
    let avatar_act = if st.yt_user.is_some() { Act::YtAccountOpen } else { Act::YtCookieOpen };
    ui.spot(av, "YouTube Music account", 14.0, avatar_act);
    match &st.yt_user {
        Some(u) => {
            ui.p.fill(av, 14.0, c.accent.alpha(0.24));
            ui.center(&u.initial(), av, 12.0, 700, c.accent);
        }
        None => {
            ui.p.fill(av, 14.0, c.track);
            ui.sign(g::PERSON, av.center(16.0, 16.0), 13.0, c.dim);
        }
    }
    if !st.yt_close_ask && !st.yt_service_stopped && !st.yt_cookie_open && !st.yt_account_open {
        head.cut_right(4.0);
        ui.icon_button(head.cut_right(26.0).center(24.0, 24.0), g::REFRESH, "Refresh Home", Act::YtRefresh);
        head.cut_right(6.0);
        let close_r = head.cut_right(136.0).center(136.0, 28.0);
        ui.button(close_r, Some(g::POWER), "Close YT service", Kind::Normal, Act::YtServiceAsk);
    }
    head.cut_right(4.0);
    ui.text("YouTube Music", head, 15.0, 600, c.text);
    a.cut_top(8.0);

    // The panel body becomes one of the cards below, so no control underneath stays clickable.
    if st.yt_cookie_open {
        yt_cookie_card(ui, a);
        return;
    }
    if st.yt_close_ask {
        yt_close_confirm(ui, a);
        return;
    }
    if st.yt_service_stopped {
        yt_service_off(ui, a);
        return;
    }
    if st.yt_account_open {
        if let Some(u) = &st.yt_user {
            yt_account_card(ui, a, u);
            return;
        }
    }

    // Search.
    ui.field(a.cut_top(32.0), Field::Music, "Search songs, artists, albums", Some(g::SEARCH), 12.5);
    a.cut_top(8.0);

    // Tabs: Home, Results (once there is a search), Queue, History, Playlist.
    let mut items = vec![("Home".to_string(), st.yt_tab == MusicTab::Home, Act::YtTab(MusicTab::Home))];
    if !st.yt_results.is_empty() || st.yt_searching || st.yt_tab == MusicTab::Results {
        items.push(("Results".to_string(), st.yt_tab == MusicTab::Results, Act::YtTab(MusicTab::Results)));
    }
    items.push((
        if st.yt_queue.is_empty() { "Queue".to_string() } else { format!("Queue  {}", st.yt_queue.len()) },
        st.yt_tab == MusicTab::Queue,
        Act::YtTab(MusicTab::Queue),
    ));
    items.push(("History".to_string(), st.yt_tab == MusicTab::History, Act::YtTab(MusicTab::History)));
    items.push(("Playlist".to_string(), st.yt_tab == MusicTab::Playlist, Act::YtTab(MusicTab::Playlist)));
    ui.segments(a.cut_top(32.0), &items);
    a.cut_top(8.0);

    // Mini-player footer: YouTube Music when it has a track or is loading, otherwise Windows SMTC.
    if st.yt_track.is_some() || st.yt_loading {
        let fr = a.cut_bottom(FOOTER_H);
        a.cut_bottom(8.0);
        yt_now_playing(ui, fr);
    } else if st.track.is_some() {
        let fr = a.cut_bottom(FOOTER_H);
        a.cut_bottom(8.0);
        smtc_now_playing(ui, fr);
    }

    match st.yt_tab {
        MusicTab::Home => {
            let data = home_data(st);
            if !data.dial.is_empty() || !data.songs.is_empty() {
                ui.out.body = Some((a, home_height(&data)));
            } else if st.yt_home_loading {
                ui.empty(a, g::HEADPHONES, "Loading your Home…", "Quick dial picks from YouTube Music");
            } else if st.yt_error.is_some() {
                ui.empty(a, g::HEADPHONES, "Home didn't load", "Check your connection and try again");
                ui.button(rect(a.cx() - 44.0, a.bottom() - 38.0, 88.0, 30.0), None, "Reload", Kind::Normal, Act::YtRefresh);
            } else {
                ui.empty(a, g::HEADPHONES, "Nothing here yet", "Play something to fill your songs");
                ui.button(rect(a.cx() - 44.0, a.bottom() - 38.0, 88.0, 30.0), None, "Reload", Kind::Normal, Act::YtRefresh);
            }
        }
        MusicTab::Results => {
            if st.yt_searching {
                ui.empty(a, g::SEARCH, "Searching…", "Looking up tracks on YouTube Music");
            } else if st.yt_results.is_empty() {
                ui.empty(a, g::HEADPHONES, "Search for a song", "Type a title or artist and press Enter");
            } else {
                ui.out.body = Some((a, st.yt_results.len() as f32 * ROW));
            }
        }
        MusicTab::Queue => {
            if st.yt_queue.is_empty() {
                ui.empty(a, g::HEADPHONES, "Nothing in queue", "Play a song or add tracks to the queue");
            } else {
                ui.out.body = Some((a, st.yt_queue.len() as f32 * ROW));
            }
        }
        MusicTab::History => {
            if st.yt_history.is_empty() {
                ui.empty(a, g::HEADPHONES, "No history yet", "Songs you play show up here");
            } else {
                ui.out.body = Some((a, LIST_HEAD + st.yt_history.len() as f32 * ROW));
            }
        }
        MusicTab::Playlist => {
            if st.yt_user.is_none() {
                ui.empty(a, g::HEADPHONES, "Sign in to see playlists", "Add your YouTube cookie to load your library");
                ui.button(rect(a.cx() - 68.0, a.bottom() - 38.0, 136.0, 30.0), None, "Add cookie", Kind::Primary, Act::YtCookieOpen);
            } else if st.yt_playlists_loading && st.yt_playlists.is_none() {
                ui.empty(a, g::HEADPHONES, "Loading playlists.", "Your YouTube Music library");
            } else if st.yt_playlists_error.is_some() {
                ui.empty(a, g::HEADPHONES, "Playlists didn't load", "Check your connection and try again");
                ui.button(rect(a.cx() - 44.0, a.bottom() - 38.0, 88.0, 30.0), None, "Reload", Kind::Normal, Act::YtRefresh);
            } else if let Some(list) = &st.yt_playlists {
                if list.is_empty() {
                    ui.empty(a, g::HEADPHONES, "No playlists yet", "Playlists you create or save show up here");
                } else {
                    ui.out.body = Some((a, LIST_HEAD + list.len() as f32 * ROW));
                }
            } else {
                // Signed in but nothing was asked for yet: look like loading until the answer comes.
                ui.empty(a, g::HEADPHONES, "Loading playlists.", "Your YouTube Music library");
            }
        }
    }
}

/// Cookie paste card shown in place of the panel body while adding a YouTube sign-in, and the
/// "checking" step while YouTube answers.
fn yt_cookie_card(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let working = matches!(st.yt_auth, Some(YtAuth::Working(_)));
    let w = a.w.min(430.0);
    let h = if working { 164.0 } else { 336.0 };
    let card = rect(a.cx() - w / 2.0, a.cy() - h / 2.0, w, h);
    ui.p.fill(card, 18.0, c.card);
    if working {
        let step = match &st.yt_auth {
            Some(YtAuth::Working(step)) => step.as_str(),
            _ => "",
        };
        let icon = rect(card.cx() - 18.0, card.y + 20.0, 36.0, 36.0);
        ui.p.fill(icon, 18.0, c.accent.alpha(0.20));
        ui.sign(g::HEADPHONES, icon, 17.0, c.accent);
        ui.center("Checking your cookie", rect(card.x + 16.0, card.y + 64.0, card.w - 32.0, 22.0), 15.0, 600, c.text);
        ui.center(step, rect(card.x + 16.0, card.y + 90.0, card.w - 32.0, 18.0), 12.0, 400, c.dim);
        ui.button(rect(card.cx() - 70.0, card.bottom() - 50.0, 140.0, 34.0), None, "Cancel", Kind::Normal, Act::YtAuthCancel);
        return;
    }
    let inner = card.inset(22.0, 18.0);
    let mut y = inner.y;
    ui.text("Add YouTube cookie", rect(inner.x, y, inner.w, 22.0), 15.5, 600, c.text);
    y += 24.0;
    ui.text("Copy the Cookie request header from a signed-in music.youtube.com tab.", rect(inner.x, y, inner.w, 17.0), 11.5, 400, c.dim);
    y += 24.0;
    for step in [
        "1. Open music.youtube.com in your browser and sign in.",
        "2. Press F12, open the Network tab and reload the page.",
        "3. Pick a request to youtubei and copy its Cookie request header.",
        "4. Paste it here and click Apply. It stays on this PC only.",
    ] {
        ui.text(step, rect(inner.x, y, inner.w, 17.0), 11.0, 400, c.text.alpha(0.82));
        y += 18.0;
    }
    y += 8.0;
    ui.field(rect(inner.x, y, inner.w, 34.0), Field::YtCookie, "Paste cookie header here", Some(g::KEY), 12.0);
    y += 40.0;
    let by = card.bottom() - 18.0 - 34.0;
    if let Some(YtAuth::Failed(err)) = &st.yt_auth {
        ui.para(err, rect(inner.x, y, inner.w, (by - 6.0 - y).max(0.0)), 11.0, c.bad);
    }
    ui.button(rect(card.x + 22.0, by, 96.0, 34.0), None, "Cancel", Kind::Normal, Act::YtCookieClose);
    ui.button(rect(card.right() - 22.0 - 108.0, by, 108.0, 34.0), Some(g::CHECK), "Apply", Kind::Primary, Act::YtCookieApply);
}

/// Account sheet shown in place of the panel body after clicking the signed-in avatar.
fn yt_account_card(ui: &mut Ui, a: Rect, u: &crate::music::YtUser) {
    let (st, c) = (ui.st, ui.c);
    let card = rect(a.cx() - 180.0, a.cy() - 157.0, 360.0, 314.0);
    ui.p.fill(card, 18.0, c.card);
    let av = rect(card.cx() - 28.0, card.y + 22.0, 56.0, 56.0);
    ui.p.fill(av, 28.0, c.accent.alpha(0.24));
    ui.center(&u.initial(), av, 22.0, 700, c.accent);
    ui.center(&u.name, rect(card.x + 16.0, card.y + 88.0, card.w - 32.0, 22.0), 16.0, 600, c.text);
    match &st.yt_auth {
        Some(YtAuth::Working(step)) => {
            ui.center(step, rect(card.x + 16.0, card.y + 114.0, card.w - 32.0, 17.0), 12.0, 400, c.dim);
            ui.button(rect(card.cx() - 70.0, card.bottom() - 52.0, 140.0, 34.0), None, "Cancel", Kind::Normal, Act::YtAuthCancel);
            return;
        }
        Some(YtAuth::Failed(err)) => {
            ui.para(err, rect(card.x + 20.0, card.y + 112.0, card.w - 40.0, 26.0), 11.0, c.bad);
        }
        None => {
            ui.center("Signed in to YouTube Music", rect(card.x + 16.0, card.y + 114.0, card.w - 32.0, 17.0), 12.0, 400, c.dim);
        }
    }
    let bx = card.x + 24.0;
    let bw = card.w - 48.0;
    ui.button(rect(bx, card.y + 146.0, bw, 34.0), None, "Replace cookie", Kind::Normal, Act::YtCookieOpen);
    ui.button(rect(bx, card.y + 184.0, bw, 34.0), None, "Sign out", Kind::Normal, Act::YtSignOut);
    ui.button(rect(bx, card.y + 222.0, bw, 34.0), None, "Open settings", Kind::Normal, Act::Open(What::Settings(Page::Bar)));
    ui.button(rect(bx, card.bottom() - 52.0, bw, 34.0), None, "Close", Kind::Normal, Act::YtAccountClose);
}

/// Inline confirmation shown in place of the panel body before the background tools are ended.
fn yt_close_confirm(ui: &mut Ui, a: Rect) {
    let c = ui.c;
    let card = rect(a.cx() - 190.0, a.cy() - 92.0, 380.0, 184.0);
    ui.p.fill(card, 18.0, c.card);
    let icon = rect(card.cx() - 18.0, card.y + 18.0, 36.0, 36.0);
    ui.p.fill(icon, 18.0, c.accent.alpha(0.20));
    ui.sign(g::POWER, icon, 17.0, c.accent);
    ui.center("End YouTube Music service?", rect(card.x + 16.0, card.y + 62.0, card.w - 32.0, 22.0), 15.0, 600, c.text);
    ui.center("This stops playback and closes mpv and yt-dlp", rect(card.x + 16.0, card.y + 90.0, card.w - 32.0, 17.0), 12.0, 400, c.dim);
    ui.center("running in the background. Your saved sign-in stays.", rect(card.x + 16.0, card.y + 108.0, card.w - 32.0, 17.0), 12.0, 400, c.dim);
    let by = card.bottom() - 50.0;
    ui.button(rect(card.x + 28.0, by, 140.0, 34.0), None, "Cancel", Kind::Normal, Act::YtServiceCancel);
    ui.button(rect(card.right() - 200.0, by, 172.0, 34.0), Some(g::POWER), "End service", Kind::Primary, Act::YtServiceEnd);
}

/// Shown after "Close YT service": the background tools stay stopped until the user starts again.
fn yt_service_off(ui: &mut Ui, a: Rect) {
    let c = ui.c;
    let icon = rect(a.cx() - 20.0, a.cy() - 82.0, 40.0, 40.0);
    ui.p.fill(icon, 20.0, c.track);
    ui.sign(g::POWER, icon, 18.0, c.dim);
    ui.center("YouTube Music service is closed", rect(a.x, a.cy() - 30.0, a.w, 22.0), 14.0, 600, c.text);
    ui.center("mpv and yt-dlp are not running in the background", rect(a.x, a.cy() - 6.0, a.w, 18.0), 12.0, 400, c.dim);
    ui.button(rect(a.cx() - 76.0, a.cy() + 34.0, 152.0, 34.0), Some(g::PLAY), "Start service", Kind::Primary, Act::YtStartService);
}

/// Compact YouTube Music footer: cover, title and artist, previous/play/next, Queue chip and a
/// thin progress line along the bottom.
fn yt_now_playing(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let tint = st.yt_cover.as_ref().and_then(|k| k.2).unwrap_or(c.accent);
    ui.p.fill_gradient(r, 14.0, &[(0.0, tint.alpha(0.24)), (1.0, tint.alpha(0.06))], true);
    let mut a = r.inset(9.0, 6.0);
    let cover = a.cut_left(38.0).center(38.0, 38.0);
    match &st.yt_cover {
        Some((_, bmp, _)) => ui.p.image(bmp, cover, 9.0, 1.0),
        None => {
            ui.p.fill(cover, 9.0, c.track);
            ui.sign(g::HEADPHONES, cover.center(18.0, 18.0), 15.0, c.dim);
        }
    }
    a.cut_left(10.0);

    let cy = a.cy();
    let next_r = rect(a.right() - 24.0, cy - 12.0, 24.0, 24.0);
    let play_r = rect(next_r.x - 30.0, cy - 13.0, 26.0, 26.0);
    let prev_r = rect(play_r.x - 28.0, cy - 12.0, 24.0, 24.0);
    let queue_r = rect(prev_r.x - 50.0, cy - 11.0, 44.0, 22.0);
    ui.icon_button(next_r, g::NEXT, "Next", Act::YtNext);
    let pp = if st.yt_playing { g::PAUSE } else { g::PLAY };
    let pp_label = if st.yt_playing { "Pause" } else { "Play" };
    ui.icon_button(play_r, pp, pp_label, Act::YtToggle);
    ui.icon_button(prev_r, g::PREV, "Previous", Act::LyricsPrev);
    ui.button(
        queue_r,
        None,
        "Queue",
        if st.yt_tab == MusicTab::Queue { Kind::Primary } else { Kind::Normal },
        Act::YtTab(MusicTab::Queue),
    );

    let text_r = rect(a.x, a.y, (queue_r.x - 8.0 - a.x).max(20.0), a.h);
    let (title, artist) = match &st.yt_track {
        Some(t) => (
            if st.yt_loading { format!("Loading: {}", t.name) } else { t.name.clone() },
            if t.artists.is_empty() { "YouTube Music".to_string() } else { t.artists.join(", ") },
        ),
        None => ("Loading…".to_string(), "YouTube Music".to_string()),
    };
    ui.text(&title, rect(text_r.x, text_r.y, text_r.w, 17.0), 12.5, 600, c.text);
    ui.text(&artist, rect(text_r.x, text_r.y + 17.0, text_r.w, 14.0), 10.5, 400, c.dim);
    let bar = rect(text_r.x, text_r.bottom() - 3.0, text_r.w, 3.0);
    ui.p.fill(bar, 1.5, c.text.alpha(0.10));
    let (dur, now) = (st.yt_duration_ms, st.yt_now_ms());
    if dur > 0 {
        let v = (now as f32 / dur as f32).clamp(0.0, 1.0);
        if v > 0.0 {
            ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(3.0).min(bar.w), bar.h), 1.5, tint);
        }
    }
}

/// Compact Windows media footer for whatever else is playing (browser, Spotify, SmoothMusic).
fn smtc_now_playing(ui: &mut Ui, r: Rect) {
    use smooth_platform::media::Cmd;
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = st.cover.as_ref().and_then(|k| k.2).unwrap_or(c.accent);
    ui.p.fill_gradient(r, 14.0, &[(0.0, tint.alpha(0.24)), (1.0, tint.alpha(0.06))], true);
    let mut a = r.inset(9.0, 6.0);
    let cover = a.cut_left(38.0).center(38.0, 38.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 9.0, 1.0),
        None => {
            ui.p.fill(cover, 9.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(22.0, 22.0));
        }
    }
    ui.spot(cover, "Open the player", 9.0, Act::OpenPlayer);
    a.cut_left(10.0);

    let cy = a.cy();
    let mut right = a.right();
    if t.can_next {
        let nr = rect(right - 24.0, cy - 12.0, 24.0, 24.0);
        ui.icon_button(nr, g::NEXT, "Next", Act::Media(Cmd::Next));
        right = nr.x - 4.0;
    }
    let pr = rect(right - 26.0, cy - 13.0, 26.0, 26.0);
    let pp = if t.playing { g::PAUSE } else { g::PLAY };
    let pp_label = if t.playing { "Pause" } else { "Play" };
    ui.icon_button(pr, pp, pp_label, Act::Media(Cmd::Toggle));
    right = pr.x - 4.0;
    if t.can_prev {
        let vr = rect(right - 24.0, cy - 12.0, 24.0, 24.0);
        ui.icon_button(vr, g::PREV, "Previous", Act::Media(Cmd::Prev));
        right = vr.x - 4.0;
    }

    let text_r = rect(a.x, a.y, (right - a.x).max(20.0), a.h);
    let artist = if t.artist.is_empty() { "Unknown artist" } else { &t.artist };
    ui.spot(rect(text_r.x - 2.0, r.y + 4.0, text_r.w + 4.0, r.h - 8.0), "Open the player", 10.0, Act::OpenPlayer);
    ui.text(&t.title, rect(text_r.x, text_r.y, text_r.w, 17.0), 12.5, 600, c.text);
    ui.text(artist, rect(text_r.x, text_r.y + 17.0, text_r.w, 14.0), 10.5, 400, c.dim);
    let now = t.now();
    if t.duration > 0.0 {
        let bar = rect(text_r.x, text_r.bottom() - 3.0, text_r.w, 3.0);
        ui.p.fill(bar, 1.5, c.text.alpha(0.10));
        let v = (now / t.duration).clamp(0.0, 1.0) as f32;
        if v > 0.0 {
            ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(3.0).min(bar.w), bar.h), 1.5, tint);
        }
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if st.yt_cookie_open || st.yt_close_ask || st.yt_service_stopped || st.yt_account_open {
        return;
    }
    match st.yt_tab {
        MusicTab::Home => {
            let data = home_data(st);
            if !data.dial.is_empty() {
                let head = a.cut_top(SECTION_H);
                ui.text("Quick dial", rect(head.x + 2.0, head.y, head.w, head.h), 12.0, 600, c.dim);
                let rows = data.dial.len().div_ceil(DIAL_COLS);
                let cw = ((a.w - DIAL_GAP * (DIAL_COLS as f32 - 1.0)) / DIAL_COLS as f32).max(1.0);
                for row in 0..rows {
                    let row_r = a.cut_top(DIAL_H);
                    for col in 0..DIAL_COLS {
                        let Some(d) = data.dial.get(row * DIAL_COLS + col) else { continue };
                        let cell = rect(row_r.x + col as f32 * (cw + DIAL_GAP), row_r.y, cw, DIAL_H);
                        dial_card(ui, cell, d);
                    }
                    if row + 1 < rows {
                        a.cut_top(DIAL_GAP);
                    }
                }
                a.cut_top(10.0);
            }
            if !data.songs.is_empty() {
                let head = a.cut_top(SECTION_H);
                ui.text(&data.songs_title, rect(head.x + 2.0, head.y, head.w, head.h), 12.0, 600, c.dim);
                for s in &data.songs {
                    let r = a.cut_top(SONG_ROW);
                    song_row(ui, r, s);
                }
                a.cut_top(4.0);
            }
        }
        MusicTab::Results => {
            for t in &st.yt_results {
                let r = a.cut_top(ROW);
                track_row(ui, r, t, true);
            }
        }
        MusicTab::Queue => {
            for t in &st.yt_queue {
                let r = a.cut_top(ROW);
                track_row(ui, r, t, false);
            }
        }
        MusicTab::History => {
            if st.yt_history.is_empty() {
                return;
            }
            let head = a.cut_top(SECTION_H);
            ui.text("Recently played", rect(head.x + 2.0, head.y, head.w - 70.0, head.h), 12.0, 600, c.dim);
            ui.button(rect(head.right() - 62.0, head.y + 1.0, 62.0, 22.0), None, "Clear", Kind::Normal, Act::YtHistoryClear);
            a.cut_top(8.0);
            for h in &st.yt_history {
                let r = a.cut_top(ROW);
                history_row(ui, r, h);
            }
        }
        MusicTab::Playlist => {
            let Some(list) = &st.yt_playlists else { return };
            if list.is_empty() || st.yt_user.is_none() {
                return;
            }
            let head = a.cut_top(SECTION_H);
            ui.text("Your playlists", rect(head.x + 2.0, head.y, head.w, head.h), 12.0, 600, c.dim);
            a.cut_top(8.0);
            for p in list {
                let r = a.cut_top(ROW);
                playlist_row(ui, r, p);
            }
        }
    }
}

/// One Quick dial card: 42 px cover, title underneath, the whole card plays.
fn dial_card(ui: &mut Ui, cell: Rect, d: &Dial) {
    let (st, c) = (ui.st, ui.c);
    ui.spot(cell, &d.title, 12.0, d.act.clone()).detail = d.title.clone();
    ui.p.fill(cell, 12.0, c.text.alpha(0.05));
    let img = rect(cell.x + (cell.w - 42.0) * 0.5, cell.y + 7.0, 42.0, 42.0);
    if let Some(url) = d.image.as_deref().and_then(|u| st.icon(&format!("yt:{u}"))) {
        ui.p.image(&url, img, 12.0, 1.0);
    } else {
        ui.p.fill(img, 12.0, c.track);
        ui.sign(g::HEADPHONES, img.center(18.0, 18.0), 15.0, c.dim);
    }
    ui.center(&d.title, rect(cell.x + 4.0, cell.y + 53.0, cell.w - 8.0, 15.0), 10.5, 500, c.text);
}

/// One song of the Recent songs / Quick picks list: 27 px cover, title and artist, duration,
/// add-to-queue `+` (or a check once it is in the queue).
fn song_row(ui: &mut Ui, r: Rect, s: &SongRow) {
    let (st, c) = (ui.st, ui.c);
    let mut inner = r.inset(2.0, 3.0);
    let qb = inner.cut_right(28.0);
    let add_r = rect(qb.x, inner.cy() - 12.0, 24.0, 24.0);
    if s.queued {
        ui.p.fill(add_r, 12.0, c.accent.alpha(0.16));
        ui.sign(g::CHECK, add_r, 12.0, c.accent);
        ui.spot(add_r, "In queue", 12.0, Act::None);
    } else {
        ui.icon_button(add_r, g::ADD, "Add to queue", Act::YtQueue(s.uri.clone()));
    }
    if s.duration_ms > 0 {
        let dur = fmt_ms(s.duration_ms);
        let dw = ui.p.measure(&dur, 11.0, 400) + 4.0;
        ui.right(&dur, inner.cut_right(dw), 11.0, 400, c.dim);
    }
    let click = Act::YtPlay(s.context.clone(), Some(s.uri.clone()));
    ui.spot(rect(r.x, r.y, inner.right() - r.x, r.h), &s.title, 8.0, click);
    let thumb = inner.cut_left(27.0).center(27.0, 27.0);
    if let Some(bmp) = s.image.as_deref().and_then(|u| st.icon(&format!("yt:{u}"))) {
        ui.p.image(&bmp, thumb, 7.0, 1.0);
    } else {
        ui.p.fill(thumb, 7.0, c.track);
        ui.sign(g::HEADPHONES, thumb.center(13.0, 13.0), 11.0, c.dim);
    }
    inner.cut_left(9.0);
    let col = if s.active { c.accent } else { c.text };
    ui.text(&s.title, rect(inner.x, inner.y + 1.0, inner.w, 16.0), 12.5, 500, col);
    ui.text(&s.sub, rect(inner.x, inner.y + 16.0, inner.w, 14.0), 10.5, 400, c.dim);
}

fn track_row(ui: &mut Ui, r: Rect, t: &Track, is_search: bool) {
    let (st, c) = (ui.st, ui.c);
    let mut inner = r.inset(6.0, 4.0);

    if is_search {
        let qb = inner.cut_right(28.0);
        ui.icon_button(rect(qb.x, inner.cy() - 13.0, 26.0, 26.0), g::ADD, "Add to queue", Act::YtQueue(t.uri.clone()));
        inner.cut_right(4.0);
    }
    let dur = fmt_ms(t.duration_ms);
    let dw = ui.p.measure(&dur, 11.5, 400) + 6.0;
    ui.right(&dur, inner.cut_right(dw), 11.5, 400, c.dim);
    inner.cut_right(6.0);

    let click_act = if is_search {
        Act::YtPlay(t.uri.clone(), Some(t.uri.clone()))
    } else {
        Act::YtSkipTo(t.uri.clone())
    };
    ui.spot(rect(r.x, r.y, inner.right() - r.x, r.h), &t.name, 10.0, click_act);

    let thumb = inner.cut_left(40.0).center(38.0, 38.0);
    if let Some(bmp) = t.image_url.as_deref().and_then(|u| st.icon(&format!("yt:{u}"))) {
        ui.p.image(&bmp, thumb, 8.0, 1.0);
    } else {
        ui.p.fill(thumb, 8.0, c.track);
        ui.sign(g::HEADPHONES, thumb.center(18.0, 18.0), 15.0, c.dim);
    }
    inner.cut_left(10.0);

    let active = st.yt_track.as_ref().is_some_and(|cur| cur.uri == t.uri);
    let title_col = if active { c.accent } else { c.text };
    let artist = if t.artists.is_empty() { "YouTube Music".to_string() } else { t.artists.join(", ") };
    ui.text(&t.name, rect(inner.x, inner.y + 4.0, inner.w, 20.0), 13.0, 600, title_col);
    ui.text(&artist, rect(inner.x, inner.y + 24.0, inner.w, 16.0), 11.5, 400, c.dim);
}

/// One song of the History tab: 38 px cover, title and artist, duration and add-to-queue `+`.
fn history_row(ui: &mut Ui, r: Rect, h: &YtHistoryEntry) {
    let (st, c) = (ui.st, ui.c);
    let mut inner = r.inset(2.0, 3.0);
    let active = st.yt_track.as_ref().is_some_and(|t| t.uri == h.uri);
    let queued = st.yt_queue_uris.iter().any(|u| u == &h.uri) || st.yt_queue.iter().any(|t| t.uri == h.uri);
    let qb = inner.cut_right(28.0);
    let add_r = rect(qb.x, inner.cy() - 12.0, 24.0, 24.0);
    if queued {
        ui.p.fill(add_r, 12.0, c.accent.alpha(0.16));
        ui.sign(g::CHECK, add_r, 12.0, c.accent);
        ui.spot(add_r, "In queue", 12.0, Act::None);
    } else {
        ui.icon_button(add_r, g::ADD, "Add to queue", Act::YtQueue(h.uri.clone()));
    }
    if h.duration_ms > 0 {
        let dur = fmt_ms(h.duration_ms);
        let dw = ui.p.measure(&dur, 11.0, 400) + 4.0;
        ui.right(&dur, inner.cut_right(dw), 11.0, 400, c.dim);
    }
    ui.spot(rect(r.x, r.y, inner.right() - r.x, r.h), &h.title, 8.0, Act::YtPlay(h.uri.clone(), Some(h.uri.clone())));
    let thumb = inner.cut_left(38.0).center(38.0, 38.0);
    if let Some(bmp) = h.image.as_deref().and_then(|u| st.icon(&format!("yt:{u}"))) {
        ui.p.image(&bmp, thumb, 8.0, 1.0);
    } else {
        ui.p.fill(thumb, 8.0, c.track);
        ui.sign(g::HEADPHONES, thumb.center(18.0, 18.0), 15.0, c.dim);
    }
    inner.cut_left(10.0);
    let col = if active { c.accent } else { c.text };
    let artist = if h.artist.is_empty() { "YouTube Music" } else { h.artist.as_str() };
    ui.text(&h.title, rect(inner.x, inner.y + 3.0, inner.w, 19.0), 13.0, 600, col);
    ui.text(artist, rect(inner.x, inner.y + 22.0, inner.w, 16.0), 11.5, 400, c.dim);
}

/// One playlist of the signed-in account's library: 38 px cover, name, owner and song count.
fn playlist_row(ui: &mut Ui, r: Rect, p: &PlaylistInfo) {
    let (st, c) = (ui.st, ui.c);
    let mut inner = r.inset(6.0, 4.0);
    ui.spot(rect(r.x, r.y, r.w, r.h), &p.name, 10.0, Act::YtPlay(p.uri.clone(), None));
    let thumb = inner.cut_left(38.0).center(38.0, 38.0);
    if let Some(bmp) = p.image_url.as_deref().and_then(|u| st.icon(&format!("yt:{u}"))) {
        ui.p.image(&bmp, thumb, 8.0, 1.0);
    } else {
        ui.p.fill(thumb, 8.0, c.track);
        ui.sign(g::HEADPHONES, thumb.center(18.0, 18.0), 15.0, c.dim);
    }
    inner.cut_left(10.0);
    let sub = match (p.owner_name.trim().is_empty(), p.total) {
        (false, Some(n)) => format!("{}  •  {} songs", p.owner_name, n),
        (false, None) => p.owner_name.clone(),
        (true, Some(n)) => format!("{n} songs"),
        (true, None) => "Playlist".to_string(),
    };
    ui.text(&p.name, rect(inner.x, inner.y + 3.0, inner.w, 19.0), 13.0, 600, c.text);
    ui.text(&sub, rect(inner.x, inner.y + 22.0, inner.w, 16.0), 11.5, 400, c.dim);
}

fn fmt_ms(ms: u32) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}
