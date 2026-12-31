# Music Visualizer Themes

SmoothDeskEXT ships with 9 built-in visualizer styles (`Glow`, `Bars`, `Wave`, `Border`, `Rings`, `Mirror`, `Dots`, `Spark`, `Custom`). The `Custom` style loads JSON themes from your own folder, so you can build your own shapes without touching the code.

## Quick start

1. Open **Settings -> Bar -> Music** and enable **Music visualizer**.
2. Pick **Custom** in **Visualizer style**.
3. Click **Open folder** (or go to `%LOCALAPPDATA%\SmoothDeskEXT\visualizers`).
4. Drop a `.json` theme file in the folder.
5. Open the **Custom theme** dropdown and pick your theme. The folder is re-read every time the picker opens, and the **Reload** button re-reads it on demand.

When the folder has no valid themes, SmoothDeskEXT writes `example-neon-rings.json` there for you.

## Theme file format

A theme is a single JSON object. Every field is optional except `name` is recommended (it falls back to the file name).

| Field | Type | Default | Meaning |
|---|---|---|---|
| `name` | string | file name | Shown in the theme picker. |
| `base` | string | `"bars"` | Base drawing mode: `glow`, `bars`, `wave`, `border`, `rings`, `mirror`, `dots`, `spark`. Used when `layers` is empty. |
| `behind` | bool | `false` | `true` draws behind the taskbar pills, `false` draws on top. |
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
      "y": "cy - (16 + 28 * b0) * scale / 2",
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
  "behind": false,
  "alpha": 0.9,
  "color": "#7aa2f7",
  "layers": [
    {
      "shape": "circle",
      "repeat": 9,
      "x": "left + (i + 0.5) * (span / n) - (8 + 14 * b0) * scale / 2",
      "y": "cy - (8 + 14 * b0) * scale / 2",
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

## Invalid themes

A theme that fails validation is skipped with a warning instead of breaking the app:

- The **Custom theme** picker shows a red `N invalid theme(s) skipped - see Settings` row.
- **Settings -> Bar -> Music** shows `Skipped N invalid theme(s) - file: reason` with up to 6 details.

A file is rejected when it is empty, is not valid JSON, has a colour that is not `#rrggbb`, or has an invalid layer expression (for example an unknown variable). Fix the file and reopen the picker (or click **Reload**); the warning disappears once it loads.

## Troubleshooting

- **Theme not listed**: make sure the file ends in `.json` and has no syntax errors (a trailing comma is not allowed in JSON). Reopen the **Custom theme** dropdown.
- **Nothing shows on the taskbar**: the visualizer only runs while music is playing and while the bar is visible (a window covering the bar hides it).
- **Theme loaded but nothing visible**: with `behind: true` the theme is drawn under the taskbar pills, so layers placed around `cy` (inside the pill row) are covered by the pill glass. For a bottom bar, draw above the pills with `top - ...` (for example `"y": "top - 6 * scale - (3 + 22 * b0) * scale"`); for a top bar, draw below them with `bottom + ...`. Alternatively set `"behind": false` to draw on top of the pills.
- **Theme looks dim**: `behind: true` draws under the pills; set it to `false` to draw on top.
