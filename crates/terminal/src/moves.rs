//! What moves and fades in the window. Each has a number that runs to where it belongs on a spring; the window is painted again
//! for as long as one of them is on its way, and not once more.
use smooth_motion::{Animated, Spring};
use std::collections::HashMap;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum What {
    /// Of a tab, by its number: where it is, how wide, how much it is chosen and pointed at.
    X(usize),
    W(usize),
    On(usize),
    Hot(usize),
    Cross(usize),
    /// The two buttons beside the tabs: where they begin, and which is pointed at.
    Buttons,
    Add,
    Choose,
    /// How far the list of shells is open, and where its mark is.
    Menu,
    Mark,
    CaretX,
    CaretY,
    /// Lines scrolled back.
    Lines,
}

const QUICK: Spring = Spring { omega: 26.0, zeta: 1.0 };
const CARET: Spring = Spring { omega: 48.0, zeta: 1.0 };
const SLIDE: Spring = Spring { omega: 22.0, zeta: 0.9 };

#[derive(Default)]
pub struct Moves {
    at: HashMap<What, Animated>,
    /// One of them was on its way when it was last asked for.
    pub busy: bool,
}
impl Moves {
    /// Where `what` is now, on its way to `to`. Seen for the first time it starts at `from`.
    pub fn to(&mut self, what: What, from: f32, to: f32) -> f32 {
        let now = Instant::now();
        let a = self.at.entry(what).or_insert_with(|| Animated::new(from));
        if a.target() != to {
            let spring = match what {
                What::CaretX | What::CaretY => CARET,
                What::X(_) | What::W(_) | What::Buttons | What::Menu => SLIDE,
                _ => QUICK,
            };
            a.go(now, to, winrust_common::motion::enabled().then_some(spring));
        }
        self.busy |= !a.settled(now);
        a.value(now)
    }
    /// There at once.
    pub fn set(&mut self, what: What, to: f32) {
        self.at.entry(what).or_insert_with(|| Animated::new(to)).set(to);
    }
    pub fn forget(&mut self, tab: usize) {
        for w in [What::X(tab), What::W(tab), What::On(tab), What::Hot(tab), What::Cross(tab)] {
            self.at.remove(&w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_runs_there_and_then_rests() {
        let mut m = Moves::default();
        assert_eq!(m.to(What::Add, 0.0, 0.0), 0.0);
        assert!(!m.busy);
        let first = m.to(What::Add, 0.0, 1.0);
        if winrust_common::motion::enabled() {
            assert!(first < 0.5 && m.busy);
        }
        m.set(What::Add, 1.0);
        m.busy = false;
        assert_eq!(m.to(What::Add, 0.0, 1.0), 1.0);
        assert!(!m.busy, "nothing is painted for it any more");
        m.to(What::X(3), 5.0, 5.0);
        m.forget(3);
        assert_eq!(m.to(What::X(3), 9.0, 9.0), 9.0);
    }
}
