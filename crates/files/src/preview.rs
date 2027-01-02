//! The file lists tell the preview of the space bar (`look`) about the keys, the clicks and the focus.
//! There was a bigger picture beside the pointer, too. It came without being asked for, so only the one on a key is left.
#![allow(unsafe_op_in_unsafe_fn)]
use std::{fs, os::windows::fs::MetadataExt, path::Path};
use windows_sys::Win32::{Foundation::*, UI::{Controls::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}};

use crate::look;

/// Only a file that is really here: reading a cloud-only one would download it (#134).
pub(crate) fn local_file(p: &Path) -> bool {
    const REMOTE: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000; // OFFLINE, RECALL_ON_OPEN, RECALL_ON_DATA_ACCESS
    fs::metadata(p).is_ok_and(|m| m.is_file() && m.file_attributes() & REMOTE == 0)
}

pub unsafe fn attach(list: HWND) {
    SetWindowSubclass(list, Some(list_proc), 1, 0);
}

unsafe extern "system" fn list_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    match m {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
        }
        // the list view selects the row under the pointer on WM_MOUSEHOVER once it has been clicked, so passing it on made
        // every row the pointer rested on the selection (#230)
        WM_MOUSEHOVER => return 0,
        WM_KILLFOCUS if !look::owns_focus(wp as HWND) => { look::release(); look::close(); }
        WM_KEYUP if wp == VK_SPACE as usize => look::key_up(),
        _ => {}
    }
    let done = DefSubclassProc(h, m, wp, lp);
    if matches!(m, WM_KEYDOWN | WM_CHAR | WM_LBUTTONUP) { look::follow(); }
    done
}
