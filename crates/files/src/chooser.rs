#![allow(unsafe_op_in_unsafe_fn)]
//! The file manager as the window in which a file or a folder is chosen: for the Run window of the bar, and in the place of
//! that of Windows when another program asks. What was chosen goes to whoever started it, a line for each.
use crate::*;
use std::{cell::Cell, io::Write, sync::LazyLock};
use ui::{pal, rc, sc};
use windows_sys::Win32::Graphics::Gdi::{DT_CENTER, DT_LEFT, DeleteObject, GetDC, GetTextExtentPoint32W, HDC, HFONT, MapWindowPoints, ReleaseDC, SelectObject, SetBkMode, TRANSPARENT};

const FLAG: &str = "--pick";
/// The fields and buttons, and the same gap between them and on every side of them (DIP).
const FIELD: i32 = 30;
const GAP: i32 = 8;
/// How high the strip with the buttons is (DIP), with the line above it.
pub(crate) const STRIP: i32 = FIELD + 2 * GAP + 1;
const WATCH: usize = 0x5043;
const FRAME: usize = 0x5044;

struct How {
    folder: bool,
    many: bool,
    /// What the kinds of files are called, and the patterns of each.
    kinds: Vec<(String, Vec<String>)>,
    /// The window it is for. When that goes, so does this one.
    of: isize,
}
static HOW: LazyLock<Option<How>> = LazyLock::new(|| read(winrust_common::launch::args()));
/// Which of the kinds is shown.
static KIND: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static HOT: Cell<Option<Part>> = const { Cell::new(None) };
    static DOWN: Cell<Option<Part>> = const { Cell::new(None) };
}

/// `--pick=open|folder`, `--pick-many`, `--pick-of=<window>`, `--pick-kinds=<name>|*.a;*.b|<name>|*.*`.
fn read(args: impl Iterator<Item = String>) -> Option<How> {
    let mut how = How { folder: false, many: false, kinds: vec![], of: 0 };
    let mut asked = false;
    for a in args {
        let Some(a) = a.strip_prefix(FLAG) else { continue };
        if let Some(k) = a.strip_prefix('=') { (asked, how.folder) = (true, k == "folder"); }
        else if a == "-many" { how.many = true; }
        else if let Some(h) = a.strip_prefix("-of=") { how.of = h.parse().unwrap_or(0); }
        else if let Some(k) = a.strip_prefix("-kinds=") {
            let all: Vec<&str> = k.split('|').collect();
            how.kinds = all.as_chunks::<2>().0.iter().map(|[name, p]| (name.trim().to_string(), p.split(';').map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect())).collect();
        }
    }
    asked.then_some(how)
}
pub(crate) fn is_flag(arg: &str) -> bool { arg.starts_with(FLAG) }
pub(crate) fn on() -> bool { HOW.is_some() }

/// Is a file of that name one of those asked for? Folders always are.
pub(crate) fn shows(name: &str) -> bool {
    let Some(how) = &*HOW else { return true };
    !how.folder && how.kinds.get(KIND.load(Relaxed)).is_none_or(|k| fits(name, &k.1))
}
fn fits(name: &str, patterns: &[String]) -> bool {
    let name = name.to_lowercase();
    patterns.is_empty() || patterns.iter().any(|p| p == "*" || p == "*.*" || like(name.as_bytes(), p.as_bytes()))
}
/// `*` is anything and `?` one letter.
fn like(name: &[u8], p: &[u8]) -> bool {
    match (p.first(), name.first()) {
        (None, n) => n.is_none(),
        (Some(b'*'), _) => (0..=name.len()).any(|i| like(&name[i..], &p[1..])),
        (Some(b'?'), Some(_)) => like(&name[1..], &p[1..]),
        (Some(a), Some(b)) if a == b => like(&name[1..], &p[1..]),
        _ => false,
    }
}

