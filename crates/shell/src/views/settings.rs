//! Settings. Each page is a list of rows; every change applies at once.
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::{english, tr};
use smooth_core::search::mentions;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
pub const MIN_W: f32 = 640.0;
pub const MIN_H: f32 = 420.0;
/// The drag handle of the whole sheet: its top edge.
pub const MOVE: &str = "move-settings";
pub const RESIZE_R: &str = "settings-resize-r";
pub const RESIZE_B: &str = "settings-resize-b";
pub const RESIZE_BR: &str = "settings-resize-br";
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const CTL_PAD: f32 = 8.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    // The top edge works like a title bar: press it and drag the whole sheet. It comes before
    // the close button, so the button still wins wherever the two overlap.
    let area = a;
    let grip = ui.spot(rect(area.x + 8.0, area.y + 6.0, (area.w - 16.0).max(0.0), 48.0), "Move settings", 0.0, Act::None);
    grip.glow = None;
    grip.drag = Some(MOVE.into());
    for (r, key, label) in [
        (rect(area.right() - 14.0, area.y + 24.0, 14.0, (area.h - 52.0).max(0.0)), RESIZE_R, "Resize width"),
        (rect(area.x + 24.0, area.bottom() - 14.0, (area.w - 52.0).max(0.0), 14.0), RESIZE_B, "Resize height"),
        (rect(area.right() - 28.0, area.bottom() - 28.0, 22.0, 22.0), RESIZE_BR, "Resize settings"),
    ] {
        let s = ui.spot(r, label, 0.0, Act::None);
        s.glow = None;
        s.drag = Some(key.into());
    }
    // Subtle corner resize grip dots inside the 28px rounded corner.
    for (dx, dy) in [(12.0, 12.0), (17.0, 12.0), (12.0, 17.0)] {
        ui.p.circle(area.right() - dx, area.bottom() - dy, 1.5, c.dim.alpha(0.45));
    }
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(2.0);
    ui.field(nav.cut_top(34.0), Field::Find, "Find a setting", Some(g::SEARCH), 13.0);
    nav.cut_top(8.0);
    let finding = finding(ui.st);
    let step = (nav.h / Page::ALL.len() as f32).min(40.0);
    for x in Page::ALL {
        let r = nav.cut_top(step).inset(0.0, 2.0);
        let on = x == p && !finding;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(if finding { "Find a setting" } else { page(p).1 }, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    a.cut_bottom(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true, viewport: None, clipped: false, find: None };
        l.fill(p);
        1e5 - l.a.h
    };
    if finding && h == 0.0 {
        return ui.empty(a, g::SEARCH, tr("Nothing found"), ui.st.draft(Field::Find));
    }
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    body_in_view(ui, p, None);
}

pub(super) fn body_in_view(ui: &mut Ui, p: Page, viewport: Option<(f32, f32)>) {
    let a = ui.p.area();
    let mut list = List { ui, a, dry: false, viewport, clipped: false, find: None };
    list.fill(p);
    list.finish_row();
}

