//! Custom JSON visualizer themes and safe DirectComposition expression compiler.
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Built-in base style used when a custom JSON visualizer has no explicit `layers` (or as a fallback).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VizBase {
    Glow,
    #[default]
    Bars,
    Wave,
    Border,
    Rings,
    Mirror,
    Dots,
    Spark,
}

impl VizBase {
    pub fn mode(self) -> u8 {
        match self {
            VizBase::Glow => 0,
            VizBase::Bars => 1,
            VizBase::Wave => 2,
            VizBase::Border => 3,
            VizBase::Rings => 4,
            VizBase::Mirror => 5,
            VizBase::Dots => 6,
            VizBase::Spark => 7,
        }
    }
}

/// Primitive geometry drawn by a custom layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VizShape {
    #[default]
    Rect,
    Circle,
    Ring,
}

/// One reactive drawing layer inside a custom JSON visualizer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VizLayer {
    pub shape: VizShape,
    /// How many copies of this layer to emit (`1..=48`). Index `i` is `0..repeat`.
    pub repeat: usize,
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
    pub radius: String,
    pub stroke: String,
    pub alpha: f32,
    /// Optional hex colour override (e.g. `"#7aa2f7"`). Empty = follow album/accent colour.
    pub color: String,
}

impl Default for VizLayer {
    fn default() -> Self {
        Self {
            shape: VizShape::Rect,
            repeat: 1,
            x: "cx".into(),
            y: "cy".into(),
            w: "8 * scale".into(),
            h: "8 * scale + 20 * scale * b0".into(),
            radius: "4 * scale".into(),
            stroke: "2 * scale".into(),
            alpha: 0.85,
            color: String::new(),
        }
    }
}

/// User-defined visualizer theme loaded from `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<id>.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomViz {
    pub name: String,
    pub base: VizBase,
    /// Draw behind the taskbar pills (`true`) or above them (`false`).
    pub behind: bool,
    pub alpha: f32,
    /// Optional hex colour override (e.g. `"#e56b6f"`). Empty = follow album/accent colour.
    pub color: String,
    pub count: usize,
    pub thickness: f32,
    pub height: f32,
    pub gap: f32,
    pub layers: Vec<VizLayer>,
}

impl Default for CustomViz {
    fn default() -> Self {
        Self {
            name: "Custom".into(),
            base: VizBase::Bars,
            behind: false,
            alpha: 0.88,
            color: String::new(),
            count: 24,
            thickness: 3.0,
            height: 22.0,
            gap: 6.0,
            layers: vec![],
        }
    }
}

impl CustomViz {
    pub fn repair(&mut self, fallback_name: &str) {
        if self.name.trim().is_empty() {
            self.name = fallback_name.to_string();
        }
        self.alpha = if self.alpha.is_finite() { self.alpha.clamp(0.05, 1.0) } else { 0.88 };
        self.count = self.count.clamp(4, 64);
        self.thickness = if self.thickness.is_finite() { self.thickness.clamp(1.0, 16.0) } else { 3.0 };
        self.height = if self.height.is_finite() { self.height.clamp(4.0, 48.0) } else { 22.0 };
        self.gap = if self.gap.is_finite() { self.gap.clamp(1.0, 20.0) } else { 6.0 };
        if self.layers.len() > 16 {
            self.layers.truncate(16);
        }
        for layer in &mut self.layers {
            layer.repeat = layer.repeat.clamp(1, 48);
            layer.alpha = if layer.alpha.is_finite() { layer.alpha.clamp(0.05, 1.0) } else { 0.85 };
        }
    }
}

/// Starter example written into `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\example-neon-rings.json`
/// when the user opens the visualizers folder for the first time.
pub const EXAMPLE_JSON: &str = r#"{
  "name": "Neon Rings (Example)",
  "base": "rings",
  "behind": true,
  "alpha": 0.82,
  "color": "",
  "layers": [
    {
      "shape": "ring",
      "repeat": 5,
      "x": "left + (i + 0.5) * (span / n) - (14 + 26 * b0) * scale / 2",
      "y": "top - 6 * scale - (14 + 26 * b0) * scale",
      "w": "(14 + 26 * b0) * scale",
      "h": "(14 + 26 * b0) * scale",
      "stroke": "(1.5 + 2.5 * b1) * scale",
      "alpha": 0.78
    }
  ]
}
"#;

/// Scan `dir` for `*.json` custom visualizer files.
/// Returns the valid themes sorted by display name and the skipped files with the reason.
pub fn scan(dir: &Path) -> (Vec<(String, CustomViz)>, Vec<(String, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return (vec![], vec![]) };
    let mut out = vec![];
    let mut issues = vec![];
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")) {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            match load_file(&path, stem) {
                Ok(viz) => out.push((stem.to_string(), viz)),
                Err(reason) => issues.push((path.file_name().and_then(|s| s.to_str()).unwrap_or(stem).to_string(), reason)),
            }
        }
    }
    out.sort_by(|a, b| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()));
    issues.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    (out, issues)
}

