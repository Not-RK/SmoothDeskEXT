//! Synced lyrics: the line that flows on the music island and the sheet that opens above it.
//!
//! The same timestamps the Music Hub already uses: YouTube Music's own `yt_lyrics` when it plays,
//! otherwise the lines `jobs::lyrics` fetched for whatever Windows is playing through SMTC.
use crate::jobs::LyricLine as PlainLine;
use crate::state::*;
use crate::ui::*;
use lastwave_core::lyrics::Lyrics as YtLyrics;
use smooth_compose::{Align, Bitmap};
use smooth_core::color::Color;
use smooth_core::{rect, Rect};
use std::rc::Rc;

/// The lyric sheet, about as wide as the music island at its widest.
pub const W: f32 = 396.0;
/// With a header, the mini-player and its seek bar, five lines around the one being sung, and a footer.
pub const H: f32 = 322.0;
const H_MIN: f32 = 220.0;

pub fn size(_st: &State, ctx: Ctx) -> (f32, f32) {
    (W, H.min(ctx.h - 120.0).max(H_MIN))
}

/// The lyric lines of what is playing, whichever player they come from.
#[derive(Clone, Copy)]
pub enum Lines<'a> {
    Yt(&'a YtLyrics),
    Smtc(&'a [PlainLine]),
}

impl<'a> Lines<'a> {
    /// Whether the lines carry real timestamps that a karaoke fill can follow.
    pub fn synced(&self) -> bool {
        match self {
            Lines::Yt(l) => l.synced && !l.lines.is_empty(),
            Lines::Smtc(l) => l.first().is_some_and(|f| f.time >= 0.0),
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Lines::Yt(l) => l.lines.len(),
            Lines::Smtc(l) => l.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// When line `i` starts, in seconds. Zero for lines without timing.
    pub fn start(&self, i: usize) -> f64 {
        match self {
            Lines::Yt(l) => l.lines.get(i).map_or(0.0, |x| x.start_ms as f64 / 1000.0),
            Lines::Smtc(l) => l.get(i).map_or(0.0, |x| x.time.max(0.0)),
        }
    }
    pub fn text(&self, i: usize) -> Option<&'a str> {
        match self {
            Lines::Yt(l) => l.lines.get(i).map(|x| x.text.as_str()),
            Lines::Smtc(l) => l.get(i).map(|x| x.text.as_str()),
        }
    }
    /// The last line that has begun at `now` seconds; `None` before the first or without timing.
    pub fn index_at(&self, now: f64) -> Option<usize> {
        if !self.synced() {
            return None;
        }
        (0..self.len()).rev().find(|&i| self.start(i) <= now)
    }
    /// How far the sung part of line `i` has got at `now` seconds: 0 at its start, 1 when the
    /// next line begins (or the track ends, or six seconds after its own start for the last one).
    pub fn progress(&self, i: usize, now: f64, duration: f64) -> f32 {
        if !self.synced() {
            return 0.0;
        }
        let a = self.start(i);
        let b = if i + 1 < self.len() {
            self.start(i + 1)
        } else if duration > a + 0.3 {
            duration
        } else {
            a + 6.0
        };
        let span = (b - a).max(0.35);
        ((now - a) / span).clamp(0.0, 1.0) as f32
    }
}

/// What is playing right now, with the lyrics that belong to it.
pub struct Now<'a> {
    pub lines: Lines<'a>,
    /// Seconds into the track.
    pub now: f64,
    /// Length of the track in seconds, or zero when unknown.
    pub duration: f64,
}

/// One line being sung, ready to be drawn as a karaoke fill.
pub struct NowLine<'a> {
    pub text: &'a str,
    pub progress: f32,
}

impl<'a> Now<'a> {
    pub fn progress(&self, i: usize) -> f32 {
        self.lines.progress(i, self.now, self.duration)
    }
    /// The synced line that is being sung, and how far through it is.
    pub fn current(&self) -> Option<NowLine<'a>> {
        let i = self.lines.index_at(self.now)?;
        let text = self.lines.text(i)?;
        // An empty line is an instrumental break: nothing to fill, the title stays on the pill.
        if text.trim().is_empty() {
            return None;
        }
        Some(NowLine { text, progress: self.progress(i) })
    }
}

