//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{DesktopAt, Island};
use smooth_core::layout::{fit_apps, grow, row, row_around, Item, Placed, Seat};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// Whether the islands of this bar share one glass dock with no space between them.
/// Only a bar lying along an edge: an upright bar keeps its separate islands.
pub fn merged(st: &State) -> bool {
    st.cfg.bar.merged_dock && !st.cfg.bar.edge.upright()
}
/// The space between two islands on the bar.
pub fn gap(st: &State) -> f32 {
    if merged(st) { 0.0 } else { GAP }
}
/// The smallest rectangle holding both `a` and `b`.
pub fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    rect(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}
/// Corner radius of the merged dock, without the interface scale, matching its glass.
pub fn dock_radius(r: Rect) -> f32 {
    (r.w.min(r.h) / 2.0).min(24.0) * smooth_compose::painter::corners()
}
pub fn bar_depth(st: &State) -> f32 {
    bar::pill_h(st) + f32::from(st.cfg.bar.edge_gap)
}

/// The full strip that maximised windows leave clear.
pub fn reserved_depth(st: &State) -> f32 {
    bar_depth(st) + f32::from(st.cfg.bar.work_area_gap)
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it. On an upright bar they go
/// from top to bottom.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let hide_pill = st.cfg.bar.hide_idle_pill && st.pill() == crate::state::Pill::Idle && grown.is_none_or(|g| g.0 != Island::Pill);
    let hide_music = st.cfg.bar.hide_idle_music && !st.music_playing() && grown.is_none_or(|g| g.0 != Island::Music);
    let order = &st.cfg.bar.order;
    let edge = st.cfg.bar.edge;
    let spacing = gap(st);
    let (width, grown) = (edge.turn((ctx.w, ctx.h)).0, grown.filter(|_| !edge.upright()));
    let long = |ctx: Ctx, i: Island| match i {
        Island::Pill if edge.upright() => bar::pill_slot(st, sh),
        _ => edge.turn(bar::size(st, sh, ctx, i)).0,
    };
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    // Show desktop lives at the end of the status pill, not as an island of its own.
    let mut items: Vec<_> = order.iter().filter(|i| !(hide_pill && **i == Island::Pill) && !(hide_music && **i == Island::Music) && **i != Island::ShowDesktop).map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { long(*ctx, *i) } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + spacing).sum();
        let (least, room) = (10.0 + bar::SLOT, width - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = long(*ctx, Island::Apps);
    }
    // Keep every island inline with the rest of the bar in the user's chosen order.
    let lay = |items: &[Item<Island>]| match items.iter().position(|i| i.kind == Island::Pill).filter(|_| st.cfg.bar.locked) {
        Some(at) => {
            let off = st.held.iter().find(|h| h.0 == ctx.monitor).map(|h| h.1).unwrap_or_else(|| {
                let free = row(items, width, spacing);
                free.get(at).map_or(0.0, |p| p.x + p.w / 2.0 - width / 2.0)
            });
            row_around(items, at, off, bar::rest(st, sh), width, spacing, MARGIN)
        }
        None => row(items, width, spacing),
    };
    let mut placed = lay(&items);

    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, width, spacing, MARGIN);
    }
    let edge_gap = f32::from(st.cfg.bar.edge_gap);
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::pill_h(st) } else { bar::H };
        let deep = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill && !edge.upright() => bar::pill_height(st),
            _ => bar::H,
        };
        // A taller pill, with a notification, keeps to the edge of its neighbours.
        let rest = if p.kind == Island::Pill && deep > rest && grown.is_none_or(|g| g.0 != p.kind) { bar::H } else { rest };
        // Panels grow away from the edge.
        (p.kind, edge.place((ctx.w, ctx.h), Seat { at: p.x, len: p.w, off: edge_gap + (bar::PILL_H - rest) / 2.0, deep }))
    };
    let mut out: Vec<_> = placed.into_iter().map(place).collect();
    if let Some((_, r)) = out.iter_mut().find(|p| p.0 == Island::Pill && st.pill_lies()) {
        // It reaches over the windows as far as it needs to, around its place in the column, so it moves nobody.
        let (len, deep) = edge.turn(bar::size(st, sh, *ctx, Island::Pill));
        let at = (edge.seat((ctx.w, ctx.h), *r).middle() - len / 2.0).round();
        *r = edge.place((ctx.w, ctx.h), Seat { at, len, off: edge_gap, deep });
    }
    out
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let edge = st.cfg.bar.edge;
    let inset = f32::from(st.cfg.bar.edge_gap) + if edge.upright() { bar::PILL_H } else { bar::pill_height(st) } + gap;
    let ((width, height), (len, deep)) = (edge.turn((ctx.w, ctx.h)), edge.turn(size));
    let len = len.min((width - 2.0 * MARGIN).max(1.0));
    let deep = deep.min((height - inset - MARGIN).max(1.0));
    let at = (edge.turn(from.center_point()).0 - len / 2.0).clamp(MARGIN, (width - len - MARGIN).max(MARGIN));
    edge.place((ctx.w, ctx.h), Seat { at, len, off: inset, deep })
}
/// As close to that place as the edges of the screen allow.
fn within(ctx: Ctx, r: Rect) -> Rect {
    let near = |at: f32, room: f32| at.clamp(MARGIN, (room - MARGIN).max(MARGIN));
    rect(near(r.x, ctx.w - r.w), near(r.y, ctx.h - r.h), r.w, r.h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let (edge, screen) = (st.cfg.bar.edge, (ctx.w, ctx.h));
    let (from, (len, deep)) = (edge.seat(screen, from), edge.turn(s));
    let off = from.far().max(bar_depth(st) - 3.0) + gap;
    within(ctx, edge.place(screen, Seat { at: from.middle() - len / 2.0, len, off, deep }))
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let (edge, screen, depth) = (st.cfg.bar.edge, (ctx.w, ctx.h), reserved_depth(st));
    let point = edge.seat(screen, rect(x, y, 0.0, 0.0));
    if point.off < depth {
        return above(st, ctx, edge.place(screen, Seat { off: depth, ..point }), s, 4.0);
    }
    within(ctx, rect(x, if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y }, s.0, s.1))
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

/// Where a sheet that can be moved sits: where it was left, kept on the screen; the middle until then.
pub fn sheet(ctx: Ctx, s: (f32, f32), at: Option<(f32, f32)>) -> Rect {
    match at {
        Some((x, y)) => rect(
            x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)),
            y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)),
            s.0,
            s.1,
        ),
        None => middle(ctx, s),
    }
}