/// List all valid `*.json` custom visualizer files in `dir`, sorted by display name.
pub fn list(dir: &Path) -> Vec<(String, CustomViz)> {
    scan(dir).0
}

/// Load a specific custom visualizer by file stem `id` from `dir`.
pub fn load(dir: &Path, id: &str) -> Option<CustomViz> {
    if id.is_empty() || id.contains(['/', '\\', '.']) {
        return None;
    }
    load_file(&dir.join(format!("{id}.json")), id).ok()
}

/// Variables available to layer expressions, used to validate themes on load.
const EXPR_VARS: &[(&str, f32)] = &[
    ("i", 0.0),
    ("n", 1.0),
    ("left", 0.0),
    ("right", 100.0),
    ("top", 0.0),
    ("bottom", 100.0),
    ("cx", 50.0),
    ("cy", 50.0),
    ("span", 100.0),
    ("scale", 1.0),
];

fn valid_expr(expr: &str) -> bool {
    compile_expr(expr, EXPR_VARS).is_some()
}

fn valid_color(color: &str) -> bool {
    color.trim().is_empty() || crate::color::Color::parse(color).is_some()
}

fn load_file(path: &Path, fallback_name: &str) -> Result<CustomViz, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("cannot read file ({e})"))?;
    if raw.trim().is_empty() {
        return Err("file is empty".into());
    }
    let mut viz: CustomViz = serde_json::from_str(&raw).map_err(|e| format!("invalid JSON ({e})"))?;
    viz.repair(fallback_name);
    if !valid_color(&viz.color) {
        return Err(format!("invalid colour \"{}\" (use #rrggbb)", viz.color));
    }
    for (idx, layer) in viz.layers.iter().enumerate() {
        let n = idx + 1;
        for (field, expr) in [("x", &layer.x), ("y", &layer.y), ("w", &layer.w), ("h", &layer.h)] {
            if !valid_expr(expr) {
                return Err(format!("layer {n} has an invalid {field} expression"));
            }
        }
        if matches!(layer.shape, VizShape::Rect) && !valid_expr(&layer.radius) {
            return Err(format!("layer {n} has an invalid radius expression"));
        }
        if matches!(layer.shape, VizShape::Ring) && !valid_expr(&layer.stroke) {
            return Err(format!("layer {n} has an invalid stroke expression"));
        }
        if !valid_color(&layer.color) {
            return Err(format!("layer {n} has an invalid colour \"{}\" (use #rrggbb)", layer.color));
        }
    }
    Ok(viz)
}

/// Ensure `dir` exists and contains at least the starter example file if empty.
pub fn ensure_example(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    if list(dir).is_empty() {
        let _ = std::fs::write(dir.join("example-neon-rings.json"), EXAMPLE_JSON);
    }
}