/// The lyrics that go with whatever the music island is showing.
pub fn now(st: &State) -> Option<Now<'_>> {
    if let Some(t) = &st.yt_track {
        let l = st.yt_lyrics.as_ref().filter(|_| st.yt_lyrics_uri == t.uri)?;
        return Some(Now { lines: Lines::Yt(l), now: st.yt_now_ms() as f64 / 1000.0, duration: st.yt_duration_ms as f64 / 1000.0 });
    }
    let t = st.track.as_ref()?;
    if st.lyrics.is_empty() {
        return None;
    }
    Some(Now { lines: Lines::Smtc(&st.lyrics), now: t.now(), duration: t.duration })
}

/// Whether the current track's lyrics are still being looked up.
fn pending(st: &State) -> bool {
    if st.yt_track.is_some() {
        return st.yt_lyrics_pending;
    }
    st.track.is_some() && st.lyrics_pending
}

/// Whether what is playing has timed lines, on the pill or in a panel.
pub fn synced(st: &State) -> bool {
    now(st).is_some_and(|n| n.lines.synced())
}

/// Where text of this size stands in a row of `r`: vertically centred, near enough.
fn in_row(ui: &Ui, text: &str, r: Rect, size: f32, weight: u16) -> Rect {
    let (_, h) = ui.p.shared().measure(text, size, weight, None);
    rect(r.x, r.y + ((r.h - h) * 0.5).max(0.0), r.w, h.min(r.h).max(size * 1.2))
}

/// A line of text that fills from left to right as far as `progress` says it has been sung.
#[allow(clippy::too_many_arguments)]
pub fn karaoke(ui: &mut Ui, text: &str, r: Rect, size: f32, weight: u16, base: Color, fill: Color, progress: f32) {
    let (tw, th) = ui.p.shared().measure(text, size, weight, None);
    let t = rect(r.x, r.y + ((r.h - th) * 0.5).max(0.0), r.w, th.min(r.h).max(size * 1.2));
    let style = |color| Ui::style(size, weight, color, Align::Left);
    ui.p.text(text, t, style(base));
    let p = progress.clamp(0.0, 1.0);
    if p <= 0.0 {
        return;
    }
    let done = (tw.min(r.w) * p).ceil() + 0.5;
    if done <= 0.0 {
        return;
    }
    ui.p.clip(rect(r.x, r.y, done.min(r.w), r.h));
    ui.p.text(text, t, style(fill));
    ui.p.unclip();
}

pub fn fmt_time(sec: f64) -> String {
    let s = sec.max(0.0).floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

struct Meta<'a> {
    title: &'a str,
    artist: String,
    cover: Option<&'a Rc<Bitmap>>,
    app: Option<&'a str>,
    yt: bool,
    playing: bool,
    has_track: bool,
    can_prev: bool,
    can_next: bool,
}

fn meta(st: &State) -> Meta<'_> {
    if let Some(t) = &st.yt_track {
        return Meta {
            title: &t.name,
            artist: if t.artists.is_empty() { "YouTube Music".into() } else { t.artists.join(", ") },
            cover: st.yt_cover.as_ref().map(|k| &k.1),
            app: None,
            yt: true,
            playing: st.yt_playing,
            has_track: true,
            can_prev: true,
            can_next: true,
        };
    }
    if let Some(t) = &st.track {
        return Meta {
            title: &t.title,
            artist: if t.artist.is_empty() { "Unknown artist".into() } else { t.artist.clone() },
            cover: st.cover.as_ref().map(|k| &k.1),
            app: Some(&t.app),
            yt: false,
            playing: t.playing,
            has_track: true,
            can_prev: t.can_prev,
            can_next: t.can_next,
        };
    }
    Meta { title: "Nothing playing", artist: String::new(), cover: None, app: None, yt: false, playing: false, has_track: false, can_prev: false, can_next: false }
}

