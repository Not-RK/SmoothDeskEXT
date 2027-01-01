//! Freedesktop icon themes: `index.theme` parsing, inheritance and lookup.
//!
//! A theme pack is a folder that holds an `index.theme`, placed in
//! `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes`. The layout follows the Icon Theme
//! Specification: size and context folders with SVG and PNG files (`48x48/apps`,
//! `scalable/apps`, `apps/symbolic`, `16x16/symbolic/status`, `48@2x/apps`, ...).
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

/// What is looked for: an application picture, or a monochrome interface symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    App,
    Symbolic,
}

/// A pack as shown in Settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeInfo {
    /// Folder name; what the setting stores.
    pub id: String,
    /// `Name=` from `index.theme`.
    pub name: String,
}

/// One row of `Directories=` or `ScaledDirectories=`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dir {
    /// Relative to the theme folder.
    pub path: String,
    pub size: u32,
    pub scale: u32,
    pub min: u32,
    pub max: u32,
    pub threshold: u32,
    pub scalable: bool,
    pub context: String,
    pub symbolic: bool,
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub inherits: Vec<String>,
    pub dirs: Vec<Dir>,
}

/// Where a name was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    /// The file is a monochrome symbol meant to be tinted, or sits in a symbolic folder.
    pub symbolic: bool,
    /// Folder name of the pack that has it.
    pub theme: String,
}

/// One zip archive that makes up a downloadable pack.
#[derive(Clone, Copy, Debug)]
pub struct Archive {
    /// Direct link to the zip (GitHub `codeload`), not a web page.
    pub url: &'static str,
    /// Downloads bigger than this are refused.
    pub limit_mb: usize,
    /// Pairs of (prefix inside the archive after its top folder, destination theme folder under
    /// `icon-themes`). The first matching prefix wins.
    pub rules: &'static [(&'static str, &'static str)],
}

/// An icon theme pack that Settings can fetch for the user from its public repository.
#[derive(Clone, Copy, Debug)]
pub struct Pack {
    /// Also the folder name and the id saved in the setting.
    pub id: &'static str,
    pub name: &'static str,
    /// One line for the Settings row: what it looks like and how big it is.
    pub note: &'static str,
    pub archives: &'static [Archive],
}

/// Theme packs offered under Settings -> Appearance -> Icons. Nothing is bundled with the app:
/// each one is downloaded into `%LOCALAPPDATA%\SmoothDeskEXT\icon-themes` when asked for.
pub fn catalog() -> &'static [Pack] {
    const COLLOID: &[Archive] = &[Archive {
        url: "https://codeload.github.com/vinceliuice/Colloid-icon-theme/zip/refs/heads/main",
        limit_mb: 80,
        rules: &[("src/", "Colloid/"), ("links/", "Colloid/")],
    }];
    const REVERSAL: &[Archive] = &[Archive {
        url: "https://codeload.github.com/yeyushengfan258/Reversal-icon-theme/zip/refs/heads/master",
        limit_mb: 80,
        rules: &[("src/", "Reversal/"), ("links/", "Reversal/")],
    }];
    const CANDY: &[Archive] = &[Archive {
        url: "https://codeload.github.com/eliverlara/candy-icons/zip/refs/heads/master",
        limit_mb: 40,
        rules: &[("", "candy-icons/")],
    }];
    const NUMIX: &[Archive] = &[
        Archive {
            url: "https://codeload.github.com/numixproject/numix-icon-theme-circle/zip/refs/heads/master",
            limit_mb: 60,
            rules: &[("Numix-Circle/", "Numix-Circle/")],
        },
        Archive {
            url: "https://codeload.github.com/numixproject/numix-icon-theme/zip/refs/heads/master",
            limit_mb: 80,
            rules: &[("Numix/", "Numix/")],
        },
    ];
    const PAPER: &[Archive] = &[Archive {
        url: "https://codeload.github.com/snwh/paper-icon-theme/zip/refs/heads/master",
        limit_mb: 150,
        rules: &[("Paper/", "Paper/")],
    }];
    const PAPIRUS: &[Archive] = &[Archive {
        url: "https://codeload.github.com/PapirusDevelopmentTeam/papirus-icon-theme/zip/refs/heads/master",
        limit_mb: 800,
        rules: &[("Papirus/", "Papirus/")],
    }];
    static PACKS: &[Pack] = &[
        Pack { id: "Colloid", name: "Colloid", note: "Flat clean style - app icons + symbolic UI symbols - ~22 MB", archives: COLLOID },
        Pack { id: "Reversal", name: "Reversal", note: "Colourful rounded style - app icons + symbolic UI symbols - ~18 MB", archives: REVERSAL },
        Pack { id: "candy-icons", name: "Candy Icons", note: "Sweet gradient app icons - ~3 MB", archives: CANDY },
        Pack { id: "Numix-Circle", name: "Numix Circle", note: "Circular app icons, with the Numix base - ~23 MB", archives: NUMIX },
        Pack { id: "Paper", name: "Paper", note: "Material flat icons - ~56 MB", archives: PAPER },
        Pack { id: "Papirus", name: "Papirus", note: "Large complete set - app icons + symbolic UI symbols - ~300 MB", archives: PAPIRUS },
    ];
    PACKS
}

/// The pack with this id in [`catalog`].
pub fn pack(id: &str) -> Option<&'static Pack> {
    catalog().iter().find(|p| p.id == id)
}

/// Map a file inside a GitHub zip archive (which has one top-level folder) to its place under the
/// icon-themes folder, for example `Colloid-icon-theme-main/src/apps/scalable/code.svg` to
/// `Colloid/apps/scalable/code.svg`. `None` when no rule takes it or the path is not safe.
pub fn zip_destination(entry: &str, rules: &[(&str, &str)]) -> Option<String> {
    let entry = entry.replace('\\', "/");
    let mut parts: Vec<&str> = entry.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    // Everything inside a GitHub archive sits under one folder named after the repo and branch.
    parts.remove(0);
    if parts.iter().any(|p| *p == "." || *p == ".." || p.contains(':') || p.contains('\0')) {
        return None;
    }
    let rest = parts.join("/");
    let (prefix, folder) = rules.iter().find(|(prefix, _)| rest.starts_with(prefix))?;
    let tail = rest.strip_prefix(prefix)?;
    if tail.is_empty() || tail.split('/').any(|p| p.is_empty()) || folder.is_empty() {
        return None;
    }
    Some(format!("{folder}{tail}"))
}

/// Every theme pack under one folder.
#[derive(Clone, Debug, Default)]
pub struct Themes {
    root: PathBuf,
    themes: Vec<Theme>,
}