/// The quick search: its line stays where it is while the list under it grows.
pub fn upper(ctx: Ctx, s: (f32, f32)) -> Rect {
    let y = (ctx.h * 0.2).min(ctx.h - s.1 - MARGIN).max(MARGIN);
    rect(((ctx.w - s.0) / 2.0).round(), y.round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    use smooth_core::config::Edge;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn merged_dock_keeps_horizontal_bars_together_and_upright_bars_apart() {
        let sh = shared();
        for edge in Edge::ALL.iter().copied() {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            st.cfg.bar.edge = edge;
            st.cfg.bar.merged_dock = true;
            assert_eq!(merged(&st), !edge.upright());
            assert_eq!(gap(&st), if edge.upright() { GAP } else { 0.0 });
            let row = islands(&st, &sh, &mut ctx, None);
            for (i, r) in &row {
                assert!(r.x >= 0.0 && r.right() <= ctx.w && r.y >= 0.0 && r.bottom() <= ctx.h, "{i:?} {r:?} on {edge:?}");
            }
        }
    }

    #[test]
    fn merged_dock_bounds_and_radius_match_the_single_glass() {
        let a = rect(100.0, 20.0, 200.0, 48.0);
        let b = rect(400.0, 10.0, 120.0, 58.0);
        let u = union(a, b);
        assert_eq!((u.x, u.y, u.w, u.h), (100.0, 10.0, 420.0, 58.0));
        assert_eq!(union(a, a), a);
        let corners = smooth_compose::painter::corners();
        assert_eq!(dock_radius(rect(0.0, 0.0, 420.0, 58.0)), 24.0 * corners, "tall docks cap at 24");
        assert_eq!(dock_radius(rect(0.0, 0.0, 40.0, 24.0)), 12.0 * corners, "thin docks round by half their height");
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_every_edge() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in Edge::ALL.iter().copied() {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            assert!(edge.seat((w, h), r).off >= edge.seat((w, h), *island).far() + 10.0, "{edge:?}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn an_upright_bar_is_a_column_no_wider_than_the_others_are_high() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for edge in [Edge::Left, Edge::Right] {
                let (mut ctx, mut st) = screen(w, h);
                st.cfg.bar.edge = edge;
                st.cfg.bar.order.extend([Island::Cpu, Island::Memory, Island::Network, Island::Disk, Island::ScreenTime, Island::Github].into_iter().filter(|i| !st.cfg.bar.order.contains(i)).collect::<Vec<_>>());
                // A clock that is too long for it changes nothing.
                for format in ["", "dddd dd mmmm yyyy HH:nn:ss"] {
                    st.cfg.general.clock_format = format.into();
                    let rest = islands(&st, &sh, &mut ctx, None);
                    for must in [Island::Pill, Island::Status, Island::Apps] {
                        assert!(rest.iter().any(|i| i.0 == must), "{must:?} on {w}x{h}");
                    }
                    for pair in rest.windows(2) {
                        assert!(pair[0].1.bottom() + GAP <= pair[1].1.y + 0.01, "{pair:?}");
                    }
                    for (i, r) in &rest {
                        let s = edge.seat((w, h), *r);
                        assert!(s.at >= 0.0 && s.end() <= h && s.off >= 8.0 && s.far() <= bar_depth(&st), "{i:?} {r:?} on {w}x{h}");
                    }
                    // Panels never move it, and what the pill says for a moment neither.
                    assert_eq!(islands(&st, &sh, &mut ctx, Some((Island::Pill, (640.0, 700.0)))), rest);
                    st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
                    let lying = islands(&st, &sh, &mut ctx, None);
                    st.volume_until = None;
                    for ((i, a), (_, b)) in lying.iter().zip(&rest) {
                        assert!(if *i == Island::Pill { a.w > 200.0 && a.cy() == b.cy() && a.x >= 0.0 && a.right() <= w } else { a == b }, "{i:?} {a:?} {b:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn show_desktop_lives_at_the_end_of_the_status_pill() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        st.cfg.bar.order.retain(|i| *i != Island::ShowDesktop);
        let without = bar::size(&st, &sh, ctx, Island::Status).0;
        let places = islands(&st, &sh, &mut ctx, None);
        assert!(places.iter().all(|(i, _)| *i != Island::ShowDesktop));
        st.cfg.bar.order.push(Island::ShowDesktop);
        let with = bar::size(&st, &sh, ctx, Island::Status).0;
        assert!(with > without, "{with} > {without}");
        let places = islands(&st, &sh, &mut ctx, None);
        assert!(places.iter().all(|(i, _)| *i != Island::ShowDesktop));
        assert_eq!(places.iter().find(|(i, _)| *i == Island::Status).unwrap().1.w, with);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_quick_search_keeps_its_line_in_place() {
        let ctx = screen(1920.0, 1080.0).0;
        let (line, list) = (upper(ctx, (680.0, 60.0)), upper(ctx, (680.0, 520.0)));
        assert_eq!((line.x, line.y), (list.x, list.y));
        let r = upper(screen(1024.0, 560.0).0, (680.0, 520.0));
        assert!(r.y >= MARGIN && r.bottom() <= 560.0);
    }
    #[test]
    fn a_moved_settings_sheet_stays_on_the_screen() {
        let ctx = screen(1920.0, 1080.0).0;
        let size = (880.0, 620.0);
        assert_eq!(sheet(ctx, size, None), middle(ctx, size));
        let moved = sheet(ctx, size, Some((200.0, 120.0)));
        assert_eq!((moved.x, moved.y), (200.0, 120.0));
        let left = sheet(ctx, size, Some((-500.0, 5000.0)));
        assert_eq!((left.x, left.bottom()), (MARGIN, ctx.h - MARGIN));
        let right = sheet(ctx, size, Some((5000.0, -500.0)));
        assert_eq!((right.right(), right.y), (ctx.w - MARGIN, MARGIN));
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
