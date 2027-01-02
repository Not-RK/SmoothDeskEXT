//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(
    /// Where on the screen the bar is. At the left and the right it stands upright.
    Edge { Bottom, Top, Left, Right }
);
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// The battery on the bar: the icon of Windows, a ring like the memory and the disk, or a filled one with round corners.
    BatteryLook { Classic, Ring, Rounded }
);
choice!(
    /// Whether the bar lies on one strip of glass from side to side: never, while a window fills the screen, or always.
    Backing { Off, Filled, Always }
);
choice!(
    /// Style of the music-reactive visualizer around the taskbar pills.
    VisualizerStyle { Glow, Bars, Wave, Border, Rings, Mirror, Dots, Spark, Custom }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(
    /// Visual style for companion apps (File Manager & Task Manager).
    PartsStyle { Default, Glass, Sakura, Lagoon, Ruby }
);
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Github,
    ScreenTime,
    Wallpaper,
    Music,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Music,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
}

/// Low-end device optimization mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerformanceMode {
    /// Automatically turns on when low-end hardware is detected (cores <= 2, RAM < 4 GB, or Basic Render Driver).
    #[default]
    Auto,
    /// Always enabled: solid surfaces, instant transitions, light shadows, relaxed polling (keeps Music Visualizer ON).
    On,
    /// Always disabled.
    Off,
}

/// How 3- and 4-finger precision touchpad gestures behave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TouchpadMode {
    /// Legacy default: Smooth gestures in Permanent mode, Off otherwise (respects `touchpad_gestures`).
    #[default]
    Auto,
    /// Built-in 10 SmoothDeskEXT gestures.
    Smooth,
    /// Read and mirror Windows 11 `PrecisionTouchPad` registry settings.
    Windows,
    /// User-defined mapping in `touchpad_custom`.
    Custom,
    /// Disabled.
    Off,
}

/// Action assigned to a multi-finger touchpad gesture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GestureAct {
    #[default]
    None,
    MiddleClick,
    Search,
    Switcher,
    ShowDesktop,
    SwitchWindow,
    Desktops,
    Start,
    QuickSettings,
    Notifications,
    PlayPause,
    Volume,
}

impl GestureAct {
    pub const ALL: [Self; 12] = [
        Self::None,
        Self::MiddleClick,
        Self::Search,
        Self::Switcher,
        Self::ShowDesktop,
        Self::SwitchWindow,
        Self::Desktops,
        Self::Start,
        Self::QuickSettings,
        Self::Notifications,
        Self::PlayPause,
        Self::Volume,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Off",
            Self::MiddleClick => "Middle click",
            Self::Search => "Search",
            Self::Switcher => "Window switcher",
            Self::ShowDesktop => "Show desktop",
            Self::SwitchWindow => "Switch windows",
            Self::Desktops => "Switch desktops",
            Self::Start => "Start menu",
            Self::QuickSettings => "Quick settings",
            Self::Notifications => "Notifications",
            Self::PlayPause => "Play / Pause",
            Self::Volume => "Volume",
        }
    }
}

/// Custom per-gesture mapping for 3- and 4-finger precision touchpad gestures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchpadCustom {
    pub tap_3: GestureAct,
    pub swipe_3_up: GestureAct,
    pub swipe_3_down: GestureAct,
    pub swipe_3_lr: GestureAct,
    pub tap_4: GestureAct,
    pub swipe_4_up: GestureAct,
    pub swipe_4_down: GestureAct,
    pub swipe_4_lr: GestureAct,
}

impl Default for TouchpadCustom {
    fn default() -> Self {
        Self {
            tap_3: GestureAct::MiddleClick,
            swipe_3_up: GestureAct::Switcher,
            swipe_3_down: GestureAct::ShowDesktop,
            swipe_3_lr: GestureAct::SwitchWindow,
            tap_4: GestureAct::Notifications,
            swipe_4_up: GestureAct::Start,
            swipe_4_down: GestureAct::QuickSettings,
            swipe_4_lr: GestureAct::Desktops,
        }
    }
}