impl Themes {
    /// Read every immediate sub folder that has an `index.theme`. Broken packs are reported.
    pub fn scan(root: &Path) -> (Themes, Vec<(String, String)>) {
        let mut themes = Vec::new();
        let mut errors = Vec::new();
        let Ok(entries) = std::fs::read_dir(root) else {
            return (Themes { root: root.to_path_buf(), themes }, errors);
        };
        let mut list: Vec<_> = entries.flatten().collect();
        list.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());
        for e in list {
            let path = e.path();
            if !path.is_dir() {
                continue;
            }
            let id = e.file_name().to_string_lossy().into_owned();
            if id.starts_with('.') {
                continue;
            }
            match std::fs::read(path.join("index.theme")) {
                Ok(bytes) => match parse_index(&id, &String::from_utf8_lossy(&bytes)) {
                    Ok(theme) => themes.push(theme),
                    Err(why) => errors.push((id, why)),
                },
                Err(_) => errors.push((id, "missing index.theme".into())),
            }
        }
        (Themes { root: root.to_path_buf(), themes }, errors)
    }
    pub fn list(&self) -> Vec<ThemeInfo> {
        self.themes.iter().map(|t| ThemeInfo { id: t.id.clone(), name: t.name.clone() }).collect()
    }
    pub fn get(&self, id: &str) -> Option<&Theme> {
        let id = id.trim();
        self.themes.iter().find(|t| t.id.eq_ignore_ascii_case(id))
    }
    /// The chosen pack, what it inherits, and `hicolor` at the end.
    fn chain(&self, id: &str) -> Vec<&Theme> {
        fn add<'a>(themes: &'a Themes, id: &str, seen: &mut HashSet<String>, out: &mut Vec<&'a Theme>) {
            let key = id.trim().to_ascii_lowercase();
            if key.is_empty() || !seen.insert(key) {
                return;
            }
            if let Some(t) = themes.get(id) {
                out.push(t);
                for name in &t.inherits {
                    add(themes, name, seen, out);
                }
            }
        }
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        add(self, id, &mut seen, &mut out);
        if !seen.contains("hicolor") {
            if let Some(t) = self.get("hicolor") {
                out.push(t);
            }
        }
        out
    }
    /// The first of `names` that the pack (or something it inherits) has, at about `want_px` pixels.
    pub fn lookup(&self, theme: &str, names: &[String], want_px: u32, want: Want) -> Option<Found> {
        if theme.trim().is_empty() || names.is_empty() {
            return None;
        }
        let want_px = want_px.max(1);
        for t in self.chain(theme) {
            if let Some(found) = self.find_in(t, names, want_px, want) {
                return Some(found);
            }
        }
        None
    }
    fn find_in(&self, theme: &Theme, names: &[String], want_px: u32, want: Want) -> Option<Found> {
        // A pack with symbolic folders is not asked for a coloured picture to tint.
        let any_symbolic = theme.dirs.iter().any(|d| d.symbolic);
        let mut dirs: Vec<(u8, u32, u8, usize, &Dir)> = Vec::new();
        for d in &theme.dirs {
            let symbolic = match want {
                Want::App => {
                    if d.symbolic {
                        continue;
                    }
                    false
                }
                Want::Symbolic => {
                    if d.symbolic {
                        true
                    } else if any_symbolic {
                        continue;
                    } else {
                        false
                    }
                }
            };
            let lo = d.min.saturating_mul(d.scale);
            let hi = d.max.max(d.min).saturating_mul(d.scale);
            let fit = if want_px < lo { lo - want_px } else if want_px > hi { want_px - hi } else { 0 };
            let cr = context_rank(&d.context, want);
            let sym_rank = u8::from(want == Want::Symbolic && !symbolic);
            dirs.push((sym_rank, fit, cr, d.path.len(), d));
        }
        // All symbolic folders hold scalable art in practice; a handful of the best
        // fitting ones is enough and keeps a missing name cheap to look up.
        dirs.sort_by_key(|(s, f, c, l, _)| (*s, *f, *c, *l));
        dirs.truncate(12);
        let base = self.root.join(&theme.id);
        for (_, _, _, _, d) in dirs {
            let folder = base.join(&d.path);
            for name in names {
                for ext in ["svg", "png", "ico"] {
                    let p = folder.join(format!("{name}.{ext}"));
                    if !p.is_file() {
                        continue;
                    }
                    let path = resolve_file(&p);
                    if !path.is_file() {
                        continue;
                    }
                    return Some(Found { path, symbolic: d.symbolic || name.ends_with("-symbolic"), theme: theme.id.clone() });
                }
            }
        }
        None
    }
}

fn context_rank(context: &str, want: Want) -> u8 {
    let c = context.trim().to_ascii_lowercase();
    match want {
        Want::App => match c.as_str() {
            "applications" => 0,
            "" => 1,
            "categories" => 2,
            "places" => 3,
            _ => 4,
        },
        Want::Symbolic => match c.as_str() {
            "status" | "actions" => 0,
            "devices" | "applications" | "categories" | "emblems" => 1,
            "places" | "" => 2,
            _ => 3,
        },
    }
}

/// Parse an `index.theme`.
pub fn parse_index(id: &str, text: &str) -> Result<Theme, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut meta: HashMap<String, String> = HashMap::new();
    let mut listing: Vec<String> = Vec::new();
    let mut dir_sec: Vec<(String, HashMap<String, String>)> = Vec::new();
    let mut in_theme = false;
    let mut cur_dir: Option<usize> = None;
    let mut seen_theme = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let name = inner.trim();
            if name.eq_ignore_ascii_case("Icon Theme") {
                in_theme = true;
                cur_dir = None;
                seen_theme = true;
            } else {
                in_theme = false;
                cur_dir = Some(dir_sec.len());
                dir_sec.push((name.to_string(), HashMap::new()));
            }
            continue;
        }
        let Some((key, val)) = line.split_once('=') else { continue };
        let key = key.trim().to_ascii_lowercase();
        let val = val.trim();
        if in_theme {
            if key == "directories" || key == "scaleddirectories" {
                // Both lists feed the same order; the first mention of a folder wins.
                for part in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    if !listing.iter().any(|x| x.eq_ignore_ascii_case(part)) {
                        listing.push(part.to_string());
                    }
                }
            } else {
                meta.entry(key).or_insert_with(|| val.to_string());
            }
        } else if let Some(i) = cur_dir {
            dir_sec[i].1.insert(key, val.to_string());
        }
    }
    if !seen_theme {
        return Err("no [Icon Theme] section".into());
    }
    if listing.is_empty() {
        listing = dir_sec.iter().map(|(name, _)| name.clone()).collect();
    }
    let section = |name: &str| dir_sec.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v);
    let mut dirs = Vec::new();
    for name in listing {
        let vals = section(&name);
        let clean = name.trim().replace('\\', "/");
        let clean = clean.trim_matches('/');
        if clean.is_empty() || clean.split('/').any(|p| p.is_empty() || p == "." || p == "..") {
            continue;
        }
        let size = vals
            .and_then(|v| v.get("size"))
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|s| *s > 0)
            .or_else(|| size_from_name(clean));
        let Some(size) = size else { continue };
        let scale = vals
            .and_then(|v| v.get("scale"))
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|s| *s > 0)
            .unwrap_or_else(|| scale_from_name(clean));
        let ty = vals.and_then(|v| v.get("type")).map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
        let scalable = ty == "scalable"
            || (ty.is_empty() && clean.split('/').any(|p| p.eq_ignore_ascii_case("scalable") || p.eq_ignore_ascii_case("symbolic")));
        let (min, max) = if scalable {
            let min = vals.and_then(|v| v.get("minsize")).and_then(|s| s.trim().parse::<u32>().ok()).filter(|s| *s > 0).unwrap_or(8);
            let max = vals.and_then(|v| v.get("maxsize")).and_then(|s| s.trim().parse::<u32>().ok()).filter(|s| *s > 0).unwrap_or(size.max(512));
            (min.min(max), max.max(min))
        } else {
            (size, size)
        };
        let threshold = vals.and_then(|v| v.get("threshold")).and_then(|s| s.trim().parse::<u32>().ok()).filter(|s| *s > 0).unwrap_or(2);
        let context = vals
            .and_then(|v| v.get("context"))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| context_from_name(clean));
        let symbolic = clean.to_ascii_lowercase().split('/').any(|p| p.contains("symbolic"));
        dirs.push(Dir { path: clean.to_string(), size, scale, min, max, threshold, scalable, context, symbolic });
    }
    if dirs.is_empty() {
        return Err("index.theme lists no icon directories".into());
    }
    let name = meta.get("name").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| id.to_string());
    let inherits = meta
        .get("inherits")
        .map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    Ok(Theme { id: id.to_string(), name, inherits, dirs })
}

