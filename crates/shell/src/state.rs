//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::start::{Folder, StartPins, Tile};
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use serde::{Deserialize, Serialize};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    /// The clock and calendar, opened from the date and time in the status island.
    Clock,
    Start,
    StartFolder(u32),
    /// The quick search in the upper part of the screen.
    Find,
    /// Native YouTube Music widget.
    Music,
    /// The synced lyrics of what is playing, in a small sheet over the music island.
    Lyrics,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    StartFolder(u32),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    /// The languages to choose from.
    Language,
    /// The visualizer styles to choose from.
    VizStyle,
    /// The custom visualizer themes found in the visualizers folder.
    VizCustom,
    /// The icon theme packs found in the icon-themes folder.
    IconTheme,
    Start,
    Net,
    Sound,
    Battery,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
    /// A paired device, by its name.
    Bluetooth(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 10] = [Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Feeds, Page::Privacy, Page::About];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    FolderName,
    Search,
    Todo,
    Agenda,
    WifiPassword,
    Town,
    Github,
    Calendar,
    Name,
    ClockFormat,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
    Wallhaven,
    Music,
    /// The YouTube cookie header pasted into the music panel's sign-in card.
    YtCookie,
    /// The search in the settings.
    Find,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MusicTab {
    #[default]
    Home,
    Results,
    Queue,
    History,
    Playlist,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WallTab {
    #[default]
    Local,
    Wallhaven,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WallSort {
    #[default]
    Toplist,
    Latest,
    Hot,
}
impl WallSort {
    pub fn param(self) -> &'static str {
        match self {
            WallSort::Toplist => "toplist",
            WallSort::Latest => "date_added",
            WallSort::Hot => "hot",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    Corners,
    IconSize,
    WorkAreaGap,
    EdgeGap,
    PillWidth,
}

/// Steps of the YouTube Music cookie sign-in shown in Settings and the music panel.
pub enum YtAuth {
    /// Background work: checking a pasted cookie with YouTube or signing out.
    Working(String),
    Failed(String),
}

/// A song played on YouTube Music, kept locally for the Music panel's History tab.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct YtHistoryEntry {
    pub uri: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub duration_ms: u32,
    /// Unix time in milliseconds when it started playing.
    #[serde(default)]
    pub played_at: u64,
}

/// How many played songs the History tab keeps.
pub const YT_HISTORY_MAX: usize = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    StartTile(Tile),
    EditFolder(u32),
    Ungroup(u32),
    Group(String, Tile),
    MoveOut(u32, String),
    StartView,
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    OpenPlayer,
    Media(os::media::Cmd),
    Timer(i64),
    /// So many seconds more or less on the timer about to be started.
    TimerPick(i64),
    /// Show or hide the hours, minutes and seconds of that timer.
    TimerExact,
    /// Set how long focus lasts, or be done with it.
    FocusLength,
    /// A column of those, in steps of so many seconds: the wheel turns it.
    TimerUnit(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    /// Its address as a code for the camera of a phone, or not any more.
    StashQr(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    /// Connect the paired audio device of this name, or let it go.
    Link(String, bool),
    /// Play through this connected device.
    Prefer(String),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    WallhavenSet(String, String),
    WallTab(WallTab),
    WallSort(WallSort),
    WallMore,
    ToggleLyrics,
    MusicPlay(String),
    MusicCmd(&'static str),
    MusicStop,
    MusicCheck,
    MusicInstall,
    BarMusicExpand,
    VizReload,
    VizOpenFolder,
    IconThemeReload,
    IconThemeOpenFolder,
    IconThemeGet(String),
    AboutTip(usize),
    YtSearch,
    YtOpenSearch(String),
    YtPlay(String, Option<String>),
    YtToggle,
    YtNext,
    YtPrev,
    YtStop,
    YtQueue(String),
    YtSkipTo(String),
    YtTab(MusicTab),
    /// Jump the current track to this many seconds (lyric row or sheet seek bar).
    SeekTo(f64),
    /// Restart the track when it is past a few seconds, else go to the previous song.
    LyricsPrev,
    /// Pin or unpin the lyric sheet from its header chip.
    LyricsPin,
    /// Open the cookie paste card in the music panel (also from Settings).
    YtCookieOpen,
    /// Send the pasted cookie header to `sign_in_with_cookie`.
    YtCookieApply,
    /// Close the cookie paste card without changing the saved sign-in.
    YtCookieClose,
    /// Show or hide the account sheet in the music panel.
    YtAccountOpen,
    YtAccountClose,
    /// Forget the locally kept YouTube Music history.
    YtHistoryClear,
    /// Cancel the background cookie sign-in or sign-out.
    YtAuthCancel,
    YtSignOut,
    YtRefresh,
    /// Close the YouTube Music service (yt-dlp and mpv) from the music panel, with a confirmation.
    YtServiceAsk,
    YtServiceCancel,
    YtServiceEnd,
    YtStartService,
    /// Clicking the music island: pin the lyric sheet that was only being pointed at, or let it go.
    LyricsPeek,
    Ocr,
    CleanTemp,
    TossWindow(isize),
    ScreenDay(i64),
    Url(String),
    /// A line as for the Run window, and whether as administrator.
    Run(String, bool),
    /// Our file manager and task manager, or those of Windows.
    Files,
    Tasks,
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    /// Copy the program to the user's programs, and go on from there.
    Install,
    /// Be the shell of Windows from the next sign-in on, or not any more.
    Permanent(bool),
    PermanentLater,
    Space(crate::parts::Space),
    /// Archives open in the built-in file manager, or in the program Windows has for them.
    OwnZip(bool),
    /// Ends what runs in the background for nothing.
    Clean,
    ColorPicker,
    /// Look for a new version, or put the one that is ready in place.
    Update,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}
impl Pill {
    /// Whether it is there only for a moment.
    fn passes(&self) -> bool {
        matches!(self, Pill::Volume | Pill::Toast | Pill::Shot | Pill::Code)
    }
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    /// The program behind a player, as long as we run: it can be started again after its window was closed.
    pub player_files: HashMap<String, String>,
    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    /// Seconds the timer of the home panel would run.
    pub timer_pick: i64,
    pub timer_exact: bool,
    /// The timer card sets the length of focus.
    pub focus_set: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub brightness_hint: Option<f32>,
    /// How long its line is right now, on the way there.
    pub brightness_shown: f32,
    /// The letter that was typed last: its field, its place at the end of the text, and a number of its own.
    pub typed: Option<(Field, usize, u32)>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub github: Vec<(Date, u8, u32)>,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub wallhaven: Vec<crate::jobs::WallItem>,
    pub wall_tab: WallTab,
    pub wall_sort: WallSort,
    pub wall_page: u32,
    pub wall_loading: bool,
    pub wall_more: bool,
    pub lyrics_on: bool,
    pub lyrics_key: String,
    pub lyrics: Vec<crate::jobs::LyricLine>,
    /// The lookup for `lyrics_key` is still on its way.
    pub lyrics_pending: bool,
    /// The lyric sheet was pinned by a click rather than opened by hovering.
    pub lyrics_pinned: bool,
    pub music_deps: Option<(bool, bool)>,
    pub music_installing: bool,
    pub bar_music_open: bool,
    /// Custom JSON visualizer themes from `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`.
    pub custom_vizs: Vec<(String, smooth_core::visualizer::CustomViz)>,
    /// Skipped theme files and why they were not valid (`file name`, reason).
    pub custom_viz_errors: Vec<(String, String)>,
    /// Icon theme packs found in `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes`.
    pub icon_themes: smooth_core::icontheme::Themes,
    /// Icon theme folders that could not be used (`folder name`, reason).
    pub icon_theme_errors: Vec<(String, String)>,
    /// Pack download in progress: `(catalog id, status line)`.
    pub icon_pack_progress: Option<(String, String)>,
    /// Bumped on reload so the overlay rebuilds the active custom theme.
    pub viz_version: u64,
    pub about_tip: Option<usize>,
    pub yt_tab: MusicTab,
    pub yt_results: Vec<lastwave_core::catalog::Track>,
    pub yt_track: Option<lastwave_core::player::CurrentTrack>,
    pub yt_cover: Option<(String, Rc<Bitmap>, Option<Color>)>,
    pub yt_playing: bool,
    pub yt_position_ms: u32,
    pub yt_duration_ms: u32,
    pub yt_pos_at: Instant,
    pub yt_queue_uris: Vec<String>,
    pub yt_queue: Vec<lastwave_core::catalog::Track>,
    pub yt_lyrics: Option<lastwave_core::lyrics::Lyrics>,
    /// The track whose lyrics were last asked for (whether or not any were found).
    pub yt_lyrics_uri: String,
    /// The lookup for `yt_lyrics_uri` is still on its way.
    pub yt_lyrics_pending: bool,
    pub yt_loading: bool,
    pub yt_searching: bool,
    pub yt_error: Option<String>,
    /// YouTube Music Home feed (Quick dial shortcuts and shelves).
    pub yt_home: Option<lastwave_core::home::Home>,
    pub yt_home_loading: bool,
    /// Songs played this session, newest first, for the Home panel's Recent songs.
    pub yt_recent: Vec<lastwave_core::catalog::Track>,
    /// Signed-in YouTube Music account, when there is one.
    pub yt_user: Option<crate::music::YtUser>,
    /// Whether the saved sign-in has been looked up this session.
    pub yt_account_checked: bool,
    /// Library counts of the signed-in account.
    pub yt_library: Option<crate::music::YtLibrary>,
    /// Cookie sign-in or sign-out in progress, or the last failure.
    pub yt_auth: Option<YtAuth>,
    /// The music panel's cookie paste card is showing in place of the tabs.
    pub yt_cookie_open: bool,
    /// The music panel's account sheet is showing in place of the tabs.
    pub yt_account_open: bool,
    /// Recently played songs, newest first, kept in `yt_history.json`.
    pub yt_history: Vec<YtHistoryEntry>,
    /// Library playlists of the signed-in account; `None` until loaded.
    pub yt_playlists: Option<Vec<lastwave_core::catalog::PlaylistInfo>>,
    pub yt_playlists_loading: bool,
    pub yt_playlists_error: Option<String>,
    /// The music panel's "End YouTube Music service?" confirmation is showing.
    pub yt_close_ask: bool,
    /// The YouTube Music engine was closed from the panel and stays off until asked for.
    pub yt_service_stopped: bool,
    /// Bumped for each sign-in attempt so answers of an older attempt are ignored.
    pub yt_auth_seq: u64,
    /// Stops the background sign-in thread when the user cancels.
    pub yt_auth_cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub start_folder: Option<u32>,
    pub pin_drag: Option<smooth_core::start::Drag>,
    pub start_grid: bool,
    pub held: Vec<(isize, f32)>,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    /// Which of them is shown as a code for a phone.
    pub qr: Option<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub wifi_spin: f32,
    pub wifi_spin_until: Option<Instant>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub autostart: bool,
    /// This is the copy that `--install` made.
    pub installed: bool,
    pub permanent: Permanent,
    pub low_end: bool,
    pub own_zip: bool,
    /// Cleaning up (`None`), or the memory that gave.
    pub freed: Option<Option<u64>>,
    pub update: crate::update::Stage,
}

/// Smooth Desktop instead of Explorer, for good.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Permanent {
    /// Set up in Windows.
    pub on: bool,
    /// So it is in this session. That follows with the next sign-in.
    pub active: bool,
    /// Windows is asking for permission, or it is being done.
    pub busy: bool,
    /// The question to sign out has been put off.
    pub later: bool,
}
impl Permanent {
    /// What makes no sense without Explorer is not shown: to quit, to start with Windows, and to take its place in parts.
    pub fn fixed(self) -> bool {
        self.on || self.active
    }
    pub fn asks(self) -> bool {
        self.on != self.active && !self.busy && !self.later
    }
}

impl State {
    pub fn perf(&self) -> bool {
        self.cfg.general.is_performance(self.low_end)
    }
    /// The settings as they count: without Explorer there is nobody else for its work.
    pub fn general(&self) -> smooth_core::config::General {
        let g = self.cfg.general.clone();
        if self.permanent.active { smooth_core::config::General { replace_taskbar: true, own_files: true, own_tasks: true, own_desktop: false, ..g } } else { g }
    }
    /// What to call the user: the name from the settings, else the one Windows knows.
    pub fn name(&self) -> &str {
        Some(self.cfg.general.name.trim()).filter(|n| !n.is_empty()).unwrap_or(&self.user)
    }
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            player_files: HashMap::new(),
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            timer_pick: 600,
            timer_exact: false,
            focus_set: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            brightness_hint: None,
            brightness_shown: 0.0,
            typed: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            github: vec![],
            wallpaper: None,
            wallpapers: vec![],
            wallhaven: vec![],
            wall_tab: WallTab::Local,
            wall_sort: WallSort::Toplist,
            wall_page: 1,
            wall_loading: false,
            wall_more: true,
            lyrics_on: false,
            lyrics_key: String::new(),
            lyrics: vec![],
            lyrics_pending: false,
            lyrics_pinned: false,
            music_deps: None,
            music_installing: false,
            bar_music_open: false,
            custom_vizs: vec![],
            custom_viz_errors: vec![],
            icon_themes: Default::default(),
            icon_theme_errors: vec![],
            icon_pack_progress: None,
            viz_version: 0,
            about_tip: None,
            yt_tab: MusicTab::Home,
            yt_results: vec![],
            yt_track: None,
            yt_cover: None,
            yt_playing: false,
            yt_position_ms: 0,
            yt_duration_ms: 0,
            yt_pos_at: Instant::now(),
            yt_queue_uris: vec![],
            yt_queue: vec![],
            yt_lyrics: None,
            yt_lyrics_uri: String::new(),
            yt_lyrics_pending: false,
            yt_loading: false,
            yt_searching: false,
            yt_error: None,
            yt_home: None,
            yt_home_loading: false,
            yt_recent: vec![],
            yt_user: None,
            yt_account_checked: false,
            yt_library: None,
            yt_auth: None,
            yt_cookie_open: false,
            yt_account_open: false,
            yt_history: vec![],
            yt_playlists: None,
            yt_playlists_loading: false,
            yt_playlists_error: None,
            yt_close_ask: false,
            yt_service_stopped: false,
            yt_auth_seq: 0,
            yt_auth_cancel: None,
            recent: vec![],
            timer: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            start_folder: None,
            pin_drag: None,
            start_grid: false,
            held: vec![],
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            qr: None,
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            wifi_spin: 0.0,
            wifi_spin_until: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            autostart: false,
            installed: false,
            permanent: Permanent::default(),
            low_end: smooth_platform::util::is_low_end_device(),
            own_zip: true,
            freed: None,
            update: Default::default(),
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn bar_clock(&self, format: &str) -> String {
        smooth_core::bar_clock::display(self.now, self.h24(), self.cfg.general.show_seconds, format)
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    pub fn yt_now_ms(&self) -> u32 {
        if self.yt_playing {
            let elapsed = self.yt_pos_at.elapsed().as_millis() as u32;
            let pos = self.yt_position_ms.saturating_add(elapsed);
            if self.yt_duration_ms > 0 { pos.min(self.yt_duration_ms) } else { pos }
        } else {
            self.yt_position_ms
        }
    }
    pub fn music_playing(&self) -> bool {
        self.yt_playing || self.track.as_ref().is_some_and(|t| t.playing)
    }
    /// Something is on the music island: a track, or YouTube Music still loading one.
    pub fn music_present(&self) -> bool {
        self.yt_track.is_some() || self.yt_loading || self.track.is_some()
    }
    /// Re-read custom themes from `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`, keeping skipped files as errors.
    pub fn reload_custom_vizs(&mut self) {
        let dir = smooth_platform::util::data_dir().join("visualizers");
        smooth_core::visualizer::ensure_example(&dir);
        let (themes, errors) = smooth_core::visualizer::scan(&dir);
        self.custom_vizs = themes;
        self.custom_viz_errors = errors;
    }
    /// Re-read icon theme packs from `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes`, keeping broken folders as errors.
    pub fn reload_icon_themes(&mut self) {
        let dir = smooth_platform::util::data_dir().join("icon-themes");
        let _ = std::fs::create_dir_all(&dir);
        let (themes, errors) = smooth_core::icontheme::Themes::scan(&dir);
        self.icon_themes = themes;
        self.icon_theme_errors = errors;
    }
    /// The chosen custom visualizer, or the first valid theme when the saved id is missing.
    pub fn active_custom_viz(&self) -> Option<&(String, smooth_core::visualizer::CustomViz)> {
        self.custom_vizs
            .iter()
            .find(|(id, _)| *id == self.cfg.bar.visualizer_custom)
            .or_else(|| self.custom_vizs.first())
    }
    pub fn music_hub_active(&self) -> bool {
        self.cfg.bar.yt_music_widget || self.cfg.bar.order.contains(&Island::Music)
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    /// The app that starts this file, given only by its name.
    pub fn program(&self, name: &str) -> Option<String> {
        let same = |p: &str| p.contains('\\') && p.rsplit('\\').next().is_some_and(|f| f.eq_ignore_ascii_case(name));
        self.apps.iter().find(|a| same(&a.target)).map(|a| a.id.clone())
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// What is pinned in Start: the user's choice, or else the pins of the taskbar.
    pub fn start_pins(&self) -> StartPins {
        self.cfg.bar.start_pins.clone().unwrap_or_else(|| {
            let mut pins = StartPins::from_bar(self.pins());
            pins.adopt(&self.cfg.bar.start_folders);
            pins
        })
    }
    pub fn start_folder(&self) -> Option<Folder> {
        self.start_pins().folder(self.start_folder?).cloned()
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    /// Whether the pill of an upright bar lies down over the windows, to say all of what is there only for a moment. What
    /// goes on for longer is a sign and a number.
    pub fn pill_lies(&self) -> bool {
        self.cfg.bar.edge.upright() && self.pill().passes()
    }
    pub fn pill(&self) -> Pill {
        self.pill_of(true)
    }
    /// What goes on for longer, under whatever has just come in.
    pub fn pill_rest(&self) -> Pill {
        self.pill_of(false)
    }
    fn pill_of(&self, passing: bool) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if !passing {
            return self.lasting();
        }
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else {
            self.lasting()
        }
    }
    fn lasting(&self) -> Pill {
        if self.timer.is_some() {
            Pill::Timer
        } else if !self.music_hub_active() && self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if !self.music_hub_active() && self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_chosen_name_goes_before_that_of_windows() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.user = "Ada Nowak".into();
        assert_eq!(st.name(), "Ada Nowak");
        st.cfg.general.name = "Ola".into();
        assert_eq!(st.name(), "Ola");
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
