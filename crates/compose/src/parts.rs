//! Small things that move on top of painted content. The compositor runs all of them; once
//! started they cost the program nothing. Sizes are physical pixels.
use crate::gfx::{Gfx, Layer};
use crate::glass::{fade, go, put, span, ui_color};
use crate::painter::TextStyle;
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

/// Move a visual to a place, on a spring or at once.
pub fn glide(v: &impl Interface, x: f32, y: f32, on: Option<Spring>) -> Result<()> {
    let v: Visual = v.cast()?;
    match on {
        Some(s) => {
            go(&v, h!("Offset.X"), None, x, Some(s), Duration::ZERO)?;
            go(&v, h!("Offset.Y"), None, y, Some(s), Duration::ZERO)
        }
        None => {
            v.SetOffset(v3(x, y))?;
            put(&v, h!("Offset.X"), x)?;
            put(&v, h!("Offset.Y"), y)
        }
    }
}

/// A rounded outline or highlight that glides from place to place.
pub struct Frame {
    pub visual: ShapeVisual,
    geo: CompositionRoundedRectangleGeometry,
    shape: CompositionSpriteShape,
    line: f32,
    at: Cell<Option<Rect>>,
    /// The corner it was last given.
    round: Cell<f32>,
}

impl Frame {
    /// `line`: thickness of the outline; 0 for a filled highlight.
    pub fn new(gfx: &Gfx, area: (f32, f32), line: f32, col: Color) -> Result<Frame> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(area.0, area.1))?;
        visual.SetOpacity(0.0)?;
        let geo = c.CreateRoundedRectangleGeometry()?;
        let shape = c.CreateSpriteShapeWithGeometry(&geo)?;
        if line > 0.0 {
            shape.SetStrokeThickness(line)?;
        }
        visual.Shapes()?.Append(&shape)?;
        let f = Frame { visual, geo, shape, line, at: Cell::new(None), round: Cell::new(0.0) };
        f.color(gfx, col)?;
        Ok(f)
    }
    pub fn color(&self, gfx: &Gfx, col: Color) -> Result<()> {
        let b = gfx.compositor.CreateColorBrushWithColor(ui_color(col))?;
        if self.line > 0.0 {
            self.shape.SetStrokeBrush(&b)
        } else {
            self.shape.SetFillBrush(&b)
        }
    }
    pub fn at(&self) -> Option<Rect> {
        self.at.get()
    }
    /// Glides when it is already showing, otherwise appears in place.
    pub fn go(&self, r: Rect, radius: f32, on: Option<Spring>, time: Duration) -> Result<()> {
        let was = self.at.replace(Some(r));
        if was == Some(r) {
            return Ok(());
        }
        let i = self.line / 2.0;
        let a = r.inset(i, i);
        let q = (radius - i).max(0.0).min(a.w / 2.0).min(a.h / 2.0);
        self.geo.SetCornerRadius(v2(q, q))?;
        self.round.set(q);
        match on.filter(|_| was.is_some()) {
            Some(k) => self.shape_to(a, k)?,
            None => {
                self.geo.SetOffset(v2(a.x, a.y))?;
                self.geo.SetSize(v2(a.w, a.h))?;
                Self::parts(a).into_iter().try_for_each(|(n, v)| put(&self.geo, n, v))?;
            }
        }
        if was.is_none() {
            fade(&self.visual, None, 1.0, time, Duration::ZERO)?;
        }
        Ok(())
    }
    fn shape_to(&self, a: Rect, on: Spring) -> Result<()> {
        Self::parts(a).into_iter().try_for_each(|(n, v)| go(&self.geo, n, None, v, Some(on), Duration::ZERO))
    }
    fn parts(a: Rect) -> [(&'static HSTRING, f32); 4] {
        [(h!("Offset.X"), a.x), (h!("Offset.Y"), a.y), (h!("Size.X"), a.w), (h!("Size.Y"), a.h)]
    }
    /// Draw in by `by` under a finger, and out again with 0.
    pub fn squeeze(&self, by: f32, on: Option<Spring>) -> Result<()> {
        let i = self.line / 2.0 + by;
        match (self.at.get(), on) {
            (Some(r), Some(s)) => {
                // Ends stay half circles: a corner larger than half the smaller height shows points.
                let a = r.inset(i, i);
                let q = self.round.get().min(a.w / 2.0).min(a.h / 2.0).max(0.0);
                self.geo.SetCornerRadius(v2(q, q))?;
                self.shape_to(a, s)
            }
            _ => Ok(()),
        }
    }
    pub fn hide(&self, time: Duration) -> Result<()> {
        if self.at.take().is_some() {
            fade(&self.visual, None, 0.0, time, Duration::ZERO)?;
        }
        Ok(())
    }
}