fn size_from_name(path: &str) -> Option<u32> {
    for part in path.split('/') {
        // `48x48@2x`: the size is before the `@`, the scale after it.
        let head = part.split('@').next().unwrap_or(part);
        let digits: String = head.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<u32>() {
            if n > 0 {
                return Some(n);
            }
        }
    }
    None
}

fn scale_from_name(path: &str) -> u32 {
    let low = path.to_ascii_lowercase();
    if let Some((_, after)) = low.split_once('@') {
        let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<u32>() {
            if n > 0 {
                return n;
            }
        }
    }
    1
}

fn context_from_name(path: &str) -> String {
    let last = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    match last.as_str() {
        "apps" => "Applications",
        "actions" => "Actions",
        "status" | "panel" => "Status",
        "devices" => "Devices",
        "places" => "Places",
        "categories" => "Categories",
        "mimetypes" => "MimeTypes",
        "emblems" => "Emblems",
        "animations" => "Animations",
        _ => "",
    }
    .to_string()
}

/// Icon links in Linux packs are symlinks; a checkout on Windows without symlink support
/// stores the target path as the file's text. Follow both, a limited number of hops.
pub fn resolve_file(path: &Path) -> PathBuf {
    let mut cur = path.to_path_buf();
    for _ in 0..8 {
        let Ok(bytes) = std::fs::read(&cur) else { return cur };
        let Some(target) = link_target(&bytes) else { return cur };
        let joined = match cur.parent() {
            Some(parent) => parent.join(&target),
            None => target,
        };
        cur = normalize(&joined);
    }
    cur
}

fn link_target(bytes: &[u8]) -> Option<PathBuf> {
    if bytes.is_empty() || bytes.len() > 512 || bytes.contains(&0) {
        return None;
    }
    let s = std::str::from_utf8(bytes).ok()?;
    let t = s.trim();
    if t.is_empty() || t.contains('\n') || t.contains('\r') || t.contains('<') || t.contains('>') {
        return None;
    }
    let low = t.to_ascii_lowercase();
    if low.starts_with("http:") || low.starts_with("https:") {
        return None;
    }
    if !(low.ends_with(".svg") || low.ends_with(".png") || low.ends_with(".ico")) {
        return None;
    }
    Some(PathBuf::from(t))
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn clean_name(s: &str) -> Option<String> {
    let t = s.trim().to_lowercase();
    if t.is_empty() || t.len() > 64 {
        return None;
    }
    if !t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+')) {
        return None;
    }
    if matches!(t.as_str(), "app" | "application" | "microsoft" | "windows" | "exe" | "launcher") {
        return None;
    }
    Some(t)
}

fn push_name(out: &mut Vec<String>, s: &str) {
    if let Some(n) = clean_name(s) {
        if !out.contains(&n) {
            out.push(n);
        }
    }
}

fn push_all(out: &mut Vec<String>, list: &[&str]) {
    for s in list {
        push_name(out, s);
    }
}

