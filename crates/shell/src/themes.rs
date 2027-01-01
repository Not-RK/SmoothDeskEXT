//! Downloading icon theme packs into `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes`.
//!
//! Nothing is bundled with the app: Settings asks for a pack, the zip comes from the theme's
//! public repository, and it is unpacked into the same folder a user would copy it to by hand.
//! The download is unpacked into a staging folder first, so a failed attempt never damages a
//! working pack.
use crate::jobs::{Link, Msg};
use smooth_core::icontheme;
use smooth_platform as os;
use smooth_platform::util::{data_dir, thread};
use std::io::Cursor;
use std::path::Path;
use std::time::{Duration, Instant};

/// What a pack download tells the interface.
pub enum IconPackMsg {
    /// Pack id and the line shown in Settings.
    Progress(String, String),
    /// Pack id and what to say when it ends.
    Done(String, Result<(), String>),
}

/// Start downloading a pack from [`icontheme::catalog`] in the background.
pub fn install(link: &Link, id: String) {
    let link = link.clone();
    thread("icon-pack", move || {
        let out = {
            let say = |text: String| link.send(Msg::IconPack(IconPackMsg::Progress(id.clone(), text)));
            match icontheme::pack(&id) {
                Some(pack) => fetch_pack(pack, &say),
                None => Err("unknown icon theme".to_string()),
            }
        };
        link.send(Msg::IconPack(IconPackMsg::Done(id, out)));
    });
}

fn fetch_pack(pack: &icontheme::Pack, say: &dyn Fn(String)) -> Result<(), String> {
    let root = data_dir().join("icon-themes");
    let tmp = data_dir().join("icon-themes.tmp");
    let staging = tmp.join(pack.id);
    let _ = std::fs::remove_dir_all(&staging);
    let out = fetch_into(pack, &staging, say).and_then(|()| {
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let mut moved: Vec<&str> = vec![];
        for archive in pack.archives {
            for &(_, folder) in archive.rules {
                let dest = folder.trim_end_matches('/');
                if dest.is_empty() || moved.contains(&dest) {
                    continue;
                }
                let from = staging.join(dest);
                if !from.join("index.theme").is_file() {
                    return Err(format!("{dest}: no index.theme in the download"));
                }
                let to = root.join(dest);
                if to.exists() {
                    let _ = std::fs::remove_dir_all(&to);
                }
                std::fs::rename(&from, &to).map_err(|e| format!("{dest}: {e}"))?;
                moved.push(dest);
            }
        }
        if moved.is_empty() {
            return Err("the archive had no theme folder".to_string());
        }
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&staging);
    let _ = std::fs::remove_dir(&tmp);
    out
}

fn fetch_into(pack: &icontheme::Pack, staging: &Path, say: &dyn Fn(String)) -> Result<(), String> {
    for (n, archive) in pack.archives.iter().enumerate() {
        let label = if pack.archives.len() > 1 {
            format!("{} ({}/{})", pack.name, n + 1, pack.archives.len())
        } else {
            pack.name.to_string()
        };
        say(format!("{label}: downloading..."));
        let mut last = Instant::now();
        let bytes = os::web::fetch(archive.url, archive.limit_mb << 20, |so_far| {
            if last.elapsed() >= Duration::from_millis(300) {
                last = Instant::now();
                say(format!("{label}: downloading {:.1} MB", so_far as f64 / (1024.0 * 1024.0)));
            }
        })
        .map_err(|e| format!("{label}: {}", e.message()))?;
        if bytes.len() >= archive.limit_mb << 20 {
            return Err(format!("{label}: download is larger than {} MB", archive.limit_mb));
        }
        say(format!("{label}: extracting..."));
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes.as_slice())).map_err(|e| format!("{label}: {e}"))?;
        let mut written = 0usize;
        for i in 0..zip.len() {
            let mut file = zip.by_index(i).map_err(|e| format!("{label}: {e}"))?;
            let is_dir = file.name().map(|name| name.ends_with('/')).unwrap_or(false);
            if is_dir {
                continue;
            }
            let Some(rel) = file.enclosed_name() else { continue; };
            let entry = rel.to_string_lossy().replace('\\', "/");
            let Some(dest) = icontheme::zip_destination(&entry, archive.rules) else { continue; };
            let path = staging.join(&dest);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("{label}: {e}"))?;
            }
            let mut out = std::fs::File::create(&path).map_err(|e| format!("{label}: {e}"))?;
            std::io::copy(&mut file, &mut out).map_err(|e| format!("{label}: {e}"))?;
            written += 1;
            if written % 500 == 0 {
                say(format!("{label}: extracting {written} files..."));
            }
        }
    }
    Ok(())
}
