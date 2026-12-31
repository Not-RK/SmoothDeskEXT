# Music Visualizer Themes

SmoothDeskEXT ships with 9 built-in visualizer styles (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`). The `Custom` style loads JSON themes from your own folder, so you can build your own shapes without touching the code.

## Quick start

1. Open **Settings -> Bar -> Music** and enable **Music visualizer**.
2. Pick **Custom** in **Visualizer style**.
3. Click **Open folder** (or go to `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`).
4. Drop a `.json` theme file in the folder.
5. Open the **Custom theme** dropdown and pick your theme. The folder is re-read every time the picker opens, and the **Reload** button re-reads it on demand.

When the folder has no valid themes, SmoothDeskEXT writes `example-neon-rings.json` there for you (already placed above the bar so it is visible with `behind: true`).

## Where themes live

| What | Where |
|---|---|
| Theme files | `%LOCALAPPDATA%\SmoothDeskEXT\visualizers\<name>.json` |
| Theme id | The file name without `.json` (stored in `config.toml` as `visualizer_custom`; renaming the file resets the selection to the first valid theme) |
| Starter example | `example-neon-rings.json`, written automatically only when the folder has no valid themes |
| Config keys (`config.toml` `[bar]`) | `visualizer = true`, `visualizer_style = "custom"`, `visualizer_custom = "<file stem>"` |
| In-app controls | **Settings -> Bar -> Music**: visualizer toggle, **Visualizer style** dropdown, **Custom theme** dropdown, **Open folder**, **Reload** |
| Invalid theme warnings | Red row in the **Custom theme** dropdown + `Skipped N invalid theme(s) - ...` note under **Custom** in Settings |

Re-read behaviour: opening the **Custom theme** dropdown re-scans the folder automatically (and bumps `viz_version` so the overlay rebuilds), the **Reload** button re-scans on demand, and the folder is also scanned at startup and when opening it. Invalid files are skipped with a warning; valid themes still load.

## Coordinate system and visibility (read first)

The visualizer draws on a full-screen overlay behind your windows, and the taskbar is a row of glass pills. Every expression sees the pill row like this:

```text
left ................ cx ................ right
                     top
                      |  pill row (glass pills + icons)
                     bottom
```

- `left`, `right`, `top`, `bottom` are the outer edges of the pill row, `cx`/`cy` are its centre, `span` is `right - left`, and `scale` is the DPI scale (always multiply pixel sizes by `scale`).
- `x` and `y` are the **top-left corner** of a shape.
- `behind: true` draws your layers **under the pill glass**. Anything inside the pill row (`top..bottom`) is covered by the pills and looks invisible. For a **bottom bar** the visible area is **above** the pills (`y` smaller than `top`); for a **top bar** it is **below** them (`y` larger than `bottom`). The built-in `Bars` style, for example, puts bars at `y = top - 5 * scale - h`.
- `behind: false` draws layers **on top of** the pills and icons. This is always visible, but it can cover icons or text, so keep shapes small or translucent, or place them just outside the pill row.
- Layers draw in array order: the first layer is at the back, the last is at the front.

Rule of thumb: **never centre layers on `cy` when `behind` is `true`** - that is the most common reason a perfectly valid theme shows nothing.

## Theme file format

A theme is a single JSON object. Every field is optional except `name` is recommended (it falls back to the file name).

| Field | Type | Default | Meaning |
|---|---|---|---|
| `name` | string | file name | Shown in the theme picker. |
| `base` | string | `"bars"` | Base drawing mode: `glow`, `bars`, `wave`, `border`, `rings`, `mirror`, `dots`, `spark`. Used when `layers` is empty. |
| `behind` | bool | `false` | `true` draws under the taskbar pills (place layers above `top` for a bottom bar / below `bottom` for a top bar, see [Coordinate system and visibility](#coordinate-system-and-visibility-read-first)), `false` draws on top of the pills. |
| `alpha` | number | `0.88` | Base opacity, clamped to `0.05..1.0`. |
| `color` | string | `""` (follow album/accent colour) | Optional `#rrggbb` colour override. |
| `count` | integer | `24` | Bar count for bar-like bases, clamped to `4..64`. |
| `thickness` | number | `3.0` | Bar thickness, clamped to `1..16`. |
| `height` | number | `22.0` | Bar height, clamped to `4..48`. |
| `gap` | number | `6.0` | Gap between bars, clamped to `1..20`. |
| `layers` | array | `[]` | Custom shapes. When non-empty, layers are drawn instead of the base mode. Up to 16 layers, each with up to 48 copies. |

### Layer fields

| Field | Type | Default | Meaning |
|---|---|---|---|
| `shape` | string | `"rect"` | `rect`, `circle`, or `ring`. |
| `repeat` | integer | `1` | How many copies of the layer to draw (`1..48`). Index is `i`. |
| `x`, `y` | expression | `"cx"`, `"cy"` | Top-left position of the shape. |
| `w`, `h` | expression | `"8 * scale"`, `"8 * scale + 20 * scale * b0"` | Width and height. |
| `radius` | expression | `"4 * scale"` | Corner radius (used by `rect` only). |
| `stroke` | expression | `"2 * scale"` | Ring thickness (used by `ring` only). |
| `alpha` | number | `0.85` | Layer opacity, clamped to `0.05..1.0`. |
| `color` | string | `""` | Optional `#rrggbb` override; empty follows the theme colour. |

### Expressions

Layer expressions are small math formulas (max 256 characters) evaluated live with the audio.

| Name | Meaning |
|---|---|
| `b0` .. `b4` | Live audio bands (bass to treble), roughly `0..1`. |
| `i` | Copy index, `0 .. n-1`. |
| `n` | Number of copies (`repeat`). |
| `left`, `right` | Left/right edge of the taskbar pill span. |
| `top`, `bottom` | Top/bottom edge of the pill span. |
| `cx`, `cy` | Centre of the pill span. |
| `span` | Width of the pill span. |
| `scale` | DPI scale factor. |
| `pi` | 3.1415926. |

Operators: `+ - * / ( ) ,`. Functions (case-insensitive): `abs`, `min`, `max`, `clamp`, `sin`, `cos`, `sqrt`, `pow`, `floor`, `ceil`, `round`.

Anything else (unknown names, quotes, function calls outside the list) makes the theme invalid.

## Examples

### Sunset Rings

```json
{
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
}
```

### Pulse Dots

```json
{
  "name": "Pulse Dots",
  "base": "dots",
  "behind": true,
  "alpha": 0.9,
  "color": "#7aa2f7",
  "layers": [
    {
      "shape": "circle",
      "repeat": 9,
      "x": "left + (i + 0.5) * (span / n) - (8 + 14 * b0) * scale / 2",
      "y": "top - 6 * scale - (8 + 14 * b0) * scale",
      "w": "(8 + 14 * b0) * scale",
      "h": "(8 + 14 * b0) * scale",
      "alpha": 0.85
    }
  ]
}
```

### Mirror Bars

```json
{
  "name": "Mirror Bars",
  "base": "mirror",
  "behind": false,
  "alpha": 0.9,
  "count": 40,
  "thickness": 3,
  "height": 30,
  "gap": 4,
  "layers": []
}
```

## Prompt for AI theme generators

Paste this when asking an AI (Claude, ChatGPT, etc.) to write a theme, so the result is actually visible on the bar:

```text
Write a SmoothDeskEXT music visualizer theme as one JSON object (no comments, no trailing commas, no markdown).

Fields: name (string), base ("bars"), behind (bool), alpha (0.05..1.0), color ("#rrggbb" or ""), layers (array, max 16).
Each layer: shape ("rect" | "circle" | "ring"), repeat (1..48), x, y, w, h, optional radius (rect only), optional stroke (ring only), alpha (0.05..1.0), color ("#rrggbb" or "").
x, y, w, h, radius, stroke are expression strings (max 256 characters each), not numbers.

Expression rules:
- Variables: b0 b1 b2 b3 b4 (audio bands 0..1), i (copy index), n (repeat), left right top bottom (pill-row edges), cx cy (pill-row centre), span (pill-row width), scale (DPI).
- Operators: + - * / ( ) ,  Functions: abs min max clamp sin cos sqrt pow floor ceil round. Nothing else; no quotes or unknown names.
- Multiply every pixel size by scale. x/y are the shape's top-left corner.

Visibility rules (critical):
- The taskbar is a pill row between top and bottom; with "behind": true everything inside that row is hidden behind the pill glass.
- With "behind": true, place every layer OUTSIDE the pill row: for a bottom taskbar use y = top - gap*scale - h (bars rise above the bar); for a top taskbar use y = bottom + gap*scale. Do NOT centre bars or rings on cy.
- With "behind": false layers draw on top of the pills/icons; keep them small or translucent.
- Layers draw in array order (first = back, last = front).

Return only the JSON.
```

Common mistakes AI themes make (all avoidable with the rules above):

| Mistake | Why it breaks |
|---|---|
| Bars at `y = cy - h/2` with `"behind": true` | Drawn inside the pill row, hidden behind the pill glass |
| `y = cy - h` (bottom of bar at centre) | Still inside the pill row, only the top few pixels peek out |
| CSS colours like `"rgba(...)"`, `"cyan"`, `"#fff"` | Only `#rrggbb` (or empty) is accepted; the theme is skipped with a warning |
| `"h": 20` (number instead of string) | `h` must be an expression string, e.g. `"20 * scale"` |
| Unknown names like `height`, `bar`, `bar_count`, `lerp` | Rejected by the expression validator; the theme is skipped |
| Trailing commas or comments in JSON | Rejected as invalid JSON |

## Invalid themes

A theme that fails validation is skipped with a warning instead of breaking the app:

- The **Custom theme** picker shows a red `N invalid theme(s) skipped - see Settings` row.
- **Settings -> Bar -> Music** shows `Skipped N invalid theme(s) - file: reason` with up to 6 details.

A file is rejected when it is empty, is not valid JSON, has a colour that is not `#rrggbb`, or has an invalid layer expression (for example an unknown variable). Fix the file and reopen the picker (or click **Reload**); the warning disappears once it loads.

## How it works (repository map for contributors / AI agents)

| File | Responsibility |
|---|---|
| `crates/core/src/visualizer.rs` | Theme schema (`CustomViz`, `VizLayer`, `VizBase`, `VizShape`), `EXAMPLE_JSON`, `scan()` / `list()` / `load()` / `ensure_example()`, validation (`load_file`, `repair`), and the sandboxed `compile_expr()` expression compiler. Unit tests cover parsing, validation and band-key compilation. |
| `crates/core/src/config.rs` | `VisualizerStyle` enum (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`) and `Bar.visualizer`, `Bar.visualizer_style`, `Bar.visualizer_custom`. |
| `crates/compose/src/parts.rs` | `BarViz::new()` / `BarViz::custom()` / `BarViz::build()`: built-in modes `0..=7` and custom layer rendering (`rect`, `circle`, `ring`) with `CompositionPropertySet` band keys `BAR = a..e`, `set()` level smoothing, and `color()` updates. |
| `crates/shell/src/state.rs` | `State.custom_vizs`, `State.custom_viz_errors`, `State.viz_version`, `reload_custom_vizs()`, `active_custom_viz()`; `Act::VizReload` / `Act::VizOpenFolder`; `Menu::VizStyle` / `Menu::VizCustom`. |
| `crates/shell/src/acts.rs` | Handles `Act::VizReload` / `Act::VizOpenFolder`; opening `Menu::VizCustom` auto-reloads themes and bumps `viz_version`. |
| `crates/shell/src/overlay.rs` | Maps `VisualizerStyle` to modes, builds `BarViz::custom()` or `BarViz::new()`, rebuilds when `(mode, custom id, viz_version, pill bounds)` changes, honours `behind`, and falls back to the built-in base style if a custom build fails. |
| `crates/shell/src/views/settings.rs` | **Settings -> Bar -> Music**: toggle, **Visualizer style** dropdown, **Custom theme** dropdown, **Open folder**, **Reload**, and the `Skipped N invalid theme(s)` note. |
| `crates/shell/src/views/menu.rs` | `Menu::VizStyle` (9 styles) and `Menu::VizCustom` (theme list by display `name`, red invalid-theme summary row, **Open folder**, **Reload**). Labels are plain literals (not `tr("...")`). |
| `docs/VISUALIZERS.md` | This user + contributor guide (schema, geometry, examples, AI prompt, troubleshooting, repo map). |

Key gotchas when changing visualizer code:

- Custom expressions use the user-facing names `b0..b4`, but `compile_expr()` must emit `p.a..p.e` because `BarViz` stores/animated the five bands under the `BAR` keys `a..e`. If those names drift apart, custom layers using audio bands fail to build and the theme renders nothing (covered by `band_names_compile_to_property_set_keys`).
- `x`/`y` are the shape's top-left corner, and `behind: true` places the visual under the pill glass, so layers centred on `cy` are hidden. See [Coordinate system and visibility](#coordinate-system-and-visibility-read-first).
- Invalid theme files never abort the scan: `scan()` returns `(valid themes, issues)` and the UI reports the skipped files.
- Keep new UI strings in `settings.rs` / `menu.rs` as plain string literals unless they are added to `crates/core/src/i18n.rs` (see the translation integrity test in `AGENTS.md`).
- To add a built-in style: extend `VisualizerStyle` (`config.rs`), `VizBase` + `mode()` (`visualizer.rs`), the `overlay.rs` mapping, the labels in `views/settings.rs` and `views/menu.rs`, the `BarViz::build()` match arm (`parts.rs`), and this doc.

## Troubleshooting

- **Theme not listed**: make sure the file ends in `.json` and has no syntax errors (a trailing comma is not allowed in JSON). Reopen the **Custom theme** dropdown (it auto-reloads) or click **Reload**.
- **Nothing shows on the taskbar**: the visualizer only runs while music is playing and while the bar is visible (a window covering the bar hides it). Also make sure the running exe is a build that includes the custom visualizer fix (band keys `p.a..p.e`).
- **Theme loaded but nothing visible**: with `behind: true` the theme is drawn under the taskbar pills, so layers placed around `cy` (inside the pill row) are covered by the pill glass. For a bottom bar, draw above the pills with `top - ...` (for example `"y": "top - 6 * scale - (3 + 22 * b0) * scale"`); for a top bar, draw below them with `bottom + ...`. Alternatively set `"behind": false` to draw on top of the pills.
- **Theme looks dim**: `behind: true` draws under the pills; set it to `false` to draw on top.
- **Custom theme shows the built-in base instead**: the custom build failed at runtime and the overlay fell back to the theme's `base` style; check for expressions the validator accepted but DirectComposition rejects, and report the theme.