/// Freedesktop icon names for a Windows app id, an exe path, or our own ids.
///
/// The curated aliases come first; names taken straight from the key follow so a
/// pack that uses the program's own name still matches.
pub fn app_names(key: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let raw = key.trim().to_lowercase();
    if raw.is_empty() || raw.starts_with("steam:") {
        return out;
    }
    // Packaged apps: `Publisher.App_hash!App`.
    let aumid = raw.split('!').next().unwrap_or(raw.as_str());
    let core = match aumid.rsplit_once('_') {
        Some((head, tail)) if tail.len() >= 6 && tail.chars().all(|c| c.is_ascii_alphanumeric()) => head,
        _ => aumid,
    };
    let stem = Path::new(key).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let compact = |s: &str| s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>();
    let keys = [compact(&raw), compact(aumid), compact(core), compact(&stem)];
    let has = |pat: &str| keys.iter().any(|k| k.contains(pat));
    let is = |pat: &str| keys.iter().any(|k| k == pat);
    if raw.starts_with("smoothdesktop.files") {
        push_all(&mut out, &["org.gnome.nautilus", "system-file-manager", "file-manager", "org.gnome.files", "nautilus", "folder"]);
    } else if raw.starts_with("smoothdesktop.tasks") {
        push_all(&mut out, &["utilities-system-monitor", "org.gnome.systemmonitor", "system-monitor", "gnome-system-monitor"]);
    } else if has("firefox") {
        push_all(&mut out, &["firefox", "firefox-esr", "firefox-developer-icon", "firefox-nightly"]);
    } else if has("googlechrome") || is("chrome") || stem == "chrome" {
        push_all(&mut out, &["google-chrome", "google-chrome-stable", "chrome", "google-chrome-beta", "google-chrome-unstable"]);
    } else if has("chromium") {
        push_all(&mut out, &["chromium", "chromium-browser", "chromium-freeworld"]);
    } else if has("brave") {
        push_all(&mut out, &["brave-browser", "brave", "brave-browser-beta"]);
    } else if has("microsoftedge") || is("msedge") || is("edge") {
        push_all(&mut out, &["microsoft-edge", "microsoft-edge-stable", "edge", "microsoft-edge-beta", "microsoft-edge-dev"]);
    } else if has("vivaldi") {
        push_all(&mut out, &["vivaldi", "vivaldi-stable"]);
    } else if has("opera") {
        push_all(&mut out, &["opera", "opera-stable"]);
    } else if has("vscodium") || has("codium") {
        push_all(&mut out, &["vscodium", "vs-codium", "code"]);
    } else if is("code") || has("visualstudiocode") || has("vscode") {
        push_all(&mut out, &["code", "visual-studio-code", "vscode", "com.visualstudio.code", "com.visualstudio.code.oss"]);
    } else if has("cursor") {
        push_all(&mut out, &["cursor"]);
    } else if has("calculator") || is("calc") {
        push_all(&mut out, &["accessories-calculator", "org.gnome.calculator", "calculator", "com.deepin.calculator"]);
    } else if is("explorer") || has("windowsexplorer") || has("fileexplorer") {
        push_all(&mut out, &["org.gnome.nautilus", "system-file-manager", "file-manager", "org.gnome.files", "nautilus", "folder"]);
    } else if is("taskmgr") || has("taskmanager") {
        push_all(&mut out, &["utilities-system-monitor", "org.gnome.systemmonitor", "system-monitor", "gnome-system-monitor"]);
    } else if is("systemsettings") || has("immersivecontrolpanel") || has("windowssettings") || is("settings") || is("control") {
        push_all(&mut out, &["preferences-system", "org.gnome.settings", "settings", "preferences-desktop", "gnome-control-center"]);
    } else if has("windowsterminal") || is("wt") || has("commandprompt") || is("cmd") || is("powershell") || has("windowspowershell") || is("pwsh") || is("terminal") || has("alacritty") || has("wezterm") || has("kitty") || has("mintty") || has("gitbash") {
        push_all(&mut out, &["org.gnome.terminal", "utilities-terminal", "terminal", "windows-terminal", "org.gnome.console"]);
    } else if has("windowsstore") || has("microsoftstore") || is("store") {
        push_all(&mut out, &["org.gnome.software", "gnome-software", "software-store", "microsoft-store", "windows-store", "store"]);
    } else if has("windowsphotos") || has("microsoftphotos") || is("photos") {
        push_all(&mut out, &["org.gnome.loupe", "org.gnome.eog", "accessories-image-viewer", "image-viewer", "photos"]);
    } else if has("windowscamera") || has("cameraapp") || is("camera") {
        push_all(&mut out, &["camera-photo", "org.gnome.snapshot", "org.gnome.cheese", "cheese", "camera-web", "camera"]);
    } else if has("mspaint") || has("windowspaint") || has("microsoftpaint") || is("paint") {
        push_all(&mut out, &["org.gnome.drawing", "com.github.maoschanz.drawing", "drawing", "paint", "mspaint"]);
    } else if has("screensketch") || has("snippingtool") || has("snipping") {
        push_all(&mut out, &["org.gnome.screenshot", "screenshot", "spectacle", "flameshot", "snipping-tool"]);
    } else if has("windowsalarms") || has("alarms") || has("windowsclock") || is("clock") {
        push_all(&mut out, &["org.gnome.clocks", "alarm", "clock", "preferences-system-time"]);
    } else if has("calendar") {
        push_all(&mut out, &["org.gnome.calendar", "x-office-calendar", "calendar"]);
    } else if has("weather") {
        push_all(&mut out, &["org.gnome.weather", "weather", "weather-app"]);
    } else if has("windowsmaps") || is("maps") {
        push_all(&mut out, &["org.gnome.maps", "maps"]);
    } else if has("spotify") {
        push_all(&mut out, &["spotify", "com.spotify.client", "spotify-client"]);
    } else if has("discord") {
        push_all(&mut out, &["discord", "com.discordapp.discord", "discord-canary"]);
    } else if has("whatsapp") {
        push_all(&mut out, &["whatsapp", "com.whatsapp.whatsapp"]);
    } else if has("telegram") {
        push_all(&mut out, &["telegram", "org.telegram.desktop", "telegramdesktop"]);
    } else if has("slack") {
        push_all(&mut out, &["slack", "com.slack.slack"]);
    } else if has("zoom") {
        push_all(&mut out, &["zoom", "us.zoom.zoom", "zoom-client"]);
    } else if has("teams") {
        push_all(&mut out, &["teams", "microsoft-teams", "ms-teams"]);
    } else if is("steam") || has("steamwebhelper") {
        push_all(&mut out, &["steam", "com.valvesoftware.steam"]);
    } else if has("obs64") || has("obsstudio") || is("obs") {
        push_all(&mut out, &["obs-studio", "com.obsproject.studio", "obs"]);
    } else if has("zunemusic") || has("groove") || has("itunes") {
        push_all(&mut out, &["org.gnome.music", "rhythmbox", "audacious", "media-player", "multimedia-player"]);
    } else if has("zunevideo") {
        push_all(&mut out, &["org.gnome.videos", "totem", "video-x-generic", "media-player", "multimedia-player"]);
    } else if is("vlc") {
        push_all(&mut out, &["vlc", "org.videolan.vlc", "media-player"]);
    } else if is("mpv") {
        push_all(&mut out, &["mpv", "media-player", "multimedia-player"]);
    } else if has("wmplayer") || has("windowsmediaplayer") || has("mediaplayer") {
        push_all(&mut out, &["vlc", "mpv", "media-player", "multimedia-player"]);
    } else if has("notepad") {
        push_all(&mut out, &["org.gnome.texteditor", "accessories-text-editor", "text-editor", "notepad"]);
    } else if has("winword") || has("microsoftword") {
        push_all(&mut out, &["microsoft-word", "ms-word", "libreoffice-writer", "winword", "word"]);
    } else if has("microsoftofficeexcel") || has("excel") {
        push_all(&mut out, &["microsoft-excel", "ms-excel", "libreoffice-calc", "excel"]);
    } else if has("powerpnt") || has("microsoftpowerpoint") || is("powerpoint") {
        push_all(&mut out, &["microsoft-powerpoint", "ms-powerpoint", "libreoffice-impress", "powerpoint"]);
    } else if has("onenote") {
        push_all(&mut out, &["microsoft-onenote", "ms-onenote", "onenote"]);
    } else if has("thunderbird") {
        push_all(&mut out, &["thunderbird", "mozilla-thunderbird", "mail-client"]);
    } else if has("outlook") || is("olk") || has("windowsmail") {
        push_all(&mut out, &["thunderbird", "org.gnome.geary", "evolution", "mail-client", "outlook"]);
    } else if has("photoshop") {
        push_all(&mut out, &["adobe-photoshop", "photoshop"]);
    } else if has("illustrator") {
        push_all(&mut out, &["adobe-illustrator", "illustrator"]);
    } else if has("indesign") {
        push_all(&mut out, &["adobe-indesign", "indesign"]);
    } else if has("aftereffects") {
        push_all(&mut out, &["adobe-after-effects", "after-effects"]);
    } else if has("premiere") {
        push_all(&mut out, &["adobe-premiere-pro", "premiere"]);
    } else if has("adobexd") || is("xd") {
        push_all(&mut out, &["adobe-xd"]);
    } else if has("acrobat") || has("adobereader") {
        push_all(&mut out, &["adobe-acrobat", "acrobat", "org.gnome.evince", "evince", "document-viewer"]);
    } else if has("7zfm") || has("7zip") || has("winrar") || has("bandizip") || has("peazip") || is("7z") {
        push_all(&mut out, &["org.gnome.fileroller", "file-roller", "7zip", "winrar", "archive-manager"]);
    } else if has("androidstudio") {
        push_all(&mut out, &["android-studio", "androidstudio"]);
    } else if has("unityhub") || has("unity") {
        push_all(&mut out, &["unity", "unityhub", "unity-hub"]);
    } else if has("godot") {
        push_all(&mut out, &["godot", "godot-engine"]);
    } else if has("figma") {
        push_all(&mut out, &["figma"]);
    } else if has("postman") {
        push_all(&mut out, &["postman"]);
    } else if has("docker") {
        push_all(&mut out, &["docker", "docker-desktop"]);
    } else if has("sublimetext") || has("sublime") {
        push_all(&mut out, &["sublime-text", "sublimetext", "sublime"]);
    } else if has("githubdesktop") {
        push_all(&mut out, &["github-desktop", "githubdesktop"]);
    }
    // Names taken straight from the key: the exe stem and the app part of a package id.
    if !stem.is_empty() {
        push_name(&mut out, &stem);
    }
    if let Some(last) = core.rsplit('.').next() {
        push_name(&mut out, last);
    }
    if !core.eq_ignore_ascii_case(aumid) {
        if let Some(last) = aumid.rsplit('.').next() {
            push_name(&mut out, last);
        }
    }
    out
}

fn fixed(out: &mut Vec<String>, list: &[&str]) {
    for s in list {
        out.push((*s).to_string());
    }
}

fn volume(out: &mut Vec<String>, level: u8) {
    let list: &[&str] = match level {
        4 => &["audio-volume-muted-symbolic", "audio-volume-muted-blocking-symbolic", "audio-volume-muted", "audio-volume-muted-blocking"],
        0 => &["audio-volume-low-symbolic", "audio-volume-muted-symbolic", "audio-volume-low", "audio-volume-muted"],
        1 => &["audio-volume-low-symbolic", "audio-volume-medium-symbolic", "audio-volume-low", "audio-volume-medium"],
        2 => &["audio-volume-medium-symbolic", "audio-volume-low-symbolic", "audio-volume-high-symbolic", "audio-volume-medium", "audio-volume-high"],
        _ => &["audio-volume-high-symbolic", "audio-volume-medium-symbolic", "audio-volume-overamplified-symbolic", "audio-volume-high", "audio-volume-overamplified"],
    };
    fixed(out, list);
}