/// Bars that dance to the music.
pub struct Wave {
    pub visual: ShapeVisual,
    props: CompositionPropertySet,
    shapes: Vec<CompositionSpriteShape>,
    /// Where each bar was last sent.
    told: Cell<[f32; 5]>,
}
const BAR: [&HSTRING; 5] = [h!("a"), h!("b"), h!("c"), h!("d"), h!("e")];

impl Wave {
    pub fn new(gfx: &Gfx, r: Rect, col: Color) -> Result<Wave> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        let props = c.CreatePropertySet()?;
        let step = r.w / BAR.len() as f32;
        let w = (step * 0.62).round().max(2.0);
        let mut shapes = vec![];
        for (i, n) in BAR.iter().enumerate() {
            props.InsertScalar(n, 0.0)?;
            let geo = c.CreateRoundedRectangleGeometry()?;
            geo.SetCornerRadius(v2(w / 2.0, w / 2.0))?;
            let x = (i as f32 * step + (step - w) / 2.0).round();
            let tall = format!("({w} + ({} - {w}) * p.{n})", r.h);
            for (name, e) in [(h!("Size"), format!("Vector2({w}, {tall})")), (h!("Offset"), format!("Vector2({x}, ({} - {tall}) / 2)", r.h))] {
                let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
                e.SetReferenceParameter(h!("p"), &props)?;
                geo.StartAnimation(name, &e)?;
            }
            let s = c.CreateSpriteShapeWithGeometry(&geo)?;
            visual.Shapes()?.Append(&s)?;
            shapes.push(s);
        }
        let w = Wave { visual, props, shapes, told: Cell::new([0.0; 5]) };
        w.color(gfx, col)?;
        Ok(w)
    }
    pub fn color(&self, gfx: &Gfx, col: Color) -> Result<()> {
        let b = gfx.compositor.CreateColorBrushWithColor(ui_color(col))?;
        self.shapes.iter().try_for_each(|s| s.SetFillBrush(&b))
    }
    /// Loudness of each bar, 0–1; it is reached in `time`.
    pub fn set(&self, levels: &[f32; 5], time: Duration) -> Result<()> {
        // Less than half a pixel is not to be seen.
        let mut told = self.told.get();
        let far = |was: f32, v: f32| (was - v).abs() > 0.02 || v == 0.0 && was != 0.0;
        if !told.iter().zip(levels).any(|(w, v)| far(*w, *v)) {
            return Ok(());
        }
        let c = self.props.Compositor()?;
        let line = c.CreateLinearEasingFunction()?;
        for ((n, v), was) in BAR.iter().zip(levels).zip(&mut told) {
            if !far(*was, *v) {
                continue;
            }
            *was = *v;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrameWithEasingFunction(1.0, v.clamp(0.0, 1.0), &line)?;
            a.SetDuration(span(time))?;
            self.props.StartAnimation(n, &a)?;
        }
        self.told.set(told);
        Ok(())
    }
}

/// GPU-composited audio visualizer drawn around the floating taskbar pills while music plays.
/// Modes: 0 = Glow (soft breathing aura), 1 = Bars (top-edge equalizer), 2 = Wave (top-edge ribbon), 3 = Border (reactive pill rim).
pub struct BarViz {
    pub visual: ShapeVisual,
    props: CompositionPropertySet,
    shapes: Vec<CompositionSpriteShape>,
    mode: u8,
    told: Cell<[f32; 5]>,
    col: Cell<Color>,
}