/// Compile a user math expression into a safe DirectComposition expression string.
/// Supports numbers, `+ - * / ( ) ,`, `b0..b4` (`p.a..p.e`, the property-set keys animated by `BarViz`),
/// scalar `vars`, and safe math functions.
pub fn compile_expr(expr: &str, vars: &[(&str, f32)]) -> Option<String> {
    let s = expr.trim();
    if s.is_empty() || s.len() > 256 {
        return None;
    }
    let mut out = String::with_capacity(s.len() + 16);
    let bytes = s.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if ch.is_ascii_whitespace() {
            out.push(' ');
            idx += 1;
        } else if ch.is_ascii_digit() || ch == '.' {
            let start = idx;
            while idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b'.') {
                idx += 1;
            }
            out.push_str(&s[start..idx]);
        } else if matches!(ch, '+' | '-' | '*' | '/' | '(' | ')' | ',') {
            out.push(ch);
            idx += 1;
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let start = idx;
            while idx < bytes.len() && (bytes[idx].is_ascii_alphanumeric() || bytes[idx] == b'_') {
                idx += 1;
            }
            let ident = &s[start..idx];
            if let Some((_, val)) = vars.iter().find(|(k, _)| *k == ident) {
                out.push_str(&format!("{val:.4}"));
            } else {
                let mapped = match ident {
                    // `BarViz` stores the five audio bands under the keys `a..e` (see `BAR` in parts.rs),
                    // so custom expressions must reference `p.a..p.e`, not `p.b0..p.b4`.
                    "b0" => "p.a",
                    "b1" => "p.b",
                    "b2" => "p.c",
                    "b3" => "p.d",
                    "b4" => "p.e",
                    "pi" => "3.1415926",
                    "abs" | "Abs" => "Abs",
                    "min" | "Min" => "Min",
                    "max" | "Max" => "Max",
                    "clamp" | "Clamp" => "Clamp",
                    "sin" | "Sin" => "Sin",
                    "cos" | "Cos" => "Cos",
                    "sqrt" | "Sqrt" => "Sqrt",
                    "pow" | "Pow" => "Pow",
                    "floor" | "Floor" => "Floor",
                    "ceil" | "Ceil" => "Ceil",
                    "round" | "Round" => "Round",
                    _ => return None,
                };
                out.push_str(mapped);
            }
        } else {
            return None;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_json_parses_and_compiles() {
        let mut viz: CustomViz = serde_json::from_str(EXAMPLE_JSON).unwrap();
        viz.repair("example");
        assert_eq!(viz.base, VizBase::Rings);
        assert_eq!(viz.layers.len(), 1);
        let expr = compile_expr(&viz.layers[0].w, &[("scale", 1.0)]).unwrap();
        assert!(expr.contains("p.a"));
    }

    #[test]
    fn band_names_compile_to_property_set_keys() {
        let vars = [("scale", 1.0)];
        for (src, want) in [("b0", "p.a"), ("b1", "p.b"), ("b2", "p.c"), ("b3", "p.d"), ("b4", "p.e")] {
            assert_eq!(compile_expr(src, &vars).as_deref(), Some(want));
        }
        let expr = compile_expr("(3 + 22 * (b0 + b1 + b2 + b3 + b4)) * scale", &vars).unwrap();
        assert!(!expr.contains("p.b0") && !expr.contains("p.b1"), "unexpected band key in {expr}");
        for key in ["p.a", "p.b", "p.c", "p.d", "p.e"] {
            assert!(expr.contains(key), "missing {key} in {expr}");
        }
    }

    #[test]
    fn unsafe_identifiers_are_rejected() {
        assert!(compile_expr("system('calc')", &[]).is_none());
        assert!(compile_expr("b0 + unknown_var", &[]).is_none());
        assert_eq!(compile_expr("max(4, 10 * b2 + i)", &[("i", 2.0)]).as_deref(), Some("Max(4, 10 * p.c + 2.0000)"));
    }

    #[test]
    fn two_layer_sunset_rings_theme_parses() {
        const SUNSET: &str = r##"{
  "name": "Sunset Rings",
  "base": "rings",
  "behind": true,
  "alpha": 0.9,
  "color": "#ff8a4c",
  "layers": [
    {
      "shape": "ring",
      "repeat": 5,
      "x": "left + (i + 0.5) * (span / n) - (16 + 28 * b0) * scale / 2",
      "y": "top - 6 * scale - (16 + 28 * b0) * scale",
      "w": "(16 + 28 * b0) * scale",
      "h": "(16 + 28 * b0) * scale",
      "stroke": "(1.5 + 3 * b1) * scale",
      "alpha": 0.8
    },
    {
      "shape": "rect",
      "repeat": 3,
      "x": "left + 12 * scale + i * ((span - 24 * scale) / n)",
      "y": "top - 6 * scale - i * 4 * scale - 8 * b2 * scale",
      "w": "(span - 24 * scale) / n",
      "h": "(2 + 4 * b3) * scale",
      "radius": "2 * scale",
      "alpha": 0.55,
      "color": "#ffd166"
    }
  ]
}"##;
        let dir = std::env::temp_dir().join(format!("smooth-viz-sunset-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("barbar.json"), SUNSET).unwrap();
        let (themes, issues) = scan(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(issues.is_empty(), "unexpected issues: {issues:?}");
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].0, "barbar");
        assert_eq!(themes[0].1.name, "Sunset Rings");
        assert_eq!(themes[0].1.base, VizBase::Rings);
        assert_eq!(themes[0].1.layers.len(), 2);
        assert!(themes[0].1.behind);
    }

    #[test]
    fn scan_keeps_valid_themes_and_reports_invalid_files() {
        let dir = std::env::temp_dir().join(format!("smooth-viz-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("good.json"), EXAMPLE_JSON).unwrap();
        std::fs::write(dir.join("empty.json"), "").unwrap();
        std::fs::write(dir.join("broken.json"), "{ \"name\": ").unwrap();
        std::fs::write(dir.join("bad-expr.json"), r#"{"name":"Bad","layers":[{"x":"b0 + nope"}]}"#).unwrap();
        std::fs::write(dir.join("bad-color.json"), r##"{"name":"Bad","color":"#zzzzzz"}"##).unwrap();
        let (themes, issues) = scan(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].1.name, "Neon Rings (Example)");
        let files: Vec<&str> = issues.iter().map(|(f, _)| f.as_str()).collect();
        assert_eq!(files, ["bad-color.json", "bad-expr.json", "broken.json", "empty.json"]);
        assert!(issues.iter().any(|(f, r)| f == "empty.json" && r == "file is empty"));
        assert!(issues.iter().any(|(f, r)| f == "bad-expr.json" && r.contains("layer 1") && r.contains("x")));
        assert!(issues.iter().any(|(f, r)| f == "bad-color.json" && r.contains("colour")));
    }
}