fn wifi(out: &mut Vec<String>, bars: u8) {
    let list: &[&str] = match bars {
        0 => &[
            "network-wireless-signal-none-symbolic",
            "network-wireless-connected-0-symbolic",
            "network-wireless-0-symbolic",
            "network-wireless-disconnected-symbolic",
            "network-wireless-offline-symbolic",
            "network-wireless-off-symbolic",
            "network-wireless-disabled-symbolic",
            "network-offline-symbolic",
            "network-wireless-signal-none",
            "network-wireless-0",
            "network-wireless",
        ],
        1 => &[
            "network-wireless-signal-weak-symbolic",
            "network-wireless-connected-20-symbolic",
            "network-wireless-20-symbolic",
            "network-wireless-25-symbolic",
            "network-wireless-signal-weak",
            "network-wireless-20",
            "network-wireless-symbolic",
            "network-wireless",
        ],
        2 => &[
            "network-wireless-signal-ok-symbolic",
            "network-wireless-connected-40-symbolic",
            "network-wireless-40-symbolic",
            "network-wireless-50-symbolic",
            "network-wireless-signal-ok",
            "network-wireless-40",
            "network-wireless-symbolic",
            "network-wireless",
        ],
        3 => &[
            "network-wireless-signal-good-symbolic",
            "network-wireless-connected-60-symbolic",
            "network-wireless-60-symbolic",
            "network-wireless-70-symbolic",
            "network-wireless-75-symbolic",
            "network-wireless-signal-good",
            "network-wireless-60",
            "network-wireless-symbolic",
            "network-wireless",
        ],
        _ => &[
            "network-wireless-signal-excellent-symbolic",
            "network-wireless-connected-100-symbolic",
            "network-wireless-100-symbolic",
            "network-wireless-80-symbolic",
            "network-wireless-90-symbolic",
            "network-wireless-signal-excellent",
            "network-wireless-100",
            "network-wireless-symbolic",
            "network-wireless",
        ],
    };
    fixed(out, list);
}

fn battery(out: &mut Vec<String>, pct: u32, charging: bool) {
    let p = pct.min(100) / 10 * 10;
    let mut levels: Vec<u32> = Vec::new();
    for d in (0..=100).step_by(10) {
        for l in [p.saturating_sub(d), p + d] {
            if l <= 100 && !levels.contains(&l) {
                levels.push(l);
            }
        }
    }
    for l in levels {
        if charging {
            out.push(format!("battery-level-{l}-charging-symbolic"));
            out.push(format!("battery-{l:03}-charging-symbolic"));
            out.push(format!("battery-level-{l}-plugged-in-symbolic"));
            out.push(format!("battery-{l}-charging-symbolic"));
        } else {
            out.push(format!("battery-level-{l}-symbolic"));
            out.push(format!("battery-{l:03}-symbolic"));
            out.push(format!("battery-level-{l}"));
        }
    }
    let coarse: &[&str] = match p {
        100 | 90 => &["full", "good", "medium"],
        80 | 70 => &["good", "full", "medium"],
        60 | 50 => &["good", "medium", "low"],
        40 | 30 => &["medium", "low", "good"],
        20 => &["low", "caution", "medium"],
        10 => &["caution", "low", "empty"],
        _ => &["empty", "caution", "low"],
    };
    for name in coarse {
        if charging {
            out.push(format!("battery-{name}-charging-symbolic"));
            out.push(format!("battery-{name}-plugged-in-symbolic"));
        } else {
            if *name == "full" {
                out.push("battery-full-charged-symbolic".to_string());
            }
            out.push(format!("battery-{name}-symbolic"));
        }
    }
    if charging {
        out.push("battery-good-charging-symbolic".to_string());
        out.push("battery-full-charging-symbolic".to_string());
        out.push("battery-level-100-charged-symbolic".to_string());
    } else {
        out.push("battery-good-symbolic".to_string());
        out.push("battery-full-symbolic".to_string());
    }
}

