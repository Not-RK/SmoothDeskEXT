//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use smooth_core::start::{StartPins, Tile};
use smooth_core::config::Island;
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::toast::Click;
use smooth_core::{quickadd, Rect};
use smooth_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

/// The window of an app that comes after the one in use: the one at the very back, so that clicking again goes through all of them.
fn after(windows: &[isize], active: isize) -> isize {
    windows.iter().rev().copied().find(|h| *h != active).unwrap_or(active)
}

impl App {
    /// Re-read the icon-theme folder, apply the chosen pack and drop every picture/art of the old one.
    pub(crate) fn refresh_icon_theme(&mut self) {
        self.st.reload_icon_themes();
        crate::icons::set_theme(&self.st.cfg.bar.icon_theme, &self.st.icon_themes);
        self.gfx.shared.set_glyph_theme(Some(Box::new(crate::icons::glyph_art)));
        self.st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
        self.st.wanted.borrow_mut().clear();
        self.dirty |= topic::ALL;
    }
    /// A pack download reports progress or ends.
    pub(crate) fn icon_pack_msg(&mut self, m: crate::themes::IconPackMsg) {
        use crate::themes::IconPackMsg;
        match m {
            IconPackMsg::Progress(id, text) => {
                self.st.icon_pack_progress = Some((id, text));
                self.dirty |= topic::ALL;
            }
            IconPackMsg::Done(id, res) => {
                self.st.icon_pack_progress = None;
                match res {
                    Ok(()) => {
                        self.st.reload_icon_themes();
                        let name = smooth_core::icontheme::pack(&id).map(|p| p.name.to_string()).unwrap_or_else(|| id.clone());
                        if self.st.icon_themes.get(&id).is_some() && self.st.cfg.bar.icon_theme != id {
                            let want = id.clone();
                            self.set(move |c| c.bar.icon_theme = want.clone());
                            self.say("Icon themes", &format!("{name} installed and applied"));
                        } else {
                            self.refresh_icon_theme();
                            self.say("Icon themes", &format!("{name} installed - pick it under Appearance > Icons"));
                        }
                    }
                    Err(e) => {
                        self.refresh_icon_theme();
                        self.say("Icon themes", &format!("Download failed: {e}"));
                    }
                }
                self.dirty |= topic::ALL;
            }
        }
    }
    /// Windows asks for permission, and what has to be done takes a moment.
    fn permanent(&mut self, on: bool) {
        self.st.permanent.busy = true;
        self.dirty |= topic::VIEW;
        let link = self.link.clone();
        util::thread("permanent", move || {
            use crate::permanent::{ask, back, Outcome};
            // The way back needs no question, as long as its task is there.
            let result = if !on && back() { Outcome::Done } else { ask(on) };
            if on && matches!(result, Outcome::Done) { rust_explorer::capture_windows_layout(); }
            link.send(crate::jobs::Msg::Permanent(result));
        });
    }
    pub fn permanent_done(&mut self, done: crate::permanent::Outcome) {
        let p = &mut self.st.permanent;
        (p.on, p.busy, p.later) = (crate::permanent::chosen(), false, false);
        self.st.autostart = crate::install::autostart();
        self.dirty |= topic::VIEW;
        if done != crate::permanent::Outcome::Done {
            self.say(tr("Permanent mode"), done.text());
        }
        // The question of Windows has closed the settings. What comes next stands there.
        if !matches!(self.panel(), Some(What::Settings(_))) {
            self.open(What::Settings(Page::General), None, None);
        }
        // What the bar takes only for as long as it runs may have been undone with the rest.
        self.take_over();
    }
    pub fn show_desktop(&mut self) {
        self.close(false);
        if self.st.permanent.active {
            util::thread("desktop", winrust_common::desktop::toggle);
        } else if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // Custom themes are re-read whenever the picker opens, so edits to JSON files
                // show up without needing the Reload button.
                if m == Menu::VizCustom {
                    self.st.reload_custom_vizs();
                    self.st.viz_version = self.st.viz_version.wrapping_add(1);
                    self.dirty |= topic::VIEW | topic::MEDIA;
                }
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                if matches!(w, What::Settings(Page::Home | Page::Bar)) && self.st.music_deps.is_none() {
                    crate::jobs::check_music_deps(&self.link);
                }
                if matches!(w, What::Settings(Page::Bar)) {
                    self.yt_fetch_account(false);
                }
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floats() && panel_owner(&w).is_some() || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),
            // Clicking the music island pins the lyric sheet that hovering only peeks at, or lets a pinned one go.
            Act::LyricsPeek => {
                if self.panel() == Some(&What::Lyrics) && !self.soft {
                    self.close(true);
                } else {
                    self.st.lyrics_pinned = true;
                    self.open(What::Lyrics, Some(at.monitor), Some(at.from));
                }
            }

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartView => {
                self.st.start_grid = !self.st.start_grid;
                self.dirty |= topic::VIEW;
            }
            Act::StartPin(id, on) => self.arrange(|p| p.set_pin(&id, on)),
            Act::StartTile(Tile::App(id)) => self.launch(id, false),
            Act::StartTile(Tile::Folder(id)) => self.show_folder(Some(id)),
            Act::EditFolder(id) => {
                self.show_folder(Some(id));
                let Some(f) = self.st.start_folder() else { return };
                let mut name = TextBox::new(&f.name);
                name.select_all();
                self.st.drafts.insert(Field::FolderName, name);
                self.set_field(Some(Field::FolderName));
            }
            Act::Ungroup(id) => self.arrange(|p| p.ungroup(id)),
            Act::Group(app, with) => self.arrange(|p| {
                p.group(&Tile::App(app), &with, "New folder");
            }),
            Act::MoveOut(id, app) => self.arrange(|p| {
                p.move_out(id, &app);
            }),
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    self.genie_window(h, at.monitor, wins::close);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                self.genie_window(h, at.monitor, wins::close);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::OpenPlayer => self.open_player(),
            Act::Media(c) => {
                let smooth_music = self.st.track.as_ref().is_some_and(|t| t.app == "SmoothMusic");
                if smooth_music {
                    if c == media::Cmd::Toggle {
                        crate::jobs::music_cmd(&self.link, "pause");
                    }
                    return;
                }
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::TimerPick(by) if self.st.focus_set => {
                self.set(|c| c.home.focus_minutes += by.signum());
                self.dirty |= topic::TIMER;
            }
            Act::FocusLength => {
                self.st.focus_set = !self.st.focus_set;
                self.dirty |= topic::TIMER | topic::VIEW;
            }
            Act::TimerPick(by) => {
                self.st.timer_pick = (self.st.timer_pick + by).clamp(1, 24 * 3600 - 1);
                self.dirty |= topic::TIMER;
            }
            Act::TimerExact => {
                self.st.timer_exact = !self.st.timer_exact;
                self.dirty |= topic::TIMER | topic::VIEW;
            }
            Act::TimerUnit(_) => {}
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashQr(id) => {
                let on = self.st.qr != Some(id);
                if !matches!(self.panel(), Some(What::Clips)) {
                    self.open(What::Clips, Some(at.monitor), None);
                }
                if let Some(i) = self.st.clips.iter().position(|c| *c == id) {
                    self.st.selected = i;
                }
                self.st.qr = on.then_some(id);
                self.dirty |= topic::LISTS | topic::SEARCH;
            }
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                if let Some(link) = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { click: Some(Click::Open(l)), .. }) => self.act(Act::Url(l), at),
                    Some(n) if n.click.is_some() && !n.aumid.is_empty() => self.hand_over(n),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => {
                self.after(Tick::Rescan, 0);
                self.st.wifi_spin = 0.0;
                self.st.wifi_spin_until = Some(Instant::now() + Duration::from_millis(1000));
                self.after(Tick::Spin, 33);
                self.dirty |= topic::NET;
            }
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Link(name, on) => {
                self.st.net.linking = Some(name.clone());
                let _ = self.to.net.send(net::Cmd::Link(name, on));
                self.dirty |= topic::NET;
            }
            Act::Prefer(name) => {
                let _ = self.to.net.send(net::Cmd::Prefer(name));
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            // Its program can only be opened; see `stand_in`.
            Act::Tray(i) if self.st.tray.get(i).is_some_and(|t| t.stand_in.is_some()) => {
                if let Some(exe) = self.st.tray[i].stand_in.clone() {
                    self.close(false);
                    util::thread("open", move || {
                        util::open(&exe);
                    });
                }
            }
            Act::TrayMenu(i) if self.st.tray.get(i).is_some_and(|t| t.stand_in.is_some()) => {
                let t = &self.st.tray[i];
                let pid = tray::owner_pid(t);
                let menu = Menu::Tray((pid != 0).then_some(pid), t.pin_key.clone());
                self.act(Act::Open(What::Menu(menu)), at);
            }
            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::WallhavenSet(id, url) => crate::jobs::download_wallpaper(&self.link, id, url),
            Act::WallTab(tab) => {
                self.st.wall_tab = tab;
                if tab == WallTab::Wallhaven && self.st.wallhaven.is_empty() && !self.st.wall_loading {
                    self.st.wall_loading = true;
                    self.st.wall_page = 1;
                    crate::jobs::wallhaven(&self.link, self.st.draft(Field::Wallhaven).to_string(), self.st.wall_sort.param(), 1, false);
                }
                self.dirty |= topic::WALL;
            }
            Act::WallSort(sort) => {
                if self.st.wall_sort != sort {
                    self.st.wall_sort = sort;
                    self.st.wall_page = 1;
                    self.st.wall_more = true;
                    self.st.wall_loading = true;
                    self.st.wallhaven.clear();
                    crate::jobs::wallhaven(&self.link, self.st.draft(Field::Wallhaven).to_string(), sort.param(), 1, false);
                    self.dirty |= topic::WALL;
                }
            }
            Act::Ocr => crate::jobs::ocr_clipboard(&self.link),
            Act::CleanTemp => crate::jobs::clean_temp(&self.link),
            Act::MusicPlay(q) => crate::jobs::music_play(&self.link, q),
            Act::MusicCmd(cmd) => crate::jobs::music_cmd(&self.link, cmd),
            Act::MusicStop => crate::jobs::music_cmd(&self.link, "stop"),
            Act::MusicCheck => crate::jobs::check_music_deps(&self.link),
            Act::MusicInstall => crate::jobs::install_music_deps(&self.link),
            Act::BarMusicExpand => {
                self.st.bar_music_open ^= true;
                if self.st.bar_music_open {
                    if self.st.music_deps.is_none() {
                        crate::jobs::check_music_deps(&self.link);
                    }
                    self.yt_fetch_account(false);
                }
                self.dirty |= topic::VIEW;
            }
            Act::VizReload => {
                self.st.reload_custom_vizs();
                self.st.viz_version = self.st.viz_version.wrapping_add(1);
                self.dirty |= topic::VIEW | topic::MEDIA;
            }
            Act::VizOpenFolder => {
                self.st.reload_custom_vizs();
                self.st.viz_version = self.st.viz_version.wrapping_add(1);
                self.dirty |= topic::VIEW | topic::MEDIA;
                let path = util::data_dir().join("visualizers").to_string_lossy().into_owned();
                util::thread("open", move || {
                    util::open(&path);
                });
            }
            Act::IconThemeReload => self.refresh_icon_theme(),
            Act::IconThemeGet(id) => {
                if self.st.icon_pack_progress.is_none() {
                    self.st.icon_pack_progress = Some((id.clone(), "Starting download...".to_string()));
                    self.dirty |= topic::ALL;
                    crate::themes::install(&self.link, id);
                }
            }
            Act::IconThemeOpenFolder => {
                self.refresh_icon_theme();
                let path = util::data_dir().join("icon-themes").to_string_lossy().into_owned();
                util::thread("open", move || {
                    util::open(&path);
                });
            }
            Act::AboutTip(i) => {
                self.st.about_tip = if self.st.about_tip == Some(i) { None } else { Some(i) };
                self.dirty |= topic::VIEW;
            }
            Act::YtSearch => self.yt_search(self.st.draft(Field::Music).to_string()),
            Act::YtOpenSearch(q) => {
                self.open(What::Music, None, None);
                self.st.drafts.insert(Field::Music, TextBox::new(&q));
                self.dirty |= topic::EDIT;
                self.yt_search(q);
            }
            Act::YtPlay(ctx, track) => {
                self.st.yt_loading = true;
                self.st.yt_error = None;
                self.dirty |= topic::MEDIA | topic::VIEW;
                if let Some(yt) = self.ensure_yt() {
                    yt.play(ctx, track);
                }
            }
            Act::YtToggle => {
                let has = self.st.yt_track.is_some();
                if let Some(yt) = self.ensure_yt() {
                    yt.toggle(has);
                }
            }
            Act::YtNext => {
                if let Some(yt) = self.ensure_yt() {
                    yt.next();
                }
            }
            Act::YtPrev => {
                if let Some(yt) = self.ensure_yt() {
                    yt.previous();
                }
            }
            Act::YtStop => {
                if let Some(yt) = &self.yt {
                    yt.stop();
                }
                self.yt_clear_playback();
                self.dirty |= topic::MEDIA | topic::VIEW;
            }
            Act::SeekTo(sec) => self.seek_to_secs(sec),
            Act::LyricsPrev => {
                let yt = self.st.yt_track.is_some();
                let smtc = !yt && self.st.track.is_some();
                let now = if yt { self.st.yt_now_ms() as f64 / 1000.0 } else { self.st.track.as_ref().map_or(0.0, |t| t.now()) };
                if (yt || smtc) && now > 3.0 {
                    self.seek_to_secs(0.0);
                } else if yt {
                    if let Some(yt) = self.ensure_yt() {
                        yt.previous();
                    }
                } else if smtc {
                    let _ = self.to.media.send(smooth_platform::media::Cmd::Prev);
                }
            }
            Act::LyricsPin => {
                self.st.lyrics_pinned ^= true;
                if self.st.lyrics_pinned {
                    // A peek leaves with the pointer; pinning keeps the sheet open.
                    self.soft = false;
                }
                self.dirty |= topic::VIEW;
            }
            Act::YtCookieOpen => {
                // Open the music panel on its cookie paste card, whether the request came from the
                // music panel's avatar or from Settings. A previous error is cleared for a fresh try.
                self.st.yt_cookie_open = true;
                self.st.yt_account_open = false;
                self.st.yt_close_ask = false;
                if matches!(self.st.yt_auth, Some(YtAuth::Failed(_))) {
                    self.st.yt_auth = None;
                }
                self.open(What::Music, None, None);
                self.set_field(Some(Field::YtCookie));
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::YtCookieApply => self.yt_cookie_apply(),
            Act::YtCookieClose => {
                // Leave the saved sign-in as it is and stop any check still on its way.
                if let Some(flag) = self.st.yt_auth_cancel.take() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                self.st.yt_auth_seq = self.st.yt_auth_seq.wrapping_add(1);
                self.st.yt_auth = None;
                self.st.yt_cookie_open = false;
                self.st.drafts.remove(&Field::YtCookie);
                if self.panel() == Some(&What::Music) {
                    self.set_field(Some(Field::Music));
                    if !self.st.yt_service_stopped {
                        self.ensure_yt();
                        self.yt_fetch_account(false);
                        self.yt_fetch_home(false);
                        if self.st.yt_tab == MusicTab::Playlist {
                            self.yt_fetch_playlists(false);
                        }
                    }
                } else {
                    self.set_field(None);
                }
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::YtAccountOpen => {
                if self.st.yt_user.is_some() {
                    self.st.yt_account_open = true;
                    self.dirty |= topic::VIEW;
                }
            }
            Act::YtAccountClose => {
                self.st.yt_account_open = false;
                self.dirty |= topic::VIEW;
            }
            Act::YtHistoryClear => {
                if !self.st.yt_history.is_empty() {
                    self.st.yt_history.clear();
                    self.unsaved.history = true;
                    self.after(Tick::Save, 100);
                }
                self.dirty |= topic::MEDIA | topic::VIEW;
            }
            Act::YtAuthCancel => {
                // Stop the background thread from saving or opening anything more, and make sure
                // its late answer can't touch the card of a later attempt.
                if let Some(flag) = self.st.yt_auth_cancel.take() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                self.st.yt_auth_seq = self.st.yt_auth_seq.wrapping_add(1);
                self.st.yt_auth = None;
                self.dirty |= topic::VIEW;
            }
            Act::YtSignOut => {
                if let Some(flag) = self.st.yt_auth_cancel.take() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                self.st.yt_auth_seq = self.st.yt_auth_seq.wrapping_add(1);
                self.st.yt_auth = Some(YtAuth::Working("Signing out…".into()));
                self.st.yt_account_open = false;
                self.st.yt_cookie_open = false;
                self.dirty |= topic::VIEW;
                crate::music::sign_out(self.link.clone());
            }
            Act::YtServiceAsk => {
                if !self.st.yt_service_stopped {
                    self.st.yt_close_ask = true;
                    self.dirty |= topic::VIEW;
                }
            }
            Act::YtServiceCancel => {
                self.st.yt_close_ask = false;
                self.dirty |= topic::VIEW;
            }
            Act::YtServiceEnd => self.close_yt_service(),
            Act::YtStartService => self.start_yt_service(),
            Act::YtRefresh => {
                self.yt_refresh();
                self.dirty |= topic::MEDIA | topic::VIEW;
            }
            Act::YtQueue(uri) => {
                if let Some(yt) = self.ensure_yt() {
                    yt.add_to_queue(uri);
                }
            }
            Act::YtSkipTo(uri) => {
                if let Some(yt) = self.ensure_yt() {
                    yt.skip_to(uri);
                }
            }
            Act::YtTab(tab) => {
                self.st.yt_tab = tab;
                match tab {
                    MusicTab::Home => self.yt_fetch_home(false),
                    MusicTab::Playlist => self.yt_fetch_playlists(false),
                    _ => {}
                }
                self.dirty |= topic::MEDIA | topic::VIEW;
            }
            Act::TossWindow(h) => smooth_platform::wins::toss_next(h),
            Act::ToggleLyrics => {
                self.st.lyrics_on ^= true;
                if self.st.lyrics_on {
                    self.want_lyrics();
                }
                self.dirty |= topic::MEDIA;
            }
            Act::WallMore => {
                if !self.st.wall_loading && self.st.wall_more {
                    self.st.wall_page += 1;
                    self.st.wall_loading = true;
                    crate::jobs::wallhaven(&self.link, self.st.draft(Field::Wallhaven).to_string(), self.st.wall_sort.param(), self.st.wall_page, true);
                    self.dirty |= topic::WALL;
                }
            }
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Files | Act::Tasks => {
                self.expect();
                self.close(false);
                let g = &self.st.general();
                let files = matches!(a, Act::Files);
                let own = if files { g.own_files } else { g.own_tasks };
                util::thread("open", move || crate::parts::open(files, own));
            }
            Act::Run(line, admin) => {
                self.expect();
                self.close(false);
                util::thread("run", move || {
                    crate::tools::run(&line, admin);
                });
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let own = self.st.general().own_files;
                let shot = u.starts_with("ms-screenclip:");
                let smooth = self.st.general().smooth_snip.unwrap_or(self.st.permanent.active);
                if shot && smooth { self.later(Tick::Snip, 350); return; }
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    if !(own && crate::parts::folder(&u)) {
                        util::open(&u);
                    }
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                let own = self.st.general().own_files;
                util::thread("open", move || if own { crate::parts::reveal(&p) } else { util::reveal(&p) });
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Permanent(_) if self.st.permanent.busy => {}
            Act::Permanent(on) => self.permanent(on),
            Act::PermanentLater => {
                self.st.permanent.later = true;
                self.dirty |= topic::VIEW;
            }
            Act::Autostart(_) if self.st.permanent.fixed() => {}
            Act::Autostart(on) => {
                let done = crate::install::set_autostart(on);
                if done.is_err() && !on {
                    let link = self.link.clone();
                    util::thread("autostart", move || {
                        link.send(crate::jobs::Msg::Autostart(crate::install::end_autostart_as_admin()));
                    });
                } else if let Err(e) = done {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            // The shell itself runs from a place of its own.
            Act::Install if self.st.permanent.fixed() => {}
            Act::Install => {
                if let Err(e) = crate::install::begin() {
                    self.say(tr("That did not work"), &e.message());
                }
            }
            Act::Space(to) => {
                crate::parts::set_space(to);
                self.dirty |= topic::VIEW;
            }
            Act::OwnZip(on) => {
                crate::parts::set_own_zip(on);
                self.st.own_zip = crate::parts::own_zip();
                self.dirty |= topic::VIEW;
            }
            Act::Clean => {
                if self.st.freed != Some(None) {
                    self.st.freed = Some(None);
                    self.dirty |= topic::STATS;
                    let link = self.link.clone();
                    util::thread("clean", move || link.send(crate::jobs::Msg::Freed(smooth_platform::spare::clear())));
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Update => self.update_now(),
            Act::Quit if self.st.permanent.fixed() => {}
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    pub(crate) fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    pub(crate) fn genie_window(&self, h: isize, monitor: isize, action: fn(isize)) {
        if !self.st.perf() && self.st.cfg.look.genie && self.st.look.animations && wins::foreground() == h {
            if let Some(screen) = self.screen(monitor) {
                if let Some(rect) = screen.island(Island::Apps).or_else(|| screen.island(Island::Pill)) {
                    let x = screen.m.x + (rect.cx() * screen.scale).round() as i32;
                    let y = screen.m.y + (rect.cy() * screen.scale).round() as i32;
                    return winrust_common::xfade::genie(h, (x, y), move || action(h));
                }
            }
        }
        action(h);
    }

    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                self.genie_window(w[i], monitor, wins::minimize);
            }
            Some(i) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(after(&w, w[i]));
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on a notification whose program finds the right place by itself, and comes to the front there.
    fn hand_over(&mut self, n: notify::Note) {
        let id = self.st.sender(&n);
        self.expect();
        self.close(false);
        let link = self.link.clone();
        util::thread("click", move || {
            let heard = n.click.is_some_and(|c| notify::clicked(&n.aumid, &c));
            if heard {
                std::thread::sleep(Duration::from_millis(800));
            }
            link.send(crate::jobs::Msg::Told(id, heard));
        });
    }
    /// It was told about the click, or could not be.
    pub fn told(&mut self, id: &str, heard: bool) {
        let front = wins::foreground();
        let owns = |h: isize| self.st.owner.get(&h).is_some_and(|o| o == id);
        if !heard || !owns(front) && self.st.wins.iter().any(|w| owns(w.hwnd)) {
            self.show(id);
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    /// Bring forward the window that the music or film comes from.
    fn open_player(&mut self) {
        let Some(t) = &self.st.track else { return };
        let (source, title) = (t.app.clone(), t.title.clone());
        let windows = self.st.wins.iter().filter_map(|w| Some((self.st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
        let owner = smooth_core::tasks::media_owner(&source, windows).map(str::to_string);
        // A browser names the window after its page, which tells several of its windows apart.
        let named = self.st.wins.iter().find(|w| !title.is_empty() && w.title.contains(&title) && owner.as_ref().is_none_or(|o| self.st.owner.get(&w.hwnd) == Some(o)));
        if let Some(w) = named.map(|w| w.hwnd) {
            self.close(false);
            wins::activate(w);
        } else if let Some(id) = owner.or_else(|| self.st.app(&source).map(|_| source.clone())).or_else(|| self.st.program(&source)) {
            self.show(&id);
        } else {
            // Its window is closed, and it is no app of Start: started again, a program shows its window.
            self.expect();
            self.close(false);
            let known = self.st.player_files.get(&source).cloned();
            util::thread("open", move || {
                let file = smooth_platform::stats::running(&source).or(known.filter(|f| std::path::Path::new(f).exists()));
                match file {
                    Some(f) => util::open(&f),
                    None => !source.to_lowercase().ends_with(".exe") && apps::launch(&source, false),
                };
            });
        }
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        let part = crate::parts::instead_of(&id, &self.st.apps).filter(|p| if *p == 0 { self.st.general().own_files } else { self.st.general().own_tasks });
        util::thread("launch", move || {
            if crate::parts::known(&id) {
                crate::parts::launch(&id);
            } else if let Some(part) = part.filter(|_| !admin) {
                crate::parts::open(part == 0, true);
            } else if part == Some(1) {
                // by its file ours would open again
                rtaskmgr_win32::real_taskmgr("", true);
            } else {
                apps::launch(&id, admin);
            }
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if matches!(self.panel(), Some(What::Start | What::Find)) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Moves what is playing to `sec` seconds: YouTube Music through its player, anything else
    /// through the Windows media session (or SmoothMusic's own).
    pub(crate) fn seek_to_secs(&mut self, sec: f64) {
        let sec = sec.max(0.0);
        if self.st.yt_track.is_some() {
            let dur = self.st.yt_duration_ms;
            let ms = ((sec * 1000.0).round() as u32).min(if dur > 0 { dur } else { u32::MAX });
            self.st.yt_position_ms = ms;
            self.st.yt_pos_at = Instant::now();
            if let Some(yt) = self.ensure_yt() {
                yt.seek(ms);
            }
            self.dirty |= topic::MEDIA;
        } else if let Some(t) = &mut self.st.track {
            if !t.can_seek {
                return;
            }
            t.position = if t.duration > 0.0 { sec.min(t.duration) } else { sec };
            t.at = Instant::now();
            let (pos, app) = (t.position, t.app.clone());
            if app == "SmoothMusic" {
                crate::jobs::music_seek(pos);
            } else {
                let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(pos));
            }
            self.dirty |= topic::MEDIA;
        }
    }

    /// Change what is pinned in Start. From the first change on it has pins of its own.
    pub fn arrange(&mut self, f: impl FnOnce(&mut StartPins)) {
        let mut pins = self.st.start_pins();
        f(&mut pins);
        self.set(|c| {
            c.bar.start_pins = Some(pins);
            c.bar.start_folders.clear();
        });
        self.dirty |= topic::SEARCH;
        if self.st.start_folder.is_some() && self.st.start_folder().is_none() {
            self.show_folder(None);
        }
    }
    pub fn show_folder(&mut self, id: Option<u32>) {
        if self.panel() != Some(&What::Start) {
            return;
        }
        self.show_focus(None);
        self.set_field(id.is_none().then_some(Field::Search));
        self.st.start_folder = id;
        self.shown.tip = None;
        self.cancel(Tick::Tip);
        self.dirty |= topic::VIEW;
    }

    /// Enter in a field, or the button next to it.
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::FolderName => self.set_field(None),
            Field::Search | Field::Filter | Field::Clips | Field::Wallhaven | Field::Find => {}
            Field::Music => self.yt_search(text),
            Field::YtCookie => self.yt_cookie_apply(),
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Name | Field::ClockFormat | Field::Font | Field::Github => self.set_field(None),
        }
    }
    /// Checks the pasted cookie header with YouTube in the background; the previous attempt (if
    /// any) is canceled and its late answer ignored. The draft stays so a failure can be fixed.
    pub(crate) fn yt_cookie_apply(&mut self) {
        let header = self.st.draft(Field::YtCookie).trim().to_string();
        if header.is_empty() {
            return;
        }
        if let Some(old) = self.st.yt_auth_cancel.take() {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.st.yt_auth_seq = self.st.yt_auth_seq.wrapping_add(1);
        let seq = self.st.yt_auth_seq;
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.st.yt_auth_cancel = Some(cancel.clone());
        self.st.yt_auth = Some(YtAuth::Working("Checking your cookie with YouTube…".into()));
        self.dirty |= topic::VIEW;
        crate::music::sign_in_with_cookie(self.link.clone(), header, seq, cancel);
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::FolderName => {
                let t: String = t.chars().take(40).collect();
                if let Some(id) = self.st.start_folder.filter(|_| !t.is_empty()) {
                    self.arrange(|p| p.rename(id, &t));
                }
            }
            Field::Name => self.set(|c| c.general.name = t),
            Field::ClockFormat => {
                let format = smooth_core::bar_clock::pattern(&t);
                self.st.drafts.insert(f, TextBox::new(format));
                self.set(|c| c.general.clock_format = format.into());
            }
            Field::Font => self.set(|c| c.look.font = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