/// Whether something is looked for, instead of a page being shown.
pub fn finding(st: &State) -> bool {
    !st.draft(Field::Find).trim().is_empty()
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    viewport: Option<(f32, f32)>,
    clipped: bool,
    /// Set while only the rows are wanted that have to do with what is looked for.
    find: Option<Find>,
}
struct Find {
    page: Page,
    /// Its name stands above its first row already.
    named: bool,
    section: String,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn finish_row(&mut self) {
        if std::mem::take(&mut self.clipped) { self.ui.p.unclip(); }
    }
    /// The rows of a page, or those of all pages that have to do with what is looked for.
    fn fill(&mut self, p: Page) {
        if !finding(self.ui.st) {
            return rows(self, p);
        }
        for p in Page::ALL {
            self.find = Some(Find { page: p, named: false, section: String::new() });
            rows(self, p);
        }
    }
    /// Whether this row has to do with what is looked for. Above the first one of a page goes the name of the page.
    fn wanted(&mut self, title: &str, sub: &str) -> bool {
        let Some(f) = &mut self.find else { return true };
        let (q, texts) = (self.ui.st.draft(Field::Find), [title, sub, &f.section, page(f.page).1]);
        // Those who read about a setting in English find it in every language.
        if !mentions(q, &texts) && !mentions(q, &texts.map(|t| english(t).unwrap_or(t))) {
            return false;
        }
        let p = f.page;
        if !std::mem::replace(&mut f.named, true) {
            self.a.cut_top(8.0);
            let r = self.a.cut_top(28.0);
            if !self.dry {
                let (name, c) = (page(p).1, self.ui.c);
                let w = self.ui.p.measure(name, 12.5, 600) + 30.0;
                let r = rect(r.x - 4.0, r.y, w, r.h);
                self.ui.spot(r, name, 9.0, Act::Open(What::Settings(p)));
                self.ui.text(name, r.inset(8.0, 0.0), 12.5, 600, c.dim);
                self.ui.p.icon(g::RIGHT, rect(r.right() - 20.0, r.y, 12.0, r.h), 9.0, c.dim);
            }
        }
        true
    }
    fn section(&mut self, s: &str) {
        self.finish_row();
        if let Some(f) = &mut self.find {
            f.section = s.into();
            return;
        }
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area, flush-aligned near the right edge of the card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| rect(r.x + ROW_PAD, r.y, (r.w - ROW_PAD - CTL_PAD).max(0.0), r.h))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.finish_row();
        if !self.wanted(title, sub) {
            return None;
        }
        let section = self.find.as_ref().filter(|_| sub.is_empty()).map(|f| f.section.clone());
        let sub = section.as_deref().unwrap_or(sub);
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        // Preserve the row's controls for keyboard navigation while omitting
        // clipped fragments of buttons at the bottom of the viewport.
        if self.viewport.is_some_and(|(top, bottom)| r.y < top || r.bottom() > bottom) {
            self.ui.p.clip(rect(0.0, 0.0, 0.0, 0.0));
            self.clipped = true;
        }
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = rect(r.x + ROW_PAD, r.y, (r.w - ROW_PAD - CTL_PAD).max(0.0), r.h);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, CTL_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn disabled_switch(&mut self, title: &str, sub: &str) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.disabled_toggle(r, CTL_PAD);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer. As wide as what is chosen.
    fn select(&mut self, title: &str, sub: &str, label: &str, menu: Menu) {
        let text = self.ui.p.measure(label, 13.0, 600).ceil() + 1.0;
        let w = (text + 46.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.fill(r, 14.0, self.ui.c.track);
        self.ui.text(label, rect(r.x + 14.0, r.y, w - 46.0, r.h), 13.0, 600, self.ui.c.text);
        self.ui.p.icon(g::DOWN, rect(r.right() - 26.0, r.y, 12.0, r.h), 12.0, self.ui.c.dim);
        self.ui.spot(r, label, 14.0, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// The clock as it will be, in a pill like the one on the bar.
    fn clock(&mut self, format: &str) {
        if self.find.is_some() {
            return;
        }
        let st = self.ui.st;
        let format = match format {
            "" => match (st.h24(), st.cfg.general.show_seconds) {
                (true, false) => "ddd d HH:nn",
                (true, true) => "ddd d HH:nn:ss",
                (false, false) => "ddd d h:nn tt",
                (false, true) => "ddd d h:nn:ss tt",
            },
            f => f,
        };
        let w = super::bar::custom_clock(st, self.ui.p.shared(), None, format, rect(0.0, 0.0, 4000.0, 36.0));
        let pill = (w + 36.0).min((self.a.w - 2.0 * ROW_PAD) * 0.72);
        let Some(q) = self.row("Preview", "", pill) else { return };
        let r = rect(q.right() - pill, q.cy() - 15.0, pill, 30.0);
        let c = self.ui.c;
        self.ui.p.fill(r, 15.0, c.track);
        self.ui.p.stroke(r, 15.0, 1.0, c.line);
        super::bar::custom_clock(st, self.ui.p.shared(), Some(self.ui), format, r.inset(18.0, 0.0));
    }
    fn gap_slider(&mut self, title: &str, gap: u8, action: Slide) {
        let Some(mut q) = self.row(title, "", 224.0) else { return; };
        let value = q.cut_right(52.0);
        q.cut_right(12.0);
        let slider = rect(q.right() - 152.0, q.cy() - 14.0, 152.0, 28.0);
        self.ui.slider(slider, f32::from(gap) / f32::from(Bar::GAP_MAX), None, title, action);
        let pixels = (f32::from(gap) * self.ui.p.scale).round() as u32;
        self.ui.right(&format!("{pixels} px"), value, 12.5, 400, self.ui.c.text);
    }

    fn note(&mut self, s: &str) {
        self.finish_row();
        if self.find.is_some() {
            return;
        }
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Music => tr("Music"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            let p = st.permanent;
            if p.asks() {
                l.section(tr("One more step"));
                l.note(if p.on {
                    tr("Smooth Desktop takes over at your next sign-in.")
                } else {
                    tr("Permanent mode is off. Windows Explorer comes back with the next sign-in.")
                });
                l.button(tr("Restart"), tr("Save your work first"), tr("Restart now"), Act::Session(Session::Restart));
                l.button(tr("Sign out"), tr("Save your work first"), tr("Sign out now"), Act::Session(Session::SignOut));
                l.button(tr("Keep working"), "", tr("Later"), Act::PermanentLater);
            }
            l.section(tr("Basics"));
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            l.select(tr("Language"), "", label, Menu::Language);
            l.pick(
                "Performance mode",
                if st.low_end {
                    "Low-end hardware detected: disables blur & heavy animations while keeping Music Visualizer ON"
                } else {
                    "Disables blur & heavy animations on low-end PCs while keeping Music Visualizer ON"
                },
                picks!(cfg.general.performance_mode, general.performance_mode; "Auto" => PerformanceMode::Auto, "On" => PerformanceMode::On, "Off" => PerformanceMode::Off),
            );
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle("Show seconds", "", cfg.general.show_seconds, |c| c.general.show_seconds ^= true);
            let format = smooth_core::bar_clock::pattern(st.draft(Field::ClockFormat));
            l.field("Custom format", "Leave blank to use the clock settings above.", Field::ClockFormat, "ddd d mmm yyyy | HH:nn");
            l.clock(format);
            l.note("d day, m month, y year, H hour, n minute, s second. Example: dd.mm.yyyy HH:nn:ss");
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.toggle("Show your account picture", "", cfg.general.account_picture, |c| c.general.account_picture ^= true);
            l.section("Windows");
            if !p.fixed() {
                l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            }
            if !p.fixed() && !st.installed {
                l.button("Install SmoothDeskEXT", "Copies it to your programs and adds it to Start and to Installed apps", "Install", Act::Install);
            }
            l.switch(tr("Permanent mode"), if p.busy { tr("Windows asks for permission") } else { tr("Stops Explorer at sign-in to save RAM and CPU") }, p.on, Act::Permanent(!p.on));
            if p.fixed() {
                l.note(tr("To recover Explorer, hold left Shift + left Ctrl at sign-in, or run rollback.bat from the Smooth folder in Program Files."));
            }
            if !p.fixed() {
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Replace Start"), "", cfg.general.win_key, |c| c.general.win_key ^= true);
            if !cfg.general.replace_taskbar {
                l.note(tr("The bar is off. To get back here, start Smooth Desktop once more."));
            }
            l.toggle(tr("Replace File Explorer"), tr("Folders and Win+E open the built-in file manager"), cfg.general.own_files, |c| c.general.own_files ^= true);
            }
            let snip = cfg.general.smooth_snip.unwrap_or(st.permanent.active);
            l.toggle(tr("Smooth screenshots"), tr("Win+Shift+S without the Windows notification"), snip,
                if snip { |c| c.general.smooth_snip = Some(false) } else { |c| c.general.smooth_snip = Some(true) });
            {
                use crate::parts::Space;
                let now = crate::parts::space();
                let sub = match now {
                    Space::Both => tr("A tap keeps it open, holding shows it until you let go"),
                    Space::Hold => tr("It closes when you let go"),
                    Space::Press => tr("Press again to close it"),
                };
                let items = [(tr("Both"), Space::Both), (tr("Hold"), Space::Hold), (tr("Press"), Space::Press)].map(|(t, s)| (t.to_string(), s == now, Act::Space(s)));
                l.choose(tr("Preview with Space"), sub, &items);
            }
            l.switch(tr("Open archives here"), tr("Browse ZIP files as folders"), st.own_zip, Act::OwnZip(!st.own_zip));
            if !p.fixed() {
            l.toggle(tr("Replace Task Manager"), tr("Ctrl+Shift+Esc and Ctrl+Alt+Del open the built-in one"), cfg.general.own_tasks, |c| c.general.own_tasks ^= true);
            l.toggle(tr("Our menu on the desktop"), tr("A right click and Ctrl+V on the desktop work as in the built-in file manager"), cfg.general.own_desktop, |c| c.general.own_desktop ^= true);
            }
            l.toggle(tr("Step aside for games"), tr("Hide the bar in full-screen games"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                "",
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if cfg.look.glass != Glass::Solid {
                l.toggle("Keep glass when Windows transparency is off", "Uses frosted glass blur even when Windows Transparency effects are disabled", cfg.look.force_glass, |c| c.look.force_glass ^= true);
            }
            l.pick(
                "Files & Tasks style",
                "Theme and blur for File Manager and Task Manager",
                picks!(cfg.look.parts, look.parts; "Auto" => PartsStyle::Default, "Glass" => PartsStyle::Glass, "Sakura" => PartsStyle::Sakura, "Lagoon" => PartsStyle::Lagoon, "Ruby" => PartsStyle::Ruby),
            );
            if let Some(q) = l.row(tr("Tint"), "", 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            if let Some(mut q) = l.row("Round corners", "Islands, buttons, panels and windows", 230.0) {
                let value = q.cut_right(48.0);
                let r = rect(q.right() - 172.0, q.cy() - 15.0, 172.0, 30.0);
                l.ui.slider(r, cfg.look.corners / 100.0, None, "Round corners", Slide::Corners);
                l.ui.right(&super::bar::percent(cfg.look.corners / 100.0), value, 12.5, 400, l.ui.c.text);
            }
            accent(l);
            l.field(tr("Typeface"), "", Field::Font, "Segoe UI");
            l.section("Icons");
            let current = st.icon_themes.get(&cfg.bar.icon_theme).map(|t| t.name.clone()).unwrap_or_else(|| "Original icons".to_string());
            l.select("Icon theme", "Replaces app icons and interface symbols from a theme pack", &current, Menu::IconTheme);
            l.button("Icon theme folder", "Place Freedesktop icon themes in %LOCALAPPDATA%\\SmoothDeskEXT\\icon-themes, then click Reload", "Open folder", Act::IconThemeOpenFolder);
            l.button("Icon themes", "Re-read all icon theme packs from the icon-themes folder", "Reload", Act::IconThemeReload);
            if !st.icon_theme_errors.is_empty() {
                let shown: Vec<String> = st.icon_theme_errors.iter().take(6).map(|(file, reason)| format!("{file}: {reason}")).collect();
                let more = st.icon_theme_errors.len().saturating_sub(shown.len());
                let suffix = if more > 0 { format!("; and {more} more") } else { String::new() };
                l.note(&format!("Skipped {} invalid icon theme(s) - {}{}", st.icon_theme_errors.len(), shown.join("; "), suffix));
            }
            l.section("Get icon themes");
            let busy = st.icon_pack_progress.is_some();
            if let Some((id, text)) = &st.icon_pack_progress {
                let name = smooth_core::icontheme::pack(id).map(|p| p.name.to_string()).unwrap_or_else(|| id.clone());
                l.note(&format!("{name}: {text}"));
            }
            for pack in smooth_core::icontheme::catalog() {
                let installed = st.icon_themes.get(pack.id).is_some();
                let working = matches!(&st.icon_pack_progress, Some((id, _)) if id.as_str() == pack.id);
                let sub = if installed {
                    format!("{} - installed; pick it in Icon theme above", pack.note)
                } else {
                    format!("{} - downloads from GitHub into icon-themes", pack.note)
                };
                let label = if working { "Downloading..." } else if installed { "Re-download" } else { "Download" };
                let act = if busy { Act::None } else { Act::IconThemeGet(pack.id.to_string()) };
                l.button(pack.name, &sub, label, act);
            }
            l.note("Icon themes are not included with the app; each one is downloaded on demand from its author's public GitHub repository, so GPL-3.0 artwork stays out of the build.");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Genie effect"), tr("Animate active windows closed or minimised from Smooth Desktop"), cfg.look.genie, |c| c.look.genie ^= true);
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Start"), "", picks!(cfg.bar.start_on_left, bar.start_on_left; tr("Left") => true, tr("Right") => false));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top, tr("Left") => Edge::Left, tr("Right") => Edge::Right));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle("Lock the islands", "They keep their places and cannot be dragged", cfg.bar.locked, |c| c.bar.locked ^= true);
            l.toggle("Same height for all islands", "Every island on the bar is as tall as the tallest one", cfg.bar.same_height, |c| c.bar.same_height ^= true);
            l.toggle("Merge islands into one dock", "One continuous glass pill for the islands, with thin dividers", cfg.bar.merged_dock, |c| c.bar.merged_dock ^= true);
            if cfg.bar.edge.upright() {
                l.note("Beside an upright bar panels always float.");
            } else if !cfg.bar.locked {
                l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            }
            l.pick(
                "Glass strip behind the bar",
                "One piece of glass from side to side",
                picks!(cfg.bar.backing, bar.backing; "Off" => Backing::Off, "When a window fills the screen" => Backing::Filled, "Always" => Backing::Always),
            );
            l.pick(
                tr("Hide by itself"),
                tr("Touch the screen edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            if cfg.bar.hide != Hide::Never {
                l.toggle("Glow at the edge", "Where you touch it to bring the bar back", cfg.bar.edge_glow, |c| c.bar.edge_glow ^= true);
            }
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), if cfg.bar.edge.upright() { "Maximised windows end beside it" } else { tr("Maximised windows end above it") }, cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            let edge_label = match cfg.bar.edge {
                Edge::Bottom => tr("Gap below the bar"),
                Edge::Top => tr("Gap above the bar"),
                _ => "Gap beside the bar",
            };
            l.gap_slider(edge_label, cfg.bar.edge_gap, Slide::EdgeGap);
            if cfg.bar.hide == Hide::Never && cfg.bar.reserve_space {
                l.gap_slider(tr("Gap between the bar and windows"), cfg.bar.work_area_gap, Slide::WorkAreaGap);
            }
            l.button(tr("Bar gaps"), "", tr("Reset"), Act::Set(Rc::new(|c| {
                let defaults = Bar::default();
                c.bar.edge_gap = defaults.edge_gap;
                c.bar.work_area_gap = defaults.work_area_gap;
            })));
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.note(tr("Hold a file over empty bar space to show the desktop."));
            l.toggle(tr("Show all app tray icons"), tr("Extra icons stay in the tray overflow"), cfg.bar.all_tray_icons, |c| {
                c.bar.all_tray_icons ^= true;
                if c.bar.all_tray_icons && !c.bar.order.contains(&Island::Tray) {
                    let at = c.bar.order.iter().position(|i| *i == Island::Status).unwrap_or(c.bar.order.len());
                    c.bar.order.insert(at, Island::Tray);
                }
            });
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Pill) {
                l.toggle("Hide pill when idle", "Shows the pill only for music, timers, alerts or screenshots", cfg.bar.hide_idle_pill, |c| c.bar.hide_idle_pill ^= true);
            }
            l.section("Music");
            l.button(
                "Music",
                if st.bar_music_open { "Hide YT Music widget, visualizer, and tools" } else { "YT Music widget, visualizer, and tools" },
                if st.bar_music_open { "Collapse" } else { "Expand" },
                Act::BarMusicExpand,
            );
            if st.bar_music_open {
                let island_on = cfg.bar.order.contains(&Island::Music);
                l.switch(
                    "Music island",
                    "Universal bar pill for any playing media (Browser, Spotify, YT Music)",
                    island_on,
                    Act::Set(Rc::new(move |c| {
                        if island_on {
                            c.bar.order.retain(|x| *x != Island::Music);
                        } else if !c.bar.order.contains(&Island::Music) {
                            c.bar.order.push(Island::Music);
                        }
                    })),
                );
                if island_on {
                    l.toggle("Hide Music island when idle", "Shows the Music island only while media is playing", cfg.bar.hide_idle_music, |c| c.bar.hide_idle_music ^= true);
                }
                l.choose(
                    "Music pill size",
                    "Dynamic hugs the current lyric or title; Fixed keeps one steady width",
                    &[
                        ("Dynamic".to_string(), !cfg.bar.pill_fixed, Act::Set(Rc::new(|c| c.bar.pill_fixed = false))),
                        ("Fixed".to_string(), cfg.bar.pill_fixed, Act::Set(Rc::new(|c| c.bar.pill_fixed = true))),
                    ],
                );
                if cfg.bar.pill_fixed {
                    if let Some(q) = l.row("Fixed pill width", "Width of the music island's text block on the bar", 250.0) {
                        let w = cfg.bar.pill_fixed_w;
                        let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                        let range = Bar::PILL_W_MAX - Bar::PILL_W_MIN;
                        l.ui.slider(slider, (w - Bar::PILL_W_MIN) / range, None, "Fixed pill width", Slide::PillWidth);
                        let color = l.ui.c.text;
                        l.ui.right(&format!("{} px", w.round() as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
                    }
                }
                l.toggle("Show live lyric on pill", "Sing the current synced line on the music island while a song plays", cfg.bar.lyrics_on_pill, |c| c.bar.lyrics_on_pill ^= true);
                l.toggle("Music visualizer", "Shows around the taskbar only while music is playing", cfg.bar.visualizer, |c| c.bar.visualizer ^= true);
                if cfg.bar.visualizer {
                    let style = match cfg.bar.visualizer_style {
                        VisualizerStyle::Glow => "Glow",
                        VisualizerStyle::Bars => "Bars",
                        VisualizerStyle::Wave => "Wave",
                        VisualizerStyle::Border => "Border",
                        VisualizerStyle::Rings => "Rings",
                        VisualizerStyle::Mirror => "Mirror",
                        VisualizerStyle::Dots => "Dots",
                        VisualizerStyle::Spark => "Spark",
                        VisualizerStyle::Custom => "Custom",
                    };
                    l.select("Visualizer style", "Pick how the bar reacts to live audio", style, Menu::VizStyle);
                    if cfg.bar.visualizer_style == VisualizerStyle::Custom {
                        let theme = st.active_custom_viz().map_or("No custom themes found", |(_, viz)| viz.name.as_str());
                        l.select("Custom theme", "Pick a JSON theme from the visualizers folder", theme, Menu::VizCustom);
                        l.button("Custom visualizer folder", "Place <name>.json themes in %LOCALAPPDATA%\\SmoothDeskEXT\\visualizers, then click Reload", "Open folder", Act::VizOpenFolder);
                        l.button("Custom visualizers", "Re-read all .json themes from the visualizers folder", "Reload", Act::VizReload);
                        if !st.custom_viz_errors.is_empty() {
                            let shown: Vec<String> = st.custom_viz_errors.iter().take(6).map(|(file, reason)| format!("{file}: {reason}")).collect();
                            let more = st.custom_viz_errors.len().saturating_sub(shown.len());
                            let suffix = if more > 0 { format!("; and {more} more") } else { String::new() };
                            l.note(&format!("Skipped {} invalid theme(s) - {}{}", st.custom_viz_errors.len(), shown.join("; "), suffix));
                        }
                    }
                }
                l.section("YouTube Music account");
                match &st.yt_auth {
                    Some(YtAuth::Working(step)) => {
                        l.note(step);
                        l.button("YouTube Music account", "Stop this and leave the saved sign-in as it is", "Cancel", Act::YtAuthCancel);
                    }
                    Some(YtAuth::Failed(err)) => {
                        l.note(&format!("Sign-in didn't finish: {err}"));
                        l.button("Add YouTube cookie", "Open the paste card in the music panel and try again", "Try again", Act::YtCookieOpen);
                        l.button("YouTube Music account", "Dismiss this message", "Dismiss", Act::YtAuthCancel);
                    }
                    None => match &st.yt_user {
                        Some(u) => {
                            let who = u.email.clone().or_else(|| u.handle.clone()).unwrap_or_else(|| "Google account".into());
                            l.button(&format!("Signed in as {}", u.name), &who, "Re-sync", Act::YtRefresh);
                            let stats = match &st.yt_library {
                                Some(lib) => format!("{} liked songs  ·  {} playlists  ·  {} albums  ·  {} artists", lib.liked, lib.playlists, lib.albums, lib.artists),
                                None => "Loading library counts…".to_string(),
                            };
                            l.button("YouTube Music library", &stats, "Sign out", Act::YtSignOut);
                            l.button("Replace YouTube cookie", "Paste a new Cookie header in the music panel", "Replace cookie", Act::YtCookieOpen);
                            l.note("Sign-in cookies stay on this PC, encrypted for your Windows account (%LOCALAPPDATA%\\lastwave\\secrets), and are only sent to YouTube Music. Cookies are never uploaded or logged.");
                        }
                        None => {
                            l.button("Add YouTube cookie", "Copy the Cookie request header from a signed-in music.youtube.com tab. It stays on this PC, encrypted for your Windows account.", "Add cookie", Act::YtCookieOpen);
                        }
                    },
                }
                let status_sub = match st.music_deps {
                    Some((true, true)) => "yt-dlp: Installed  •  mpv: Installed (Ready)".to_string(),
                    Some((yt, mpv)) => format!("yt-dlp: {}  •  mpv: {}", if yt { "Installed" } else { "Missing" }, if mpv { "Installed" } else { "Missing" }),
                    None => "Click Recheck to verify yt-dlp & mpv on this PC".to_string(),
                };
                l.button("Required tools", &status_sub, "Recheck", Act::MusicCheck);
                if st.music_installing {
                    l.note("Installing missing tools via winget in the background...");
                } else if matches!(st.music_deps, Some((false, _) | (_, false))) {
                    l.button("One-click setup", "Download & install missing tools via winget", "Install", Act::MusicInstall);
                }
            }
            l.pick("Battery icon", "", picks!(cfg.bar.battery, bar.battery; "Classic" => BatteryLook::Classic, "Ring" => BatteryLook::Ring, "Rounded" => BatteryLook::Rounded));
            l.section(tr("Island order"));
            for (index, &island) in cfg.bar.order.iter().enumerate() {
                let Some(row) = l.row(island_name(island), "", 82.0) else { continue; };
                for (offset, glyph, label, step) in [
                    (70.0, g::UP, tr("Move left"), -1isize),
                    (32.0, g::DOWN, tr("Move right"), 1isize),
                ] {
                    let Some(to) = index.checked_add_signed(step).filter(|&i| i < cfg.bar.order.len()) else { continue; };
                    let r = rect(row.right() - offset, row.cy() - 15.0, 32.0, 30.0);
                    let neighbor = cfg.bar.order[to];
                    let act = Act::Set(Rc::new(move |c| {
                        if let (Some(a), Some(b)) = (c.bar.order.iter().position(|&i| i == island), c.bar.order.iter().position(|&i| i == neighbor)) {
                            // One that leaves its corner stands in the row, where that shows.
                            if island == Island::ShowDesktop && c.bar.desktop_at() != DesktopAt::Row {
                                c.bar.show_desktop = Some(DesktopAt::Row);
                            }
                            c.bar.order.swap(a, b);
                        }
                    }));
                    l.ui.button(r, Some(glyph), "", Kind::Normal, act).detail = format!("{} · {}", island_name(island), label);
                }
            }
            if cfg.bar.order.contains(&Island::ShowDesktop) {
                let (first, last) = if cfg.bar.edge.upright() { (tr("Top"), tr("Bottom")) } else { (tr("Left"), tr("Right")) };
                let at = cfg.bar.desktop_at();
                let to = |name: &str, x: DesktopAt| (name.to_string(), at == x, Act::Set(Rc::new(move |c| c.bar.show_desktop = Some(x))));
                l.choose(tr("Show desktop"), "In the row, or in a corner of the screen", &[to(first, DesktopAt::Start), to("In the row", DesktopAt::Row), to(last, DesktopAt::End)]);
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.toggle(&format!("{} (Alt+Space)", tr("Quick search")), "", cfg.general.find_key, |c| c.general.find_key ^= true);
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.button(tr("Windows notifications"), tr("Manage banners for individual apps, including Snipping Tool"), tr("Open Windows settings"), Act::Url("ms-settings:notifications".into()));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.t3().is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.pick(tr("Settings"), "", picks!(cfg.general.settings_key, general.settings_key; tr("Off") => 0, "Win+I" => 1, "Win+Shift+I" => 2));
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            let mode = cfg.general.effective_touchpad_mode(st.permanent.active);
            l.pick(
                tr("Touchpad gestures"),
                match mode {
                    TouchpadMode::Windows => "Mirrors Windows 11 PrecisionTouchPad settings (incl. 3-finger middle click)",
                    TouchpadMode::Custom => "Custom actions for each 3-finger and 4-finger gesture",
                    TouchpadMode::Off => "Disabled; Windows handles touchpad gestures if Explorer is running",
                    _ => tr("3-finger & 4-finger swipes and taps for windows, desktop, search and panels"),
                },
                &[
                    ("Default", matches!(mode, TouchpadMode::Smooth | TouchpadMode::Auto), Rc::new(|c: &mut Config| { c.general.touchpad_mode = TouchpadMode::Smooth; c.general.touchpad_gestures = Some(true); }) as Change),
                    ("Windows", mode == TouchpadMode::Windows, Rc::new(|c: &mut Config| { c.general.touchpad_mode = TouchpadMode::Windows; c.general.touchpad_gestures = None; }) as Change),
                    ("Custom", mode == TouchpadMode::Custom, Rc::new(|c: &mut Config| { c.general.touchpad_mode = TouchpadMode::Custom; c.general.touchpad_gestures = None; }) as Change),
                    ("Off", mode == TouchpadMode::Off, Rc::new(|c: &mut Config| { c.general.touchpad_mode = TouchpadMode::Off; c.general.touchpad_gestures = Some(false); }) as Change),
                ],
            );
            if mode != TouchpadMode::Off {
                l.toggle("Invert swipe direction", "Flip left/right and up/down touchpad swipes", cfg.general.touchpad_invert, |c| c.general.touchpad_invert ^= true);
            }
            if mode == TouchpadMode::Custom {
                let next_act = |cur: GestureAct| -> GestureAct {
                    let i = GestureAct::ALL.iter().position(|&a| a == cur).unwrap_or(0);
                    GestureAct::ALL[(i + 1) % GestureAct::ALL.len()]
                };
                let c = &cfg.general.touchpad_custom;
                l.button("3-finger tap", "Click to cycle action", c.tap_3.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.tap_3 = next_act(cfg.general.touchpad_custom.tap_3))));
                l.button("3-finger swipe up", "Click to cycle action", c.swipe_3_up.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_3_up = next_act(cfg.general.touchpad_custom.swipe_3_up))));
                l.button("3-finger swipe down", "Click to cycle action", c.swipe_3_down.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_3_down = next_act(cfg.general.touchpad_custom.swipe_3_down))));
                l.button("3-finger swipe left / right", "Click to cycle action", c.swipe_3_lr.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_3_lr = next_act(cfg.general.touchpad_custom.swipe_3_lr))));
                l.button("4-finger tap", "Click to cycle action", c.tap_4.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.tap_4 = next_act(cfg.general.touchpad_custom.tap_4))));
                l.button("4-finger swipe up", "Click to cycle action", c.swipe_4_up.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_4_up = next_act(cfg.general.touchpad_custom.swipe_4_up))));
                l.button("4-finger swipe down", "Click to cycle action", c.swipe_4_down.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_4_down = next_act(cfg.general.touchpad_custom.swipe_4_down))));
                l.button("4-finger swipe left / right", "Click to cycle action", c.swipe_4_lr.label(), Act::Set(Rc::new(move |cfg| cfg.general.touchpad_custom.swipe_4_lr = next_act(cfg.general.touchpad_custom.swipe_4_lr))));
            }
            l.button(tr("Touchpad window switching"), tr("Advanced gestures: swipe Ctrl+Alt+Tab (Shift to reverse), tap Win+S"), tr("Open touchpad settings"), Act::Url("ms-settings:devices-touchpad".into()));
            l.toggle("Alt+Space", tr("Quick search in the middle of the screen, in any program"), cfg.general.find_key, |c| c.general.find_key ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Alt + Space", tr("Quick search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Win + Shift + Y", "YouTube Music widget"),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when Smooth Desktop closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("Only what you switch on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.note(tr("Auto-update asks GitHub for new versions. Nothing about you is sent. It can be switched off under About."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let btn = match &st.update {
                crate::update::Stage::Looking => "Checking…".to_string(),
                crate::update::Stage::Fetching(_, done, total) if *done > 0 && *total > 0 => {
                    format!("Downloading {}%", ((*done * 100) / *total).min(100))
                }
                crate::update::Stage::Fetching(..) => "Downloading…".to_string(),
                crate::update::Stage::Swapping => "Installing…".to_string(),
                crate::update::Stage::Ready(_) => tr("Install now").to_string(),
                _ => tr("Check now").to_string(),
            };
            let version = format!("{} {}", tr("Version"), env!("CARGO_PKG_VERSION"));
            l.button(&version, &st.update.text(cfg.general.updates), &btn, Act::Update);
            l.toggle(tr("Auto-update"), tr("New versions install themselves while you are away"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            if !st.permanent.fixed() {
                l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
            }
            l.section("What's new in 1.4.0");
            let tips: [(&str, &str, &str, &str, Act); 9] = [
                (
                    "Icon theme packs",
                    "Change app icons & interface symbols - Appearance > Icons",
                    "Open Settings -> Appearance -> Icons and pick a theme under Icon theme. Empty means the original icons.",
                    "Open Appearance",
                    Act::Open(What::Settings(Page::Look)),
                ),
                (
                    "Get icon themes",
                    "One-click downloads: Colloid, Reversal, Candy Icons, Numix Circle, Paper & Papirus - Appearance > Icons",
                    "Scroll to Get icon themes in Settings -> Appearance -> Icons and click Download. The pack is fetched from GitHub, unpacked into icon-themes and applied automatically.",
                    "Open Appearance",
                    Act::Open(What::Settings(Page::Look)),
                ),
                (
                    "Merged glass dock",
                    "One continuous glass dock for the bar islands - Bar",
                    "Turn on Merge islands into one dock in Settings -> Bar. The visualizer follows the whole dock.",
                    "Open Bar",
                    Act::Open(What::Settings(Page::Bar)),
                ),
                (
                    "YouTube Music cookie sign-in",
                    "Paste the Cookie request header to sign in - Music panel",
                    "Click the profile picture (signed out) or Settings -> Bar -> Music -> Add YouTube cookie, paste the request header and click Apply. The cookie stays encrypted on this PC.",
                    "Open Music",
                    Act::Open(What::Music),
                ),
                (
                    "Home, History & Playlist tabs",
                    "Quick dial, recent songs, recommendations, History & Playlist - Music panel",
                    "Open the music panel: Home has Quick dial and recommendations, History keeps your recent tracks and Playlist lists your library playlists.",
                    "Open Music",
                    Act::Open(What::Music),
                ),
                (
                    "Close YouTube Music service",
                    "Stop the YT engine from the music panel - Music panel",
                    "Click Close YT service in the music panel header and confirm End service; start it again from the panel whenever you want.",
                    "Open Music",
                    Act::Open(What::Music),
                ),
                (
                    "Music pill size & Lyrics sheet",
                    "Dynamic/Fixed pill width + mini-player & clickable lyrics - Bar > Music",
                    "Set Music pill size and Show live lyric on pill in Settings -> Bar -> Music. Hover or click the Music island for the floating Lyrics sheet.",
                    "Open Bar",
                    Act::Open(What::Settings(Page::Bar)),
                ),
                (
                    "Live synced lyrics",
                    "Karaoke lyrics on the Music island + hover / left-click sheet - Bar > Music",
                    "Play a track with timed lyrics: the Music island sings the current line. Hover or left-click it for the floating Lyrics sheet; right-click opens the Music hub.",
                    "Open Bar",
                    Act::Open(What::Settings(Page::Bar)),
                ),
                (
                    "Custom visualizer themes",
                    "9 visualizer styles + your own JSON themes - Bar > Music",
                    "Pick a style in Settings -> Bar -> Music. Choose Custom and select a JSON theme from the visualizers folder, or use Open folder / Reload.",
                    "Open Bar",
                    Act::Open(What::Settings(Page::Bar)),
                ),
            ];
            for (idx, (title, sub, how, jump, act)) in tips.into_iter().enumerate() {
                let open = st.about_tip == Some(idx);
                l.button(title, sub, if open { "Hide" } else { "How to use" }, Act::AboutTip(idx));
                if open {
                    l.button("How to use", how, jump, act);
                }
            }
        }
    }
}

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