fn table(glyph: char) -> &'static [&'static str] {
    match glyph {
        '\u{E713}' => &["preferences-system-symbolic", "settings-symbolic", "lucide-settings-symbolic", "emblem-system-symbolic", "preferences-system", "emblem-system", "settings", "preferences-other"],
        '\u{E721}' => &["system-search-symbolic", "edit-find-symbolic", "search-symbolic", "lucide-search-symbolic", "system-search", "edit-find", "search"],
        '\u{E72C}' => &["view-refresh-symbolic", "feather-refresh-cw-symbolic", "emblem-synchronizing-symbolic", "refresh-symbolic", "view-refresh", "emblem-synchronizing"],
        '\u{E839}' => &["network-wired-symbolic", "network-wired-connected-symbolic", "network-ethernet-symbolic", "network-wired", "network-workgroup-symbolic"],
        '\u{F384}' => &["network-offline-symbolic", "network-wireless-offline-symbolic", "network-wired-offline-symbolic", "network-error-symbolic", "network-offline", "network-disabled-symbolic"],
        '\u{E702}' => &["bluetooth-active-symbolic", "bluetooth-symbolic", "bluetooth-disconnected-symbolic", "bluetooth"],
        '\u{E7E8}' => &["system-shutdown-symbolic", "application-exit-symbolic", "power-symbolic", "system-log-out-symbolic", "system-shutdown", "application-exit"],
        '\u{E72E}' => &["system-lock-screen-symbolic", "changes-prevent-symbolic", "channel-secure-symbolic", "lock-symbolic", "system-lock-screen", "changes-prevent", "lock"],
        '\u{E708}' => &["weather-clear-night-symbolic", "weather-night-symbolic", "night-light-symbolic", "dark-mode-symbolic", "moon-symbolic", "weather-clear-night", "weather-night", "dark-mode"],
        '\u{E777}' => &["system-reboot-symbolic", "system-restart-symbolic", "view-refresh-symbolic", "system-reboot", "system-restart", "view-refresh"],
        '\u{F3B1}' => &["system-log-out-symbolic", "application-exit-symbolic", "system-log-out", "application-exit"],
        '\u{F5B0}' => &["media-playback-start-symbolic", "media-playback-play-symbolic", "media-playback-start", "media-playback-play", "media-playback-play-pause-symbolic"],
        '\u{F8AE}' => &["media-playback-pause-symbolic", "media-playback-play-pause-symbolic", "media-playback-playing-symbolic", "media-playback-pause"],
        '\u{F8AD}' => &["media-skip-forward-symbolic", "media-seek-forward-symbolic", "media-skip-forward", "media-seek-forward"],
        '\u{F8AC}' => &["media-skip-backward-symbolic", "media-seek-backward-symbolic", "media-skip-backward", "media-seek-backward"],
        '\u{EA8F}' => &["preferences-system-notifications-symbolic", "notifications-symbolic", "notification-symbolic", "bell-symbolic", "preferences-system-notifications", "notifications"],
        '\u{E787}' => &["x-office-calendar-symbolic", "calendar-symbolic", "org.gnome.calendar-symbolic", "lucide-calendar-symbolic", "x-office-calendar", "calendar"],
        '\u{E710}' => &["list-add-symbolic", "add-symbolic", "plus-symbolic", "list-add", "add"],
        '\u{E74D}' => &["edit-delete-symbolic", "user-trash-symbolic", "feather-trash-symbolic", "edit-delete", "user-trash", "trash"],
        '\u{E718}' => &["view-pin-symbolic", "emblem-pinned-symbolic", "pin-symbolic", "view-pin", "starred-symbolic", "starred"],
        '\u{E77A}' => &["view-pin-symbolic", "emblem-pinned-symbolic", "pin-symbolic", "view-pin", "non-starred-symbolic", "non-starred"],
        '\u{E711}' => &["window-close-symbolic", "close-symbolic", "window-close", "close"],
        '\u{E73E}' => &["object-select-symbolic", "emblem-ok-symbolic", "checkbox-checked-symbolic", "feather-check-symbolic", "checkmark-symbolic", "object-select", "emblem-ok", "checkbox-checked"],
        '\u{E76C}' => &["go-next-symbolic", "pan-end-symbolic", "arrow-right-symbolic", "go-next", "pan-end"],
        '\u{E76B}' => &["go-previous-symbolic", "pan-start-symbolic", "arrow-left-symbolic", "go-previous", "pan-start"],
        '\u{E70D}' => &["go-down-symbolic", "pan-down-symbolic", "arrow-down-symbolic", "go-down", "pan-down"],
        '\u{E70E}' => &["go-up-symbolic", "pan-up-symbolic", "arrow-up-symbolic", "go-up", "pan-up"],
        '\u{E72B}' => &["go-previous-symbolic", "pan-start-symbolic", "arrow-left-symbolic", "go-previous", "pan-start"],
        '\u{E8B7}' => &["folder-symbolic", "folder-open-symbolic", "folder", "folder-open"],
        '\u{E8A5}' => &["text-x-generic-symbolic", "document-open-symbolic", "x-office-document-symbolic", "text-x-generic", "document-open", "x-office-document"],
        '\u{E774}' => &["applications-internet-symbolic", "web-browser-symbolic", "internet-web-browser-symbolic", "network-workgroup-symbolic", "applications-internet", "web-browser"],
        '\u{E8EF}' => &["accessories-calculator-symbolic", "calculator-symbolic", "accessories-calculator", "calculator"],
        '\u{E8C8}' => &["edit-copy-symbolic", "copy-symbolic", "edit-copy"],
        '\u{E77F}' => &["edit-paste-symbolic", "paste-symbolic", "edit-paste"],
        '\u{E722}' => &["camera-photo-symbolic", "camera-web-symbolic", "camera-symbolic", "camera-photo", "camera-web", "camera"],
        '\u{E720}' => &["audio-input-microphone-symbolic", "microphone-symbolic", "feather-mic-symbolic", "audio-input-microphone", "microphone"],
        '\u{E706}' => &["weather-clear-symbolic", "brightness-high-symbolic", "display-brightness-symbolic", "sun-symbolic", "weather-clear", "brightness-high"],
        '\u{F08C}' => &["weather-clear-night-symbolic", "weather-night-symbolic", "night-light-symbolic", "dark-mode-symbolic", "weather-clear-night", "weather-night"],
        '\u{E916}' => &["alarm-symbolic", "timer-symbolic", "appointment-soon-symbolic", "alarm", "timer"],
        '\u{E823}' => &["clock-symbolic", "alarm-symbolic", "preferences-system-time-symbolic", "feather-clock-symbolic", "clock", "preferences-system-time"],
        '\u{E950}' => &["utilities-system-monitor-symbolic", "cpu-symbolic", "processor-symbolic", "utilities-system-monitor", "processor"],
        '\u{EEA0}' => &["memory-symbolic", "processor-symbolic", "utilities-system-monitor-symbolic", "computer-symbolic", "memory", "utilities-system-monitor"],
        '\u{EDA2}' => &["drive-harddisk-symbolic", "drive-harddisk-solidstate-symbolic", "drive-removable-media-symbolic", "disk-symbolic", "drive-harddisk", "drive-harddisk-solidstate"],
        '\u{E968}' => &["network-wired-symbolic", "network-workgroup-symbolic", "network-transmit-receive-symbolic", "preferences-system-network-symbolic", "network-wired", "network-workgroup"],
        '\u{E7F6}' => &["audio-headphones-symbolic", "audio-headset-symbolic", "audio-headphones", "audio-headset"],
        '\u{E7F5}' => &["audio-speakers-symbolic", "audio-card-symbolic", "audio-speakers", "audio-card"],
        '\u{E765}' => &["input-keyboard-symbolic", "preferences-desktop-keyboard-symbolic", "input-keyboard", "preferences-desktop-keyboard"],
        '\u{E77B}' => &["avatar-default-symbolic", "system-users-symbolic", "user-info-symbolic", "feather-user-symbolic", "avatar-default", "system-users", "user-info"],
        '\u{E771}' => &["applications-graphics-symbolic", "preferences-desktop-theme-symbolic", "draw-brush-symbolic", "applications-graphics", "preferences-desktop-theme"],
        '\u{E71D}' => &["view-grid-symbolic", "view-app-grid-symbolic", "application-menu-symbolic", "applications-system-symbolic", "view-grid", "application-menu", "applications-system"],
        '\u{E946}' => &["dialog-information-symbolic", "help-about-symbolic", "feather-info-symbolic", "info-symbolic", "dialog-information", "help-about"],
        '\u{E71B}' => &["insert-link-symbolic", "internet-web-browser-symbolic", "web-browser-symbolic", "insert-link", "web-browser"],
        '\u{EA18}' => &["security-high-symbolic", "security-medium-symbolic", "permissions-symbolic", "shield-symbolic", "security-high", "security-medium", "permissions"],
        '\u{E8B9}' => &["image-x-generic-symbolic", "image-symbolic", "photo-symbolic", "applications-graphics-symbolic", "image-x-generic", "image"],
        '\u{E8D2}' => &["text-x-generic-symbolic", "format-text-plain-symbolic", "accessories-text-editor-symbolic", "text-x-generic", "accessories-text-editor"],
        '\u{E712}' => &["view-more-symbolic", "view-more-horizontal-symbolic", "open-menu-symbolic", "view-more", "open-menu"],
        '\u{EC0A}' => &["emblem-environment-symbolic", "leaf-symbolic", "battery-saver-symbolic", "emblem-environment", "leaf"],
        '\u{E9D9}' => &["utilities-system-monitor-symbolic", "audio-x-generic-symbolic", "waveform-symbolic", "pulse-symbolic", "utilities-system-monitor", "audio-x-generic"],
        '\u{E770}' => &["computer-symbolic", "preferences-system-symbolic", "system-symbolic", "computer", "preferences-system"],
        '\u{E772}' => &["emblem-system-symbolic", "preferences-system-symbolic", "computer-symbolic", "hardware-symbolic", "emblem-system", "computer"],
        '\u{EC7A}' => &["applications-engineering-symbolic", "preferences-system-symbolic", "tools-symbolic", "settings-symbolic", "applications-engineering", "preferences-system"],
        '\u{E756}' => &["utilities-terminal-symbolic", "terminal-symbolic", "org.gnome.terminal-symbolic", "utilities-terminal", "terminal"],
        '\u{EC4A}' => &["utilities-system-monitor-symbolic", "speedometer-symbolic", "tachometer-symbolic", "utilities-system-monitor", "speedometer"],
        '\u{E943}' => &["text-x-script-symbolic", "applications-development-symbolic", "utilities-terminal-symbolic", "text-x-script", "applications-development"],
        '\u{E80F}' => &["go-home-symbolic", "user-home-symbolic", "feather-home-symbolic", "go-home", "user-home"],
        '\u{ED1A}' => &["view-conceal-symbolic", "view-hidden-symbolic", "window-minimize-symbolic", "view-conceal", "view-hidden", "window-minimize"],
        '\u{E8A7}' => &["window-new-symbolic", "preferences-system-windows-symbolic", "window-symbolic", "window-new", "preferences-system-windows"],
        '\u{F272}' => &["find-location-symbolic", "zoom-fit-best-symbolic", "focus-symbolic", "find-location", "zoom-fit-best"],
        '\u{E9D5}' => &["checkbox-symbolic", "checkbox-checked-symbolic", "emblem-ok-symbolic", "task-symbolic", "checkbox", "checkbox-checked"],
        '\u{F0E3}' => &["edit-paste-symbolic", "clipboard-symbolic", "edit-paste", "clipboard", "stash-symbolic"],
        '\u{E7F4}' => &["video-display-symbolic", "computer-symbolic", "preferences-desktop-display-symbolic", "video-display", "computer"],
        '\u{E707}' => &["mark-location-symbolic", "folder-symbolic", "places-symbolic", "mark-location", "folder"],
        '\u{EC15}' => &["video-display-symbolic", "network-wireless-hotspot-symbolic", "media-record-symbolic", "cast-symbolic", "video-display", "media-record"],
        '\u{EF3C}' => &["color-select-symbolic", "applications-graphics-symbolic", "picker-symbolic", "color-select", "applications-graphics"],
        '\u{E776}' => &["preferences-desktop-accessibility-symbolic", "accessibility-symbolic", "preferences-desktop-accessibility", "accessibility"],
        '\u{E70F}' => &["document-edit-symbolic", "accessories-text-editor-symbolic", "edit-symbolic", "document-edit", "accessories-text-editor"],
        '\u{E8D7}' => &["dialog-password-symbolic", "channel-secure-symbolic", "input-keyboard-symbolic", "password-symbolic", "dialog-password", "channel-secure"],
        '\u{E71A}' => &["media-playback-stop-symbolic", "process-stop-symbolic", "media-playback-stop", "process-stop"],
        _ => &[],
    }
}