/// What the list has selected: files, and folders.
fn picked() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (_, _, paths) = listing::selected();
    let dirs: std::collections::HashSet<PathBuf> = ST.with_borrow(|st| st.rows.iter().filter(|r| r.dir).map(|r| exact::row_path(&st.dir, &r.name)).collect());
    let (folders, files) = paths.into_iter().partition(|p| dirs.contains(p));
    (files, folders)
}
/// What would be answered now.
fn answer() -> Vec<PathBuf> {
    let Some(how) = &*HOW else { return vec![] };
    let (files, folders) = picked();
    if !how.folder { return if how.many || files.len() == 1 { files } else { vec![] }; }
    let here = cur_dir();
    if folders.len() == 1 { folders } else if here.is_absolute() && !this_pc(&here) { vec![here] } else { vec![] }
}
unsafe fn done(h: HWND, paths: &[PathBuf]) {
    let mut out = std::io::stdout();
    for p in paths { let _ = writeln!(out, "{}", p.to_string_lossy()); }
    let _ = out.flush();
    PostMessageW(h, WM_CLOSE, 0, 0);
}
/// Enter or a double click. Folders are left: those open as always.
pub(crate) unsafe fn opened(h: HWND, items: Vec<(PathBuf, bool)>) -> Vec<(PathBuf, bool)> {
    let (folders, files): (Vec<_>, Vec<_>) = items.into_iter().partition(|i| i.1);
    let Some(how) = &*HOW else { return folders };
    if !files.is_empty() && !how.folder && (how.many || files.len() == 1) {
        done(h, &files.into_iter().map(|f| f.0).collect::<Vec<_>>());
        return vec![];
    }
    folders
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part { Kind, Cancel, Open }
/// Where they are in a strip of that size, and the field with the name before them. `kind`: how wide the field for the kind of
/// files is, or 0.
fn parts(strip: RECT, kind: i32) -> ([(Part, RECT); 3], RECT) {
    let (top, tall) = (strip.bottom - sc(GAP) - sc(FIELD), sc(FIELD));
    let mut right = strip.right - sc(GAP);
    let mut next = |w: i32| { let r = rc(right - w, top, right, top + tall); right -= w + sc(GAP); r };
    let (open, cancel) = (next(sc(84)), next(sc(76)));
    let kind = if kind > 0 { next(kind.min((strip.right - strip.left) / 3)) } else { rc(0, 0, 0, 0) };
    ([(Part::Open, open), (Part::Cancel, cancel), (Part::Kind, kind)], rc(strip.left + sc(GAP), top, right, top + tall))
}
/// As wide as the longest name of a kind, with its arrow.
fn kind_width() -> i32 {
    thread_local!(static WIDE: Cell<(i32, i32)> = const { Cell::new((0, 0)) });
    let (at, known) = WIDE.get();
    if at == sc(96) { return known; }
    let Some(how) = HOW.as_ref().filter(|w| w.kinds.len() > 1) else { return 0 };
    let wide = unsafe {
        let (dc, f) = (GetDC(ptr::null_mut()), ui::font(13, 400, winrust_common::style::ui_face()) as HFONT);
        let old = SelectObject(dc, f);
        let wide = how.kinds.iter().map(|k| { let (mut z, t) = (SIZE { cx: 0, cy: 0 }, w(&k.0)); GetTextExtentPoint32W(dc, t.as_ptr(), t.len() as i32 - 1, &mut z); z.cx }).max().unwrap_or(0);
        SelectObject(dc, old);
        DeleteObject(f);
        ReleaseDC(ptr::null_mut(), dc);
        (wide + sc(44)).clamp(sc(96), sc(220))
    };
    WIDE.set((sc(96), wide));
    wide
}
unsafe fn strip(h: HWND) -> RECT {
    let (c, nav, mut r) = (split::client(h), ui::NAVWND.get() as HWND, std::mem::zeroed::<RECT>());
    // beside the pane, if there is one
    if !nav.is_null() && GetWindowRect(nav, &mut r) != 0 { MapWindowPoints(ptr::null_mut(), h, &mut r as *mut RECT as *mut POINT, 2); }
    rc(r.right.max(0), c.bottom - sc(STRIP), c.right, c.bottom)
}
unsafe fn part_at(h: HWND, lp: LPARAM) -> Option<Part> {
    let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
    parts(strip(h), kind_width()).0.into_iter().find(|(_, r)| ui::inside(r, x, y)).map(|p| p.0)
}

/// The strip below the files, in the look of the one above them: what is chosen, which kind of files is shown, and the two buttons.
pub(crate) unsafe fn paint(h: HWND, dc: HDC, strip: RECT) {
    let Some(how) = &*HOW else { return };
    ui::frame_begin();
    let make = |size, face: &str| ui::font(size, 400, face) as HFONT;
    let (body, signs, arrow) = (make(13, winrust_common::style::ui_face()), make(14, winrust_common::style::icon_face()), make(9, winrust_common::style::icon_face()));
    let old = SelectObject(dc, body);
    SetBkMode(dc, TRANSPARENT as i32);
    let (chosen, folders) = (answer(), picked().1);
    let (all, name) = parts(strip, kind_width());
    let round = sc(8);
    // as calm as the tab in front, which has the same colour
    let calm = ui::mix(pal().bg, pal().accent, 0.5);
    for (key, (part, r)) in (3100..).zip(all) {
        if r.right <= r.left { continue; }
        let can = part != Part::Open || !chosen.is_empty() || !folders.is_empty();
        let base = match part { Part::Open if can => calm, _ => ui::pill() };
        ui::fill(dc, r, base, round);
        if can { ui::glow(dc, key, r, base, ui::mix(base, pal().text, if part == Part::Open { 0.14 } else { 0.08 }), round, HOT.get() == Some(part)); }
        let ink = if can { pal().text } else { ui::off() };
        let label = match part {
            Part::Kind => {
                SelectObject(dc, arrow);
                ui::text(dc, "\u{E70D}", rc(r.right - sc(26), r.top, r.right - sc(6), r.bottom), pal().dim, DT_CENTER);
                SelectObject(dc, body);
                ui::text(dc, &how.kinds[KIND.load(Relaxed).min(how.kinds.len() - 1)].0, rc(r.left + sc(12), r.top, r.right - sc(28), r.bottom), ink, DT_LEFT);
                continue;
            }
            Part::Cancel => t!("Отмена", "Cancel", ar: "إلغاء الأمر", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar", tw: "取消", uk: "Скасувати", de: "Abbrechen", fr: "Annuler", tr: "İptal", pl: "Anuluj"),
            Part::Open if how.folder => t!("Выбрать", "Select", ar: "تحديد", ja: "選択", pt: "Selecionar", zh: "选择", es: "Elegir", tw: "選擇", uk: "Вибрати", de: "Auswählen", fr: "Choisir", tr: "Seç", pl: "Wybierz"),
            Part::Open => t!("Открыть", "Open", ar: "فتح", ja: "開く", pt: "Abrir", zh: "打开", es: "Abrir", tw: "開啟", uk: "Відкрити", de: "Öffnen", fr: "Ouvrir", tr: "Aç", pl: "Otwórz"),
        };
        ui::text(dc, label, rc(r.left + sc(8), r.top, r.right - sc(8), r.bottom), ink, DT_CENTER);
    }
    ui::fill(dc, name, ui::pill(), round);
    SelectObject(dc, signs);
    ui::text(dc, if how.folder { "\u{E8B7}" } else { "\u{E8A5}" }, rc(name.left + sc(8), name.top, name.left + sc(32), name.bottom), if chosen.is_empty() { pal().dim } else { pal().accent }, DT_CENTER);
    SelectObject(dc, body);
    let what = match &chosen[..] {
        [] => if how.folder { t!("Выберите папку", "Choose a folder", ar: "اختر مجلدًا", ja: "フォルダーを選択", pt: "Escolha uma pasta", zh: "请选择文件夹", es: "Elige una carpeta", tw: "請選擇資料夾", uk: "Виберіть папку", de: "Ordner auswählen", fr: "Choisissez un dossier", tr: "Klasör seçin", pl: "Wybierz folder") } else { t!("Выберите файл", "Choose a file", ar: "اختر ملفًا", ja: "ファイルを選択", pt: "Escolha um arquivo", zh: "请选择文件", es: "Elige un archivo", tw: "請選擇檔案", uk: "Виберіть файл", de: "Datei auswählen", fr: "Choisissez un fichier", tr: "Dosya seçin", pl: "Wybierz plik") }.to_string(),
        [one] => one.file_name().map_or_else(|| one.to_string_lossy().into(), |n| n.to_string_lossy().into_owned()),
        many => format!("{}:  {}", ui::items_text(many.len()), many.iter().take(12).filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect::<Vec<_>>().join(", ")),
    };
    ui::text(dc, &what, rc(name.left + sc(38), name.top, name.right - sc(14), name.bottom), if chosen.is_empty() { pal().dim } else { pal().text }, DT_LEFT);
    SelectObject(dc, old);
    for f in [body, signs, arrow] { DeleteObject(f); }
    if ui::BUSY.get() { winrust_common::frames::next(h, FRAME); } else { KillTimer(h, FRAME); }
}

unsafe fn press(h: HWND, part: Part) {
    let Some(how) = &*HOW else { return };
    match part {
        Part::Cancel => { PostMessageW(h, WM_CLOSE, 0, 0); }
        Part::Open => {
            let all = answer();
            if !all.is_empty() { return done(h, &all); }
            if let [dir] = &picked().1[..] { go(h, dir.clone()); }
        }
        Part::Kind => {
            let m = CreatePopupMenu();
            for (i, k) in how.kinds.iter().enumerate() { menu::item(m, i + 1, "", &k.0, i == KIND.load(Relaxed)); }
            let mut r = parts(strip(h), kind_width()).0[2].1;
            MapWindowPoints(h, ptr::null_mut(), &mut r as *mut RECT as *mut POINT, 2);
            let to = menu::under(Some((r, false)), || menu::track(h, m));
            DestroyMenu(m);
            if to > 0 && KIND.swap(to as usize - 1, Relaxed) != to as usize - 1 { reload_kept(h); }
        }
    }
}

/// Before the window sees a message. True: it was for the strip.
pub(crate) unsafe fn before(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> bool {
    let Some(how) = HOW.as_ref().filter(|_| !split::is_half()) else { return false };
    let dirty = || { InvalidateRect(h, &strip(h), 0); };
    match m {
        WM_CREATE if how.of != 0 => {
            // It belongs to the window it is for, and so it is always above that one and the program behind it, which can
            // neither be used nor put away until this is answered.
            if IsWindow(how.of as HWND) != 0 { SetWindowLongPtrW(h, GWLP_HWNDPARENT, how.of); }
            SetTimer(h, WATCH, 700, None);
            false
        }
        WM_TIMER if wp == WATCH => { if IsWindow(how.of as HWND) == 0 { PostMessageW(h, WM_CLOSE, 0, 0); } true }
        WM_TIMER if wp == FRAME => { KillTimer(h, FRAME); dirty(); true }
        WM_MOUSEMOVE => {
            let hot = part_at(h, lp);
            if HOT.replace(hot) != hot {
                dirty();
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
                TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
            }
            hot.is_some()
        }
        0x02A3 => { if HOT.take().is_some() { dirty(); } false } // WM_MOUSELEAVE
        WM_LBUTTONDOWN => match part_at(h, lp) { Some(p) => { DOWN.set(Some(p)); SetCapture(h); true } None => false },
        WM_LBUTTONUP => match DOWN.take() {
            Some(p) => { ReleaseCapture(); if part_at(h, lp) == Some(p) { press(h, p); } true }
            None => false,
        },
        _ => false,
    }
}
/// Esc leaves without an answer, where it would do nothing else.
pub(crate) unsafe fn escape(h: HWND, msg: &MSG) -> bool {
    if !on() || h.is_null() || msg.message != WM_KEYDOWN || msg.wParam != 0x1B || ui::searching() || focus_is_text_input(h) { return false; }
    PostMessageW(h, WM_CLOSE, 0, 0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_asked_for_is_read_from_the_command_line() {
        let args = |a: &[&str]| read(a.iter().map(|s| s.to_string()).collect::<Vec<_>>().into_iter());
        assert!(args(&["x.exe", "--files", "C:\\"]).is_none());
        let how = args(&["--files", "C:\\", "--pick=open", "--pick-many", "--pick-of=42", "--pick-kinds=Pictures|*.PNG;*.jp?g|All|*.*"]).unwrap();
        assert!((how.folder, how.many, how.of, how.kinds.len()) == (false, true, 42, 2));
        assert!(fits("a.Png", &how.kinds[0].1) && fits("b.jpeg", &how.kinds[0].1) && !fits("a.png.txt", &how.kinds[0].1) && fits("none", &how.kinds[1].1));
        assert!(args(&["--pick=folder"]).unwrap().folder && is_flag("--pick-many") && !is_flag("--new-window"));
    }
}