impl General {
    /// Resolves whether Performance Mode is active for the current hardware.
    pub fn is_performance(&self, low_end: bool) -> bool {
        match self.performance_mode {
            PerformanceMode::Auto => low_end,
            PerformanceMode::On => true,
            PerformanceMode::Off => false,
        }
    }
    /// Resolves the active touchpad gesture mode, honoring legacy `touchpad_gestures` when `touchpad_mode` is `Auto`.
    pub fn effective_touchpad_mode(&self, permanent_active: bool) -> TouchpadMode {
        match self.touchpad_mode {
            TouchpadMode::Auto => match self.touchpad_gestures {
                Some(true) => TouchpadMode::Smooth,
                Some(false) => TouchpadMode::Off,
                None => if permanent_active { TouchpadMode::Smooth } else { TouchpadMode::Off },
            },
            mode => mode,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Three and four fingers on a precision touchpad. Not chosen: only where Windows has no gestures of its own, in Permanent mode.
    pub touchpad_gestures: Option<bool>,
    /// How 3/4-finger touchpad gestures behave: `Auto` (legacy), `Smooth`, `Windows`, `Custom`, or `Off`.
    pub touchpad_mode: TouchpadMode,
    /// Per-gesture action mapping used when `touchpad_mode == TouchpadMode::Custom`.
    pub touchpad_custom: TouchpadCustom,
    /// Invert 3/4-finger swipe directions (Left/Right and Up/Down).
    pub touchpad_invert: bool,
    /// Performance mode (`Auto`, `On`, or `Off`) for low-end devices.
    pub performance_mode: PerformanceMode,
    /// Folders and Win+E open the file manager in here.
    #[serde(alias = "own_apps")]
    pub own_files: bool,
    /// Ctrl+Shift+Esc and Ctrl+Alt+Del open the task manager in here.
    pub smooth_snip: Option<bool>,
    pub own_tasks: bool,
    /// A right click on the desktop opens the menu in here, and Ctrl+V there copies with us.
    pub own_desktop: bool,
    /// Alt+Space opens the quick search.
    pub find_key: bool,
    pub settings_key: u8,
    pub clock: Clock,
    pub show_seconds: bool,
    pub clock_format: String,
    pub week_starts_monday: bool,
    pub account_picture: bool,
    /// New versions are fetched and put in place without a question.
    pub updates: bool,
    pub welcomed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// Keep frosted glass blur active even when Windows Transparency effects are disabled.
    pub force_glass: bool,
    /// How round the corners of islands, buttons, panels, menus and windows are, in per cent. At 0 they are square.
    pub corners: f32,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub parts: PartsStyle,
    pub genie: bool,
    pub marquee: bool,
    pub album_colour: bool,
}

/// The button for the desktop: among the others, or in a corner of the screen, at the start or the end of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DesktopAt {
    Row,
    Start,
    End,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands. See `floats`.
    pub floating_panels: bool,
    /// The islands stay where they are: the pill does not move, and one that grows moves only those outside of it.
    pub locked: bool,
    /// Every island on the bar is as tall as the tallest one.
    pub same_height: bool,
    /// The islands of a horizontal bar sit in one continuous glass dock with thin dividers.
    pub merged_dock: bool,
    pub hide: Hide,
    pub backing: Backing,
    /// The edge lights up where the pointer touches it to bring the bar back.
    pub edge_glow: bool,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub work_area_gap: u8,
    pub edge_gap: u8,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub hide_idle_pill: bool,
    pub hide_idle_music: bool,
    /// Music island keeps one steady width instead of hugging the current lyric or title.
    pub pill_fixed: bool,
    /// Width of the music island in fixed mode, in interface units.
    pub pill_fixed_w: f32,
    /// The music island sings the current timed lyric line while a song plays.
    pub lyrics_on_pill: bool,
    pub visualizer: bool,
    pub visualizer_style: VisualizerStyle,
    /// File stem (without `.json`) of the active custom visualizer theme in `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\`.
    pub visualizer_custom: String,
    /// Folder name of the icon theme pack in `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes`; empty: the original Windows icons.
    pub icon_theme: String,
    pub yt_music_widget: bool,
    pub battery: BatteryLook,
    pub disk: DiskShows,
    /// Where the button for the desktop stands, once that has been said. See `desktop_at`.
    pub show_desktop: Option<DesktopAt>,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_on_left: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub start_folders: BTreeMap<String, String>,
    pub start_pins: Option<crate::start::StartPins>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    pub all_tray_icons: bool,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const PILL_W_MIN: f32 = 150.0;
    pub const PILL_W_MAX: f32 = 260.0;
    pub const GAP_MAX: u8 = 32;

    /// Width of the music island's text block: `measured` clamped to its own range in dynamic
    /// mode, or the chosen steady width in fixed mode.
    pub fn music_pill_width(&self, measured: f32, dynamic_min: f32, dynamic_max: f32) -> f32 {
        if self.pill_fixed {
            let w = if self.pill_fixed_w.is_finite() { self.pill_fixed_w } else { 248.0 };
            w.clamp(Self::PILL_W_MIN, Self::PILL_W_MAX)
        } else {
            measured.clamp(dynamic_min, dynamic_max)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Custom Start menu size `(width, height)`, resized from its edges.
    pub start_size: Option<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            touchpad_gestures: None,
            touchpad_mode: TouchpadMode::Auto,
            touchpad_custom: TouchpadCustom::default(),
            touchpad_invert: false,
            performance_mode: PerformanceMode::Auto,
            own_files: true,
            smooth_snip: None,
            own_tasks: true,
            own_desktop: true,
            find_key: true,
            settings_key: 0,
            clock: Clock::Auto,
            show_seconds: false,
            clock_format: String::new(),
            week_starts_monday: true,
            account_picture: true,
            updates: true,
            welcomed: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            force_glass: false,
            corners: 100.0,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            parts: PartsStyle::Default,
            genie: false,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Bar {
    /// Whether panels open beside the bar and leave the islands where they are. Next to an upright one they always do: it
    /// is too narrow to grow into one.
    pub fn floats(&self) -> bool {
        self.floating_panels || self.edge.upright()
    }
}
impl Bar {
    /// At the end of the row it goes to the corner, where Windows has its own, unless another place was chosen.
    pub fn desktop_at(&self) -> DesktopAt {
        self.show_desktop.unwrap_or(if self.order.last() == Some(&Island::ShowDesktop) { DesktopAt::End } else { DesktopAt::Row })
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Pill, Apps, Status, ShowDesktop, Wallpaper],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            locked: false,
            same_height: false,
            merged_dock: false,
            hide: Hide::Never,
            backing: Backing::Off,
            edge_glow: true,
            reserve_space: true,
            work_area_gap: 8,
            edge_gap: 8,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            hide_idle_pill: false,
            hide_idle_music: false,
            pill_fixed: false,
            pill_fixed_w: 248.0,
            lyrics_on_pill: true,
            visualizer: false,
            visualizer_style: VisualizerStyle::Glow,
            visualizer_custom: String::new(),
            icon_theme: String::new(),
            yt_music_widget: false,
            battery: BatteryLook::Classic,
            show_desktop: None,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_on_left: false,
            start_folders: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            all_tray_icons: false,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, start_size: None }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(mut t) = text.parse::<toml::Table>() else { return Config::default() };
        // An island that is no more must not cost the order of the others.
        if let Some(order) = t.get_mut("bar").and_then(|b| b.get_mut("order")).and_then(|o| o.as_array_mut()) {
            order.retain(|i| i.as_str() != Some("ai"));
        }
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let format = crate::bar_clock::pattern(&self.general.clock_format);
        if format != self.general.clock_format {
            self.general.clock_format = format.to_owned();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.look.corners = if self.look.corners.is_finite() { self.look.corners.clamp(0.0, 100.0).round() } else { 100.0 };
        if let Some(pins) = &mut self.bar.start_pins {
            pins.adopt(&std::mem::take(&mut self.bar.start_folders));
            pins.repair();
        }
        self.bar.work_area_gap = self.bar.work_area_gap.min(Bar::GAP_MAX);
        self.bar.edge_gap = self.bar.edge_gap.min(Bar::GAP_MAX);
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        self.bar.pill_fixed_w = if self.bar.pill_fixed_w.is_finite() { self.bar.pill_fixed_w.clamp(Bar::PILL_W_MIN, Bar::PILL_W_MAX).round() } else { 248.0 };
        self.bar.icon_theme = self.bar.icon_theme.trim().to_string();
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn music_pill_dynamic_hugs_text_and_fixed_keeps_its_width() {
        let mut b = Bar::default();
        assert!(!b.pill_fixed && b.lyrics_on_pill);
        assert_eq!(b.music_pill_width(120.0, 56.0, 190.0), 120.0);
        assert_eq!(b.music_pill_width(20.0, 56.0, 190.0), 56.0);
        assert_eq!(b.music_pill_width(400.0, 96.0, 260.0), 260.0);
        b.pill_fixed = true;
        assert_eq!(b.music_pill_width(20.0, 56.0, 190.0), 248.0);
        b.pill_fixed_w = 999.0;
        assert_eq!(b.music_pill_width(20.0, 56.0, 190.0), Bar::PILL_W_MAX);
        b.pill_fixed_w = 10.0;
        assert_eq!(b.music_pill_width(20.0, 56.0, 190.0), Bar::PILL_W_MIN);
        let c = Config::parse("[bar]\npill_fixed = true\npill_fixed_w = 180.0\nlyrics_on_pill = false\n");
        assert!(c.bar.pill_fixed && !c.bar.lyrics_on_pill);
        assert_eq!(c.bar.pill_fixed_w, 180.0);
        assert_eq!(Config::parse("[bar]\npill_fixed = true\npill_fixed_w = 9999.0").bar.pill_fixed_w, Bar::PILL_W_MAX);
        assert_eq!(Config::parse("[bar]\npill_fixed = true\npill_fixed_w = \"wide\"").bar.pill_fixed_w, 248.0);
        assert!(Config::parse("[bar]\npill_fixed = false").bar.lyrics_on_pill);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn merged_dock_is_off_by_default_and_round_trips() {
        let c = Config::default();
        assert!(!c.bar.merged_dock);
        assert!(!Config::parse("[bar]\nsame_height = true").bar.merged_dock);
        let on = Config::parse("[bar]\nmerged_dock = true");
        assert!(on.bar.merged_dock);
        assert_eq!(Config::parse(&toml::to_string_pretty(&on).unwrap()), on);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::Tray);
        assert_eq!(c.bar.desktop_at(), DesktopAt::Row);
        c.bar.show_desktop = Some(DesktopAt::Start);
        assert_eq!(c.bar.desktop_at(), DesktopAt::Start);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn bar_gaps_are_independent_and_old_settings_keep_the_edge_default() {
        let old = Config::parse("[bar]\nwork_area_gap = 19");
        assert_eq!((old.bar.edge_gap, old.bar.work_area_gap), (8, 19));
        let changed = Config::parse("[bar]\nedge_gap = 24\nwork_area_gap = 0");
        assert_eq!((changed.bar.edge_gap, changed.bar.work_area_gap), (24, 0));
        assert_eq!(Config::parse("[bar]\nedge_gap = 240").bar.edge_gap, Bar::GAP_MAX);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
        assert_eq!(Config::parse("[bar]\norder = [\"apps\", \"ai\", \"cpu\", \"status\", \"pill\"]").bar.order, [Island::Apps, Island::Cpu, Island::Status, Island::Pill]);
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn yt_music_widget_defaults_off_and_parses() {
        assert!(!Config::default().bar.yt_music_widget);
        let c = Config::parse("[bar]\nyt_music_widget = true\n");
        assert!(c.bar.yt_music_widget);
    }
}
