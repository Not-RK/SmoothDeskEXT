//! `IDesktopWallpaper`, which Explorer offers to other programs for as long as it is the shell. Without it the page "Background"
//! of Windows' Settings stays empty, and programs that change wallpapers fail. So the desktop offers it while there is no Explorer.
use std::{ffi::c_void, fs, os::windows::ffi::OsStrExt, path::{Path, PathBuf}};
use windows::{core::*, Win32::{Foundation::*, System::Com::*, UI::Shell::{Common::ITEMIDLIST, *}}};
use winrust_common::{live_wallpaper, reg, wallpaper::{self, Fit}};

const COLORS: &str = r"HKCU\Control Panel\Colors";
const KINDS: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers";

/// In the order of `DESKTOP_WALLPAPER_POSITION`.
const FITS: [Fit; 6] = [Fit::Center, Fit::Tile, Fit::Stretch, Fit::Fit, Fit::Fill, Fit::Span];

#[implement(IDesktopWallpaper)]
struct Wallpaper;

#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<'_, IUnknown>, id: *const GUID, out: *mut *mut c_void) -> Result<()> {
        if !outer.is_null() { return Err(CLASS_E_NOAGGREGATION.into()); }
        let it: IDesktopWallpaper = Wallpaper.into();
        unsafe { it.query(id, out).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> { Ok(()) }
}

/// Offers it for as long as the desktop runs. The calls come in on threads of COM, so nothing on the desktop waits for them.
pub(super) fn start() {
    std::thread::spawn(|| {
        if winrust_common::settings::explorer_shell() { return; } // it has its own
        unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() { return; }
            let made: IClassFactory = Factory.into();
            if CoRegisterClassObject(&DesktopWallpaper, &made, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE).is_err() { return; }
        }
        loop { std::thread::park(); }
    });
}

fn given(s: &PCWSTR) -> Option<String> {
    if s.is_null() { None } else { unsafe { s.to_string() }.ok().filter(|s| !s.is_empty()) }
}
/// Text the caller frees.
fn text(s: &std::ffi::OsStr) -> Result<PWSTR> {
    let w: Vec<u16> = s.encode_wide().chain([0]).collect();
    unsafe { SHStrDupW(PCWSTR(w.as_ptr())) }
}
fn done(ok: bool) -> Result<()> { if ok { Ok(()) } else { Err(E_FAIL.into()) } }
fn screen(id: &PCWSTR) -> Result<live_wallpaper::Display> {
    let id = given(id).ok_or(E_INVALIDARG)?;
    live_wallpaper::displays().into_iter().find(|d| d.key.eq_ignore_ascii_case(&id)).ok_or_else(|| E_INVALIDARG.into())
}
fn screens() -> Vec<live_wallpaper::Display> { live_wallpaper::displays().into_iter().filter(|d| !d.key.is_empty()).collect() }