impl BarViz {
    pub fn new(gfx: &Gfx, size: (f32, f32), mode: u8, pills: &[(Rect, f32)], col: Color, scale: f32, bottom: bool) -> Result<BarViz> {
        let c = &gfx.compositor;
        let visual = c.CreateShapeVisual()?;
        visual.SetSize(v2(size.0, size.1))?;
        visual.SetOffset(v3(0.0, 0.0))?;
        let props = c.CreatePropertySet()?;
        for n in BAR {
            props.InsertScalar(n, 0.0)?;
        }
        let mut shapes = vec![];
        let base_brush = c.CreateColorBrushWithColor(ui_color(col.alpha(if mode == 0 { 0.38 } else { 0.88 })))?;

        match mode {
            // 0 = Glow around every pill; 3 = Crisp reactive border around every pill.
            0 | 3 => {
                for (i, (r, rad)) in pills.iter().enumerate() {
                    let n = BAR[i % BAR.len()];
                    let pad = if mode == 0 { 3.0 * scale } else { 1.0 * scale };
                    let geo = c.CreateRoundedRectangleGeometry()?;
                    geo.SetCornerRadius(v2(*rad + pad, *rad + pad))?;
                    geo.SetOffset(v2(r.x - pad, r.y - pad))?;
                    geo.SetSize(v2(r.w + pad * 2.0, r.h + pad * 2.0))?;
                    let s = c.CreateSpriteShapeWithGeometry(&geo)?;
                    s.SetStrokeBrush(&base_brush)?;
                    s.SetFillBrush(&c.CreateColorBrushWithColor(ui_color(Color::WHITE.alpha(0.0)))?)?;
                    let base_w = if mode == 0 { 2.5 * scale } else { 1.4 * scale };
                    let extra_w = if mode == 0 { 6.5 * scale } else { 2.2 * scale };
                    let expr = format!("{base_w} + {extra_w} * p.{n}");
                    let anim = c.CreateExpressionAnimationWithExpression(&HSTRING::from(expr))?;
                    anim.SetReferenceParameter(h!("p"), &props)?;
                    s.StartAnimation(h!("StrokeThickness"), &anim)?;
                    visual.Shapes()?.Append(&s)?;
                    shapes.push(s);
                }
            }
            // 1 = Slim equalizer bars across the top (or bottom) edge of the entire taskbar group.
            1 => {
                if let (Some(left), Some(right)) = (
                    pills.iter().map(|p| p.0.x).reduce(f32::min),
                    pills.iter().map(|p| p.0.right()).reduce(f32::max),
                ) {
                    let edge_y = if bottom {
                        pills.iter().map(|p| p.0.y).reduce(f32::min).unwrap_or(0.0) - 3.0 * scale
                    } else {
                        pills.iter().map(|p| p.0.bottom()).reduce(f32::max).unwrap_or(0.0) + 3.0 * scale
                    };
                    let span_w = (right - left).max(40.0);
                    let count = ((span_w / (8.5 * scale)).round() as usize).clamp(14, 64);
                    let step = span_w / count as f32;
                    let bw = (step * 0.34).round().clamp(2.0 * scale, 3.2 * scale);
                    let max_h = 22.0 * scale;
                    let min_h = 3.0 * scale;
                    for i in 0..count {
                        // Mirror bands symmetrically from center outward.
                        let dist = ((i as f32 + 0.5) / count as f32 - 0.5).abs() * 2.0;
                        let band = ((dist * 4.99) as usize).min(4);
                        let n = BAR[band];
                        let geo = c.CreateRoundedRectangleGeometry()?;
                        geo.SetCornerRadius(v2(bw / 2.0, bw / 2.0))?;
                        let x = (left + i as f32 * step + (step - bw) / 2.0).round();
                        let h_expr = format!("{min_h} + ({max_h} - {min_h}) * p.{n}");
                        let y_expr = if bottom {
                            format!("{edge_y} - ({h_expr})")
                        } else {
                            format!("{edge_y}")
                        };
                        for (prop, expr) in [(h!("Size"), format!("Vector2({bw}, {h_expr})")), (h!("Offset"), format!("Vector2({x}, {y_expr})"))] {
                            let anim = c.CreateExpressionAnimationWithExpression(&HSTRING::from(expr))?;
                            anim.SetReferenceParameter(h!("p"), &props)?;
                            geo.StartAnimation(prop, &anim)?;
                        }
                        let s = c.CreateSpriteShapeWithGeometry(&geo)?;
                        s.SetFillBrush(&base_brush)?;
                        visual.Shapes()?.Append(&s)?;
                        shapes.push(s);
                    }
                }
            }
            // 2 = Smooth continuous mirrored wave ribbon along the top (or bottom) edge.
            _ => {
                if let (Some(left), Some(right)) = (
                    pills.iter().map(|p| p.0.x).reduce(f32::min),
                    pills.iter().map(|p| p.0.right()).reduce(f32::max),
                ) {
                    let edge_y = if bottom {
                        pills.iter().map(|p| p.0.y).reduce(f32::min).unwrap_or(0.0) - 5.0 * scale
                    } else {
                        pills.iter().map(|p| p.0.bottom()).reduce(f32::max).unwrap_or(0.0) + 5.0 * scale
                    };
                    let segs = 10usize;
                    let span_w = (right - left).max(40.0);
                    let seg_w = span_w / segs as f32;
                    for i in 0..segs {
                        let dist = ((i as f32 + 0.5) / segs as f32 - 0.5).abs() * 2.0;
                        let band = ((dist * 4.99) as usize).min(4);
                        let n = BAR[band];
                        let geo = c.CreateRoundedRectangleGeometry()?;
                        let min_h = 2.0 * scale;
                        let max_h = 9.0 * scale;
                        geo.SetCornerRadius(v2(max_h / 2.0, max_h / 2.0))?;
                        let x = left + i as f32 * seg_w + 1.5 * scale;
                        let w = (seg_w - 3.0 * scale).max(6.0 * scale);
                        let h_expr = format!("{min_h} + ({max_h} - {min_h}) * p.{n}");
                        for (prop, expr) in [
                            (h!("Size"), format!("Vector2({w}, {h_expr})")),
                            (h!("Offset"), format!("Vector2({x}, {edge_y} - ({h_expr}) / 2)")),
                        ] {
                            let anim = c.CreateExpressionAnimationWithExpression(&HSTRING::from(expr))?;
                            anim.SetReferenceParameter(h!("p"), &props)?;
                            geo.StartAnimation(prop, &anim)?;
                        }
                        let s = c.CreateSpriteShapeWithGeometry(&geo)?;
                        s.SetFillBrush(&base_brush)?;
                        visual.Shapes()?.Append(&s)?;
                        shapes.push(s);
                    }
                }
            }
        }

        let viz = BarViz { visual, props, shapes, mode, told: Cell::new([0.0; 5]), col: Cell::new(col) };
        Ok(viz)
    }
    pub fn color(&self, gfx: &Gfx, col: Color) -> Result<()> {
        if self.col.get() == col {
            return Ok(());
        }
        self.col.set(col);
        let a = if self.mode == 0 { 0.38 } else { 0.88 };
        let b = gfx.compositor.CreateColorBrushWithColor(ui_color(col.alpha(a)))?;
        for s in &self.shapes {
            if matches!(self.mode, 0 | 3) {
                s.SetStrokeBrush(&b)?;
            } else {
                s.SetFillBrush(&b)?;
            }
        }
        Ok(())
    }
    pub fn set(&self, levels: &[f32; 5], time: Duration) -> Result<()> {
        let mut told = self.told.get();
        let far = |was: f32, v: f32| (was - v).abs() > 0.02 || v == 0.0 && was != 0.0;
        if !told.iter().zip(levels).any(|(w, v)| far(*w, *v)) {
            return Ok(());
        }
        let c = self.props.Compositor()?;
        let line = c.CreateLinearEasingFunction()?;
        for ((n, v), was) in BAR.iter().zip(levels).zip(&mut told) {
            if !far(*was, *v) {
                continue;
            }
            *was = *v;
            let a = c.CreateScalarKeyFrameAnimation()?;
            a.InsertKeyFrameWithEasingFunction(1.0, v.clamp(0.0, 1.0), &line)?;
            a.SetDuration(span(time))?;
            self.props.StartAnimation(n, &a)?;
        }
        self.told.set(told);
        Ok(())
    }
}