/// Freedesktop names for a Segoe Fluent Icons glyph, best first.
pub fn glyph_names(glyph: char) -> Vec<String> {
    let mut out = Vec::new();
    match glyph {
        '\u{E850}'..='\u{E859}' => battery(&mut out, (glyph as u32 - 0xE850) * 10, false),
        '\u{E83F}' => battery(&mut out, 100, false),
        '\u{E85A}'..='\u{E862}' => battery(&mut out, (glyph as u32 - 0xE85A) * 10, true),
        '\u{E83E}' => battery(&mut out, 90, true),
        '\u{EA93}' => battery(&mut out, 100, true),
        '\u{EB5E}' => wifi(&mut out, 0),
        '\u{E872}' => wifi(&mut out, 1),
        '\u{E873}' => wifi(&mut out, 2),
        '\u{E874}' => wifi(&mut out, 3),
        '\u{E701}' => wifi(&mut out, 4),
        '\u{E992}' => volume(&mut out, 0),
        '\u{E993}' => volume(&mut out, 1),
        '\u{E994}' => volume(&mut out, 2),
        '\u{E995}' => volume(&mut out, 3),
        '\u{E74F}' => volume(&mut out, 4),
        other => fixed(&mut out, table(other)),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(1);

    fn sandbox(tag: &str) -> PathBuf {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("smooth-icontheme-{}-{}-{}", std::process::id(), tag, n));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16"/></svg>"#;

    #[test]
    fn parses_index_and_picks_by_size_and_kind() {
        let index = "\u{feff}[Icon Theme]\nName = Test Pack\nComment=x\nInherits=Base, hicolor\nDirectories=48x48/apps,scalable/apps,16x16/symbolic/status,symbolic/actions\nScaledDirectories=48x48@2x/apps\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n\n[48x48@2x/apps]\nSize=48\nScale=2\nContext=Applications\nType=Fixed\n\n[scalable/apps]\nSize=64\nMinSize=16\nMaxSize=512\nContext=Applications\nType=Scalable\n\n[16x16/symbolic/status]\nSize=16\nContext=Status\nType=Fixed\n\n[symbolic/actions]\nContext=Actions\nSize=22\nType=Scalable\nMinSize=16\nMaxSize=64\n";
        let t = parse_index("Test", index).unwrap();
        assert_eq!(t.name, "Test Pack");
        assert_eq!(t.inherits, vec!["Base".to_string(), "hicolor".to_string()]);
        assert_eq!(t.dirs.len(), 5);
        let d = |p: &str| t.dirs.iter().find(|d| d.path == p).unwrap();
        assert_eq!(d("48x48/apps").size, 48);
        assert_eq!(d("48x48@2x/apps").scale, 2);
        assert!(d("48x48@2x/apps").symbolic == false);
        assert!(d("scalable/apps").scalable && d("scalable/apps").min == 16 && d("scalable/apps").max == 512);
        assert!(d("16x16/symbolic/status").symbolic);
        assert_eq!(d("16x16/symbolic/status").context, "Status");
        assert!(d("symbolic/actions").symbolic && d("symbolic/actions").scalable);
        assert_eq!(d("symbolic/actions").context, "Actions");
        assert!(parse_index("Bad", "[Other]\nName=x\n").is_err());
        assert!(parse_index("Bad", "[Icon Theme]\nName=x\n").is_err());
    }

    #[test]
    fn scan_finds_packs_and_reports_broken_ones() {
        let root = sandbox("scan");
        write(&root, "Good/index.theme", "[Icon Theme]\nName=Good Pack\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n");
        write(&root, "Good/48x48/apps/demo.svg", SVG);
        write(&root, "Broken/readme.txt", "no theme here");
        write(&root, "Invalid/index.theme", "not an ini");
        let (themes, errors) = Themes::scan(&root);
        assert_eq!(themes.list(), vec![ThemeInfo { id: "Good".into(), name: "Good Pack".into() }]);
        let errs: Vec<&str> = errors.iter().map(|(f, _)| f.as_str()).collect();
        assert!(errs.contains(&"Broken") && errs.contains(&"Invalid"));
        let names = vec!["demo".to_string()];
        let found = themes.lookup("Good", &names, 48, Want::App).unwrap();
        assert_eq!(found.theme, "Good");
        assert!(found.path.ends_with("demo.svg"));
        assert!(!found.symbolic);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn inherits_hicolor_and_symlinked_files() {
        let root = sandbox("inherit");
        write(&root, "Child/index.theme", "[Icon Theme]\nName=Child\nInherits=Base\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n");
        write(&root, "Child/48x48/apps/alias.svg", "../../scalable/apps/real.svg");
        write(&root, "Child/scalable/apps/real.svg", SVG);
        write(&root, "Base/index.theme", "[Icon Theme]\nName=Base\nInherits=Child\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n");
        write(&root, "Base/48x48/apps/from-base.svg", SVG);
        write(&root, "hicolor/index.theme", "[Icon Theme]\nName=Hicolor\nDirectories=48x48/apps\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n");
        write(&root, "hicolor/48x48/apps/only-hicolor.svg", SVG);
        let (themes, errors) = Themes::scan(&root);
        assert!(errors.is_empty(), "{errors:?}");
        // A cycle in Inherits must not loop.
        let base = themes.lookup("Child", &["from-base".into()], 48, Want::App).unwrap();
        assert_eq!(base.theme, "Base");
        let hicolor = themes.lookup("Child", &["only-hicolor".into()], 48, Want::App).unwrap();
        assert_eq!(hicolor.theme, "hicolor");
        // A symlink checked out as text on Windows resolves to the real file.
        let alias = themes.lookup("Child", &["alias".into()], 48, Want::App).unwrap();
        assert!(alias.path.ends_with("real.svg"));
        assert!(std::fs::read_to_string(&alias.path).unwrap().contains("<svg"));
        assert!(themes.lookup("Child", &["missing".into()], 48, Want::App).is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn symbolic_names_prefer_symbolic_folders_and_candidates() {
        let root = sandbox("symbolic");
        write(
            &root,
            "Pack/index.theme",
            "[Icon Theme]\nName=Pack\nDirectories=48x48/apps,48x48/status,24x24/symbolic/status,16x16/symbolic/status\n\n[48x48/apps]\nSize=48\nContext=Applications\nType=Fixed\n\n[48x48/status]\nSize=48\nContext=Status\nType=Fixed\n\n[24x24/symbolic/status]\nSize=24\nContext=Status\nType=Fixed\n\n[16x16/symbolic/status]\nSize=16\nContext=Status\nType=Fixed\n",
        );
        write(&root, "Pack/48x48/apps/audio-volume-high.svg", SVG);
        write(&root, "Pack/48x48/status/audio-volume-low.svg", SVG);
        write(&root, "Pack/24x24/symbolic/status/audio-volume-low-symbolic.svg", SVG);
        write(&root, "Pack/16x16/symbolic/status/network-wireless-signal-excellent-symbolic.svg", SVG);
        let (themes, _) = Themes::scan(&root);
        // Symbolic folders are used for glyphs, even when a coloured picture exists.
        let names = glyph_names('\u{E993}');
        let f = themes.lookup("Pack", &names, 24, Want::Symbolic).unwrap();
        assert!(f.symbolic && f.path.ends_with("audio-volume-low-symbolic.svg"));
        let wifi = themes.lookup("Pack", &glyph_names('\u{E701}'), 24, Want::Symbolic).unwrap();
        assert!(wifi.symbolic && wifi.path.ends_with("network-wireless-signal-excellent-symbolic.svg"));
        // A missing symbolic glyph finds nothing here rather than a coloured app icon.
        assert!(themes.lookup("Pack", &glyph_names('\u{E713}'), 24, Want::Symbolic).is_none());
        // App lookups skip symbolic folders and fall back to plain names.
        let app = themes.lookup("Pack", &["audio-volume-high".into()], 48, Want::App).unwrap();
        assert!(app.path.ends_with("48x48/apps/audio-volume-high.svg"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn app_aliases_and_direct_names() {
        let first = |k: &str| app_names(k).into_iter().next().unwrap_or_default();
        assert_eq!(first(r"C:\Program Files\Google\Chrome\Application\chrome.exe"), "google-chrome");
        assert_eq!(first(r"C:\Users\x\AppData\Local\Programs\Microsoft VS Code\Code.exe"), "code");
        assert_eq!(first("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "spotify");
        assert_eq!(first("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"), "accessories-calculator");
        assert_eq!(first("Microsoft.Windows.Explorer"), "org.gnome.nautilus");
        assert_eq!(first("SmoothDesktop.Files"), "org.gnome.nautilus");
        assert_eq!(first("SmoothDesktop.Tasks"), "utilities-system-monitor");
        assert_eq!(first(r"C:\Windows\explorer.exe"), "org.gnome.nautilus");
        assert_eq!(first(r"C:\Windows\System32\Taskmgr.exe"), "utilities-system-monitor");
        assert_eq!(first("Mozilla.Firefox_abc123!App"), "firefox");
        assert_eq!(first(r"C:\Program Files\VideoLAN\VLC\vlc.exe"), "vlc");
        assert!(app_names("steam:12345").is_empty());
        assert!(app_names("").is_empty());
        // Unknown programs still try the exe stem and the app part of the package id.
        let names = app_names(r"C:\Tools\MyTool.exe");
        assert_eq!(names.first().map(String::as_str), Some("mytool"));
        let names = app_names("Publisher.SomeApp_8wekyb3d8bbwe!App");
        assert!(names.contains(&"someapp".to_string()));
        // No duplicate names.
        for k in [r"C:\x\Code.exe", "SpotifyAB.SpotifyMusic_x!Spotify", "SmoothDesktop.Files"] {
            let v = app_names(k);
            let mut u = v.clone();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), v.len(), "duplicates in {v:?}");
        }
    }

    #[test]
    fn glyph_names_cover_ui_symbols() {
        let g = glyph_names('\u{E713}');
        assert_eq!(g.first().map(String::as_str), Some("preferences-system-symbolic"));
        let play = glyph_names('\u{F5B0}');
        assert!(play.contains(&"media-playback-start-symbolic".to_string()));
        let hi = glyph_names('\u{E995}');
        assert!(hi.contains(&"audio-volume-high-symbolic".to_string()));
        let muted = glyph_names('\u{E74F}');
        assert!(muted.contains(&"audio-volume-muted-symbolic".to_string()));
        let wifi = glyph_names('\u{E701}');
        assert!(wifi.contains(&"network-wireless-signal-excellent-symbolic".to_string()));
        let charging = glyph_names('\u{EA93}');
        assert!(charging.contains(&"battery-level-100-charging-symbolic".to_string()));
        let full = glyph_names('\u{E83F}');
        assert!(full.contains(&"battery-level-100-symbolic".to_string()));
        let low = glyph_names('\u{E850}');
        assert!(low.contains(&"battery-level-0-symbolic".to_string()));
        assert!(glyph_names('?').is_empty());
        // Every match arm of the table is reachable: a few more well-known ones.
        assert!(glyph_names('\u{E711}').contains(&"window-close-symbolic".to_string()));
        assert!(glyph_names('\u{E721}').contains(&"system-search-symbolic".to_string()));
        assert!(glyph_names('\u{E72E}').contains(&"system-lock-screen-symbolic".to_string()));
        assert!(glyph_names('\u{E8B7}').contains(&"folder-symbolic".to_string()));
    }

    #[test]
    fn catalog_packs_and_zip_rules_map_into_themes() {
        let packs = catalog();
        assert!(packs.len() >= 4);
        let mut ids = HashSet::new();
        for p in packs {
            assert!(ids.insert(p.id), "duplicate pack id {}", p.id);
            assert!(!p.id.contains('/') && !p.name.is_empty() && !p.note.is_empty());
            assert!(!p.archives.is_empty());
            for a in p.archives {
                assert!(a.url.starts_with("https://codeload.github.com/"), "{}", a.url);
                assert!(a.limit_mb > 0);
                assert!(!a.rules.is_empty());
            }
        }
        let colloid = pack("Colloid").expect("Colloid is offered").archives[0];
        assert_eq!(zip_destination("Colloid-icon-theme-main/src/apps/scalable/google-chrome.svg", colloid.rules).as_deref(), Some("Colloid/apps/scalable/google-chrome.svg"));
        assert_eq!(zip_destination("Colloid-icon-theme-main/links/actions/symbolic/open-menu-symbolic.svg", colloid.rules).as_deref(), Some("Colloid/actions/symbolic/open-menu-symbolic.svg"));
        assert_eq!(zip_destination("Colloid-icon-theme-main/bold/apps/symbolic/x.svg", colloid.rules), None);
        assert_eq!(zip_destination("Colloid-icon-theme-main/index.theme", colloid.rules), None);
        let candy = pack("candy-icons").expect("Candy is offered").archives[0];
        assert_eq!(zip_destination("candy-icons-master/index.theme", candy.rules).as_deref(), Some("candy-icons/index.theme"));
        assert_eq!(zip_destination("candy-icons-master/../evil.svg", candy.rules), None);
        assert_eq!(zip_destination("only-a-folder", candy.rules), None);
        let numix = pack("Numix-Circle").expect("Numix is offered");
        assert_eq!(numix.archives.len(), 2);
        assert_eq!(zip_destination("numix-icon-theme-circle-master/Numix-Circle/index.theme", numix.archives[0].rules).as_deref(), Some("Numix-Circle/index.theme"));
        assert_eq!(zip_destination("numix-icon-theme-master/Numix/index.theme", numix.archives[1].rules).as_deref(), Some("Numix/index.theme"));
        // A destination taken from the catalog never climbs out of the icon-themes folder.
        for p in packs {
            for a in p.archives {
                for (prefix, folder) in a.rules {
                    let entry = format!("repo-main/{}icon.svg", prefix);
                    if let Some(dest) = zip_destination(&entry, a.rules) {
                        assert!(!dest.contains("..") && !dest.starts_with('/'), "{dest}");
                        assert!(dest.starts_with(folder), "{dest}");
                    }
                }
            }
        }
    }
}