impl IDesktopWallpaper_Impl for Wallpaper_Impl {
    fn SetWallpaper(&self, id: &PCWSTR, path: &PCWSTR) -> Result<()> {
        let path = given(path);
        if path.as_deref().is_some_and(|p| !Path::new(p).is_file()) { return Err(HRESULT::from_win32(ERROR_FILE_NOT_FOUND.0).into()); }
        // One screen out of several. With a single one there is only the common picture.
        if given(id).is_some() && screens().len() > 1 {
            let d = screen(id)?;
            let Some(p) = path else { return Ok(()) };
            wallpaper::set_screen(&d.key, Path::new(&p))?;
            live_wallpaper::off_on(&d.key);
            return Ok(());
        }
        done(wallpaper::set(path.as_deref().unwrap_or_default()))?;
        live_wallpaper::off();
        wallpaper::end_slideshow();
        wallpaper::clear_screens()?;
        Ok(())
    }
    fn GetWallpaper(&self, id: &PCWSTR) -> Result<PWSTR> {
        let p = match given(id) {
            Some(_) => wallpaper::screen_stamp(&screen(id)?.key).0,
            None => wallpaper::stamp().0,
        };
        text(p.unwrap_or_default().as_os_str())
    }
    fn GetMonitorDevicePathAt(&self, i: u32) -> Result<PWSTR> {
        text(screens().get(i as usize).ok_or(E_INVALIDARG)?.key.as_ref())
    }
    fn GetMonitorDevicePathCount(&self) -> Result<u32> { Ok(screens().len() as u32) }
    fn GetMonitorRECT(&self, id: &PCWSTR) -> Result<RECT> {
        let (left, top, right, bottom) = screen(id)?.rect;
        Ok(RECT { left, top, right, bottom })
    }
    fn SetBackgroundColor(&self, c: COLORREF) -> Result<()> {
        use windows_sys::Win32::Graphics::Gdi::{COLOR_DESKTOP, SetSysColors};
        reg::set_text(COLORS, "Background", &color(c.0));
        done(unsafe { SetSysColors(1, &COLOR_DESKTOP, &(c.0 & 0xFF_FFFF)) } != 0)
    }
    fn GetBackgroundColor(&self) -> Result<COLORREF> { Ok(COLORREF(crate::wall::bg_color())) }
    fn SetPosition(&self, p: DESKTOP_WALLPAPER_POSITION) -> Result<()> {
        done(wallpaper::set_fit(*usize::try_from(p.0).ok().and_then(|i| FITS.get(i)).ok_or(E_INVALIDARG)?))
    }
    fn GetPosition(&self) -> Result<DESKTOP_WALLPAPER_POSITION> {
        let fit = wallpaper::fit();
        Ok(DESKTOP_WALLPAPER_POSITION(FITS.iter().position(|f| *f == fit).unwrap_or(4) as i32))
    }
    fn SetSlideshow(&self, items: Ref<'_, IShellItemArray>) -> Result<()> {
        let items = items.ok()?;
        let n = unsafe { items.GetCount()? };
        let mut lists = vec![];
        for i in 0..n { lists.push(unsafe { pidl(&items.GetItemAt(i)?)? }); }
        let first = lists.first().ok_or(E_INVALIDARG)?;
        let folder = crate::slideshow::path_of(first).ok_or(E_INVALIDARG)?;
        // A folder stands for all that is in it; single pictures are told by their place in theirs.
        let (root, items) = if folder.is_dir() { (first.clone(), vec![]) } else {
            let (root, _) = split(first).ok_or(E_INVALIDARG)?;
            let items = lists.iter().filter_map(|l| split(l)).filter(|(r, _)| *r == root).map(|(_, last)| last).collect();
            (root, items)
        };
        let ini = crate::slideshow::ini_path().ok_or(E_FAIL)?;
        fs::write(ini, crate::slideshow::ini_of(&root, &items))?;
        reg::set_dword(KINDS, "BackgroundType", 2);
        let _ = wallpaper::clear_screens();
        live_wallpaper::off();
        done(crate::slideshow::advance(true))
    }
    fn GetSlideshow(&self) -> Result<IShellItemArray> {
        let (folder, _) = crate::slideshow::source().ok_or(E_FAIL)?;
        let item: IShellItem = unsafe { SHCreateItemFromParsingName(&HSTRING::from(folder.as_os_str()), None)? };
        unsafe { SHCreateShellItemArrayFromShellItem(&item) }
    }
    fn SetSlideshowOptions(&self, o: DESKTOP_SLIDESHOW_OPTIONS, tick: u32) -> Result<()> {
        done(crate::slideshow::set_options(o.0 & DSO_SHUFFLEIMAGES.0 != 0, tick))
    }
    fn GetSlideshowOptions(&self, o: *mut DESKTOP_SLIDESHOW_OPTIONS, tick: *mut u32) -> Result<()> {
        let (shuffle, interval) = crate::slideshow::options();
        unsafe {
            if !o.is_null() { *o = DESKTOP_SLIDESHOW_OPTIONS(shuffle as i32); }
            if !tick.is_null() { *tick = interval; }
        }
        Ok(())
    }
    fn AdvanceSlideshow(&self, _: &PCWSTR, to: DESKTOP_SLIDESHOW_DIRECTION) -> Result<()> {
        done(wallpaper::slideshow() && crate::slideshow::advance(to != DSD_BACKWARD))
    }
    fn GetStatus(&self) -> Result<DESKTOP_SLIDESHOW_STATE> {
        Ok(DESKTOP_SLIDESHOW_STATE(DSS_ENABLED.0 | if wallpaper::slideshow() { DSS_SLIDESHOW.0 } else { 0 }))
    }
    /// Off shows the plain colour. On again, the picture that Windows kept comes back.
    fn Enable(&self, on: BOOL) -> Result<()> {
        if !on.as_bool() { return done(wallpaper::set("")); }
        if wallpaper::stamp().0.is_some() { return Ok(()); }
        let kept = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper")).filter(|p| p.is_file());
        kept.map_or(Ok(()), |p| done(wallpaper::set(&p.to_string_lossy())))
    }
}