/// Position and length of the current track in seconds, whether there is one, and whether its
/// position can be moved (a slider, a clicked line).
fn clock(st: &State) -> (f64, f64, bool, bool) {
    if st.yt_track.is_some() {
        let dur = st.yt_duration_ms as f64 / 1000.0;
        return (st.yt_now_ms() as f64 / 1000.0, dur, true, dur > 0.0);
    }
    match &st.track {
        Some(t) => (t.now(), t.duration, true, t.can_seek && t.duration > 0.0),
        None => (0.0, 0.0, false, false),
    }
}

fn pill_label(ui: &Ui, r: Rect, text: &str, size: f32, color: Color) {
    ui.p.fill(r, r.h / 2.0, color.alpha(0.08));
    ui.p.stroke(r, r.h / 2.0, 1.0, color.alpha(0.38));
    ui.center(text, r, size, 700, color);
}

/// The sheet above the music island: cover, title, pin toggle, `LIVE LYRICS`, the mini-player
/// (previous, play/pause, next, seek bar), the lines around the one being sung and a footer.
pub fn draw(ui: &mut Ui) {
    use smooth_platform::media::Cmd;
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(16.0, 14.0);
    let m = meta(st);

    // Header: cover, title and artist, pin toggle, live chip.
    let mut head = a.cut_top(34.0);
    let cov = head.cut_left(34.0);
    match m.cover {
        Some(b) => ui.p.image(b, cov, 10.0, 1.0),
        None => {
            ui.p.fill(cov, 10.0, c.track);
            if let Some(app) = m.app {
                ui.picture(&IconRef::App(app.to_string()), cov.center(22.0, 22.0));
            } else {
                ui.sign(g::HEADPHONES, cov.center(18.0, 18.0), 15.0, c.dim);
            }
        }
    }
    head.cut_left(10.0);

    let live = "LIVE LYRICS";
    let lw = ui.p.measure(live, 8.5, 700) + 16.0;
    let lr = rect(head.right() - lw, head.cy() - 10.0, lw, 20.0);
    pill_label(ui, lr, live, 8.5, c.accent);
    let mut edge = lr.x;
    edge -= 8.0;
    let pin_r = rect(edge - 28.0, head.cy() - 14.0, 28.0, 28.0);
    if st.lyrics_pinned {
        ui.p.fill(pin_r, 14.0, c.accent);
        ui.sign(g::PIN, pin_r, 12.0, c.on_accent);
    } else {
        ui.p.fill(pin_r, 14.0, c.text.alpha(0.07));
        ui.p.stroke(pin_r, 14.0, 1.0, c.text.alpha(0.14));
        ui.sign(g::PIN, pin_r, 12.0, c.dim);
    }
    let pin_label = if st.lyrics_pinned { "Unpin the lyric sheet" } else { "Pin the lyric sheet" };
    ui.spot(pin_r, pin_label, 14.0, Act::LyricsPin).role = Role::Toggle(st.lyrics_pinned);
    edge -= 28.0;

    let tw = (edge - 8.0 - head.x).max(24.0);
    ui.text(m.title, rect(head.x, head.y + 2.0, tw, 17.0), 13.0, 600, c.text);
    ui.text(&m.artist, rect(head.x, head.y + 19.0, tw, 14.0), 11.0, 400, c.dim);

    a.cut_top(10.0);
    // Mini-player: previous (restart when past 3 s), play/pause, next and a seekable progress bar.
    let (pos, dur, _has, can_seek) = clock(st);
    let mut row = a.cut_top(32.0);
    if m.has_track {
        let pr = rect(row.x, row.cy() - 14.0, 28.0, 28.0);
        if m.yt || m.can_prev {
            let act = if m.yt { Act::LyricsPrev } else { Act::Media(Cmd::Prev) };
            ui.icon_button(pr, g::PREV, "Previous", act);
        } else {
            ui.sign(g::PREV, pr.center(15.0, 15.0), 15.0, c.faint);
        }
        let ppr = rect(pr.right() + 6.0, row.cy() - 16.0, 34.0, 32.0);
        ui.p.fill(ppr, 16.0, c.accent.alpha(0.16));
        ui.sign(if m.playing { g::PAUSE } else { g::PLAY }, ppr, 14.0, c.accent);
        let pp_label = if m.playing { "Pause" } else { "Play" };
        let pp_act = if m.yt { Act::YtToggle } else { Act::Media(Cmd::Toggle) };
        ui.spot(ppr, pp_label, 16.0, pp_act);
        let nr = rect(ppr.right() + 6.0, row.cy() - 14.0, 28.0, 28.0);
        if m.yt || m.can_next {
            let act = if m.yt { Act::YtNext } else { Act::Media(Cmd::Next) };
            ui.icon_button(nr, g::NEXT, "Next", act);
        } else {
            ui.sign(g::NEXT, nr.center(15.0, 15.0), 15.0, c.faint);
        }

        // Elapsed / total and the progress bar; dragging or clicking it moves the track.
        let side = 36.0;
        let left_r = rect(nr.right() + 12.0, row.y, side, row.h);
        let right_r = rect(row.right() - side, row.y, side, row.h);
        ui.text(&fmt_time(pos), left_r, 10.5, 400, c.dim);
        ui.right(&fmt_time(dur), right_r, 10.5, 400, c.dim);
        let tr = rect(left_r.right() + 6.0, row.cy() - 10.0, (right_r.x - 6.0 - (left_r.right() + 6.0)).max(24.0), 20.0);
        let bar = rect(tr.x, tr.cy() - 2.0, tr.w, 4.0);
        ui.p.fill(bar, 2.0, c.text.alpha(0.10));
        let v = if dur > 0.0 { (pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
        if v > 0.0 {
            ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(3.0).min(bar.w), bar.h), 2.0, c.accent);
        }
        if can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 4.0, c.accent.mix(c.text, 0.25));
            let s = ui.spot(tr, "Seek", 8.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.value = v;
            s.glow = None;
        }
    }

    a.cut_top(8.0);
    let foot = a.cut_bottom(20.0);
    a.cut_bottom(6.0);
    draw_lines(ui, a, st, can_seek);

    // Footer: how to keep the sheet, and where the music comes from.
    let hint = if st.lyrics_pinned { "Pinned - click the pin to let go" } else { "Click the pill to pin" };
    ui.text(hint, rect(foot.x + 2.0, foot.y, foot.w * 0.62, foot.h), 10.5, 400, c.dim);
    let source = if m.yt { "YouTube Music".to_string() } else { m.app.unwrap_or("").to_string() };
    if !source.is_empty() {
        ui.right(&source, rect(foot.x + foot.w * 0.62, foot.y, foot.w * 0.38 - 2.0, foot.h), 10.5, 400, c.faint);
    }
}