/// A line of text too long for its place, passing by with soft edges.
pub struct Marquee {
    pub visual: SpriteVisual,
    _text: Layer,
    _mask: Layer,
}
impl Marquee {
    pub fn new(gfx: &Rc<Gfx>, r: Rect, scale: f32, text: &str, style: TextStyle) -> Result<Marquee> {
        let c = &gfx.compositor;
        // The edge on the left lies before the text, so its first letter is whole at rest.
        const SOFT: f32 = 8.0;
        let r = rect(r.x - SOFT * scale, r.y, r.w + SOFT * scale, r.h);
        let one = gfx.shared.measure(text, style.size, style.weight, None).0.ceil() + 36.0;
        let (w, h) = (r.w / scale, r.h / scale);
        let line = gfx.layer()?;
        line.paint(one + w, h, scale, |p| {
            p.text(text, rect(SOFT, 0.0, one, h), style);
            p.text(text, rect(SOFT + one, 0.0, one, h), style);
        })?;
        let mask = gfx.layer()?;
        mask.paint(w, h, scale, |p| {
            let white = Color::WHITE;
            p.fill_gradient(p.area(), 0.0, &[(0.0, white.alpha(0.0)), (SOFT / w, white), (0.9, white), (1.0, white.alpha(0.0))], true)
        })?;
        let b = c.CreateMaskBrush()?;
        b.SetSource(line.brush())?;
        b.SetMask(mask.brush())?;
        let visual = c.CreateSpriteVisual()?;
        visual.SetSize(v2(r.w, r.h))?;
        visual.SetOffset(v3(r.x, r.y))?;
        visual.SetBrush(&b)?;
        // Rest, pass by, rest again.
        let a = c.CreateScalarKeyFrameAnimation()?;
        let linear = c.CreateLinearEasingFunction()?;
        let (rest, go) = (3.0, one / 32.0);
        a.InsertKeyFrame(0.0, 0.0)?;
        a.InsertKeyFrame(rest / (rest + go), 0.0)?;
        a.InsertKeyFrameWithEasingFunction(1.0, -(one * scale).round(), &linear)?;
        a.SetDuration(span(Duration::from_secs_f32(rest + go)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        line.brush().StartAnimation(h!("Offset.X"), &a)?;
        Ok(Marquee { visual, _text: line, _mask: mask })
    }
}

/// Let a strip of scrolled content fade out at the edges of its view instead of being cut off.
/// `scroller` moves the strips, `y` is the strip's place on it, `view` and `total` are heights.
pub fn soft_edges(gfx: &Gfx, strip: &Layer, scroller: &Visual, y: f32, view: f32, total: f32, soft: f32) -> Result<()> {
    let c = &gfx.compositor;
    let g = c.CreateLinearGradientBrush()?;
    g.SetMappingMode(CompositionMappingMode::Absolute)?;
    g.SetStartPoint(v2(0.0, 0.0))?;
    g.SetEndPoint(v2(0.0, view))?;
    let expr = |e: String| -> Result<ExpressionAnimation> {
        let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
        e.SetReferenceParameter(h!("s"), scroller)?;
        Ok(e)
    };
    // Nothing fades at an end that has been reached.
    let top = format!("Clamp(-s.Offset.Y, 0, {soft}) / {view}");
    let bottom = format!("1 - Clamp({total} - {view} + s.Offset.Y, 0, {soft}) / {view}");
    for (a, at) in [(0.0, None), (1.0, Some(top)), (1.0, Some(bottom)), (0.0, None)] {
        let last = g.ColorStops()?.Size()? == 3;
        let s = c.CreateColorGradientStopWithOffsetAndColor(last as u8 as f32, ui_color(Color::WHITE.alpha(a)))?;
        if let Some(e) = at {
            s.StartAnimation(h!("Offset"), &expr(e)?)?;
        }
        g.ColorStops()?.Append(&s)?;
    }
    g.StartAnimation(h!("Offset"), &expr(format!("Vector2(0, -s.Offset.Y - {y})"))?)?;
    let b = c.CreateMaskBrush()?;
    b.SetSource(strip.brush())?;
    b.SetMask(&g)?;
    strip.visual.SetBrush(&b)
}

/// The blinking line in a text field.
pub struct Caret {
    pub visual: SpriteVisual,
    at: Cell<Option<(f32, f32)>>,
}
impl Caret {
    pub fn new(gfx: &Gfx, col: Color) -> Result<Caret> {
        let visual = gfx.compositor.CreateSpriteVisual()?;
        visual.SetBrush(&gfx.compositor.CreateColorBrushWithColor(ui_color(col))?)?;
        Ok(Caret { visual, at: Cell::new(None) })
    }
    /// Every move starts the blink over, so it is always visible while typing. Along a line it glides.
    pub fn place(&self, r: Rect, on: Option<Spring>) -> Result<()> {
        let was = self.at.replace(Some((r.x.round(), r.y.round())));
        let on = on.filter(|_| was.is_some_and(|w| w.1 == r.y.round() && w.0 != r.x.round()));
        if was != self.at.get() {
            glide(&self.visual, r.x.round(), r.y.round(), on)?;
        }
        self.visual.SetSize(v2(r.w.max(1.0).round(), r.h.round()))?;
        let c = self.visual.Compositor()?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        let step = c.CreateStepEasingFunctionWithStepCount(1)?;
        a.InsertKeyFrame(0.0, 1.0)?;
        a.InsertKeyFrameWithEasingFunction(0.5, 0.0, &step)?;
        a.InsertKeyFrameWithEasingFunction(1.0, 1.0, &step)?;
        a.SetDuration(span(Duration::from_millis(1060)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        self.visual.StartAnimation(h!("Opacity"), &a)
    }
}

/// How far the pointer reaches: icons near it grow. One per bar.
pub struct Lens {
    pub props: CompositionPropertySet,
}
impl Lens {
    pub fn new(gfx: &Gfx) -> Result<Lens> {
        let props = gfx.compositor.CreatePropertySet()?;
        props.InsertScalar(h!("x"), 0.0)?;
        props.InsertScalar(h!("k"), 0.0)?;
        Ok(Lens { props })
    }
    /// Let a visual centred at `x` (in the lens' coordinates) grow up to `max` times. `down`: `x` is counted downwards.
    pub fn attach(&self, v: &Visual, reach: f32, max: f32, down: bool) -> Result<()> {
        let c = v.Compositor()?;
        let near = if down {
            "Max(0, 1 - Abs(this.Target.Offset.Y + this.Target.Size.Y / 2 - l.x) / r)"
        } else {
            "Max(0, 1 - Abs(this.Target.Offset.X + this.Target.Size.X / 2 - l.x) / r)"
        };
        let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(1 + l.k * m * {near} * {near} * (3 - 2 * {near}), 1 + l.k * m * {near} * {near} * (3 - 2 * {near}), 1)")))?;
        e.SetReferenceParameter(h!("l"), &self.props)?;
        e.SetScalarParameter(h!("r"), reach)?;
        e.SetScalarParameter(h!("m"), max - 1.0)?;
        v.StartAnimation(h!("Scale"), &e)
    }
    pub fn follow(&self, x: f32) -> Result<()> {
        self.props.InsertScalar(h!("x"), x)
    }
    /// 1 while the pointer is over the bar, 0 otherwise.
    pub fn strength(&self, k: f32, time: Duration) -> Result<()> {
        let c = self.props.Compositor()?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        a.InsertKeyFrame(1.0, k)?;
        a.SetDuration(span(time.max(Duration::from_millis(1))))?;
        self.props.StartAnimation(h!("k"), &a)
    }
}