/// A colour as Windows keeps it in the registry.
fn color(c: u32) -> String { format!("{} {} {}", c & 255, c >> 8 & 255, c >> 16 & 255) }

/// The ID list of an item, with its two zeros at the end.
unsafe fn pidl(item: &IShellItem) -> Result<Vec<u8>> {
    unsafe {
        let p: *mut ITEMIDLIST = SHGetIDListFromObject(item)?;
        let v = std::slice::from_raw_parts(p.cast::<u8>(), ILGetSize(Some(p)) as usize).to_vec();
        CoTaskMemFree(Some(p.cast()));
        Ok(v)
    }
}
/// The list of the folder something is in, and its own, which begins there.
fn split(list: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let (mut at, mut last) = (0, None);
    loop {
        let size = u16::from_le_bytes(list.get(at..at + 2)?.try_into().ok()?) as usize;
        if size == 0 { break; }
        last = Some(at);
        at += size;
    }
    let last = last?;
    Some(([&list[..last], &[0, 0]].concat(), list[last..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_is_taken_apart_at_its_last_item() {
        let list = [4, 0, 1, 2, 3, 0, 9, 0, 0];
        assert_eq!(split(&list), Some((vec![4, 0, 1, 2, 0, 0], vec![3, 0, 9, 0, 0])));
        assert_eq!(split(&[0, 0]), None);
        assert_eq!(split(&[9, 0, 1]), None); // damaged
    }
    #[test]
    fn colours_and_places_are_those_of_windows() {
        assert_eq!(color(0x0033_2211), "17 34 51");
        assert_eq!(FITS[DWPOS_FILL.0 as usize], Fit::Fill);
        assert_eq!(FITS[DWPOS_SPAN.0 as usize], Fit::Span);
        assert_eq!(FITS[DWPOS_TILE.0 as usize], Fit::Tile);
        assert_eq!(FITS[DWPOS_FIT.0 as usize], Fit::Fit);
    }
    /// Another program finds it and reads what is there. Changes nothing.
    #[test]
    fn it_is_found_through_com() {
        start();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let it = (0..100).find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(20));
                CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER).ok()
            }).expect("offered");
            for i in 0..it.GetMonitorDevicePathCount().unwrap() {
                let id = it.GetMonitorDevicePathAt(i).unwrap();
                let r = it.GetMonitorRECT(PCWSTR(id.0)).unwrap();
                assert!(r.right > r.left && r.bottom > r.top);
                it.GetWallpaper(PCWSTR(id.0)).unwrap();
                CoTaskMemFree(Some(id.0 as _));
            }
            assert!((0..6).contains(&it.GetPosition().unwrap().0));
            assert!(it.GetStatus().unwrap().0 & DSS_ENABLED.0 != 0);
            assert!(it.GetMonitorRECT(w!("nothing")).is_err());
        }
    }
}