/// Five rows around the current line: two behind, the one being sung with its karaoke fill, two ahead.
/// Timed rows can be clicked to move the track to where the line starts.
fn draw_lines(ui: &mut Ui, area: Rect, st: &State, can_seek: bool) {
    let c = ui.c;
    let Some(at) = now(st) else {
        if st.yt_loading {
            ui.empty(area, g::HEADPHONES, "Loading.", "Waiting for YouTube Music");
        } else if pending(st) {
            ui.empty(area, g::TEXT, "Finding lyrics.", "Synced lyrics from LRCLIB");
        } else if st.music_present() {
            ui.empty(area, g::TEXT, "No lyrics for this track", "Nothing found for what is playing");
        } else {
            ui.empty(area, g::HEADPHONES, "Nothing playing", "Play a song and its lyrics appear here");
        }
        return;
    };
    let lines = at.lines;
    if lines.is_empty() {
        ui.empty(area, g::TEXT, "No lyrics for this track", "Nothing found for what is playing");
        return;
    }
    let n = lines.len();
    ui.p.clip(area);
    if !lines.synced() {
        // Plain lyrics have no timing to follow: show them from the top.
        let row = 26.0;
        let fit = ((area.h / row).floor() as usize).max(1);
        for i in 0..n.min(fit) {
            if let Some(t) = lines.text(i) {
                let r = rect(area.x + 2.0, area.y + 2.0 + i as f32 * row, area.w - 4.0, row);
                ui.p.text(t, in_row(ui, t, r, 13.0, 400), Ui::style(13.0, 400, c.text.alpha(0.72), Align::Left));
            }
        }
    } else {
        let mid = lines.index_at(at.now).map(|i| i as isize).unwrap_or(-1);
        // Heights of rows -2, -1, 0, +1, +2: 26 + 30 + 40 + 30 + 26 = 152 around the middle.
        const ROWS: [(isize, f32, f32, u16); 5] = [(-2, 26.0, 12.0, 400), (-1, 30.0, 13.0, 400), (0, 40.0, 17.0, 650), (1, 30.0, 13.0, 400), (2, 26.0, 12.0, 400)];
        let mut y = area.cy() - 76.0;
        for (off, h, size, weight) in ROWS {
            let r = rect(area.x + 2.0, y, area.w - 4.0, h);
            y += h;
            let j = mid + off;
            if j < 0 || j >= n as isize {
                continue;
            }
            let idx = j as usize;
            let Some(text) = lines.text(idx) else { continue };
            if can_seek && !text.trim().is_empty() {
                let start = lines.start(idx);
                let label = format!("Jump to line: {text}");
                ui.spot(r, &label, 8.0, Act::SeekTo(start)).detail = fmt_time(start);
            }
            if off == 0 {
                karaoke(ui, text, r, size, weight, c.text.alpha(0.30), c.text, at.progress(idx));
            } else {
                let col = if off.abs() == 1 { c.text.alpha(0.46) } else { c.text.alpha(0.24) };
                let t = in_row(ui, text, r, size, weight);
                ui.p.text(text, t, Ui::style(size, weight, col, Align::Left));
            }
        }
    }
    ui.p.unclip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use lastwave_core::lyrics::LyricLine as YtLine;

    fn plain(lines: &[(f64, &str)]) -> Vec<PlainLine> {
        lines.iter().map(|(time, text)| PlainLine { time: *time, text: (*text).to_string() }).collect()
    }

    #[test]
    fn synced_lines_pick_the_current_one_and_its_fill() {
        let raw = plain(&[(1.0, "one"), (5.0, "two"), (9.0, "three")]);
        let l = Lines::Smtc(&raw);
        assert!(l.synced());
        assert_eq!(l.len(), 3);
        assert_eq!(l.text(1), Some("two"));
        assert_eq!(l.index_at(0.5), None);
        assert_eq!(l.index_at(1.0), Some(0));
        assert_eq!(l.index_at(6.0), Some(1));
        assert_eq!(l.index_at(60.0), Some(2));
        assert!((l.progress(1, 7.0, 0.0) - 0.5).abs() < 1e-3);
        assert_eq!(l.progress(1, 60.0, 0.0), 1.0);
        assert_eq!(l.progress(1, -1.0, 0.0), 0.0);
        // The last line runs to the end of the track when that is known.
        assert!((l.progress(2, 11.0, 13.0) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn plain_lines_have_no_timing_to_follow() {
        let raw = plain(&[(-1.0, "a"), (-1.0, "b")]);
        let l = Lines::Smtc(&raw);
        assert!(!l.synced());
        assert_eq!(l.index_at(10.0), None);
        assert_eq!(l.progress(0, 10.0, 30.0), 0.0);
    }

    #[test]
    fn yt_lines_are_in_milliseconds() {
        let y = YtLyrics {
            synced: true,
            lines: vec![YtLine { start_ms: 500, text: "a".into() }, YtLine { start_ms: 2500, text: "b".into() }],
            provider: String::new(),
        };
        let l = Lines::Yt(&y);
        assert!(l.synced());
        assert_eq!(l.index_at(0.4), None);
        assert_eq!(l.index_at(2.5), Some(1));
        assert!((l.progress(0, 1.5, 0.0) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn times_read_like_a_player() {
        assert_eq!(fmt_time(0.0), "0:00");
        assert_eq!(fmt_time(61.9), "1:01");
        assert_eq!(fmt_time(-3.0), "0:00");
    }
}
