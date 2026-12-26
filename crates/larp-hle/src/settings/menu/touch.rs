//! An inward swipe from the upper left opens Boreal without a physical key.
//! Only accept the primary touch contact promoted by Windows, never pen/mouse.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

static REQUEST: AtomicBool = AtomicBool::new(false);
thread_local! {
    static START: Cell<Option<([f32; 2], u32)>> = const { Cell::new(None) };
}

pub(crate) fn promoted(extra: usize) -> bool {
    extra & 0xffff_ff80 == 0xff51_5780
}

pub(crate) fn cancel() {
    START.set(None);
    REQUEST.store(false, Ordering::Release);
}

pub(crate) fn take() -> bool {
    REQUEST.swap(false, Ordering::AcqRel)
}

pub(crate) fn edge(pressed: bool, at: [f32; 2], time: u32) -> bool {
    if pressed {
        let start = (0.0..0.055).contains(&at[0]) && (0.0..0.09).contains(&at[1]);
        START.set(start.then_some((at, time)));
        return start;
    }
    let Some((from, started)) = START.take() else { return false };
    if time.wrapping_sub(started) <= 1000 && at[0] - from[0] >= 0.12
        && (at[1] - from[1]).abs() <= 0.09 && (0.0..=1.0).contains(&at[1])
    {
        REQUEST.store(true, Ordering::Release);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_deliberate_inward_touch_opens_once() {
        assert!(!promoted(0));
        assert!(!promoted(0xff51_5701)); // pen
        assert!(promoted(0xff51_5781));
        assert!(!edge(true, [0.7, 0.3], 0));
        assert!(!edge(false, [0.9, 0.3], 200));
        for (end, time) in [([0.03,0.06],100), ([0.3,0.4],250), ([0.4,0.03],1250)] {
            assert!(edge(true, [0.03,0.04], 0));
            assert!(edge(false, end, time));
            assert!(!take());
        }
        edge(true, [0.02,0.04], 10);
        cancel();
        assert!(!edge(false, [0.3,0.04], 50));
        assert!(!take());
        assert!(edge(true, [0.01,0.025], u32::MAX - 180));
        assert!(edge(false, [0.30,0.03], 170));
        assert!(take());
        assert!(!take());
    }
}
