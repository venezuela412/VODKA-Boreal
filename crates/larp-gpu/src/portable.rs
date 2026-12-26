//! Small, device-independent decisions for the portable renderer.
//! The standalone timing tests exercise these without a D3D12 device.
use std::cell::Cell;
use std::time::{Duration, Instant};

/// The extended sampler range already has linear clamp descriptors. Only
/// entries owned by the title take null point samplers. A view heap, on
/// the other hand, needs null descriptors all the way to its last slot.
pub(crate) fn null_slots(sampler: bool, logical: u32, physical: u32) -> u32 {
    if sampler {
        logical.min(physical)
    } else {
        physical
    }
}

/// Limit the size of *new blocks*, never the texture's resolution or
/// the total texture budget. A VRAM reservation on an APU can be tiny.
pub(crate) fn texture_block(normal: u64, budget: u64, available: u64) -> u64 {
    if budget == 0 || budget > 8 << 30 {
        return normal;
    }
    let ceiling = if available < 2 << 30 {
        16 << 20
    } else if available < 4 << 30 {
        32 << 20
    } else {
        64 << 20
    };
    normal.min(ceiling)
}

fn next_window(us: u32, hit: bool, limit: u32) -> u32 {
    if hit {
        us.saturating_add(2).min(limit)
    } else {
        us / 2
    }
}

/// One short poll on the final, actively translated list of a batch.
/// No queue or recording locks are held. After repeated misses skip the
/// next 32 attempts, then sample again. Longer waits use the normal CV.
pub(crate) fn finish_nearby(limit_us: u32, finished: impl Fn() -> bool) -> bool {
    if limit_us == 0 || finished() {
        return false;
    }
    thread_local! {
        static WINDOW: Cell<(u32, u8)> = const { Cell::new((8, 0)) };
    }
    WINDOW.with(|state| {
        let (window, skip) = state.get();
        if skip != 0 {
            state.set((window, skip - 1));
            return false;
        }
        let us = window.min(limit_us);
        let budget = Duration::from_micros(us.into());
        let start = Instant::now();
        let hit = loop {
            if finished() {
                break true;
            }
            if start.elapsed() >= budget {
                break false;
            }
            std::hint::spin_loop();
        };
        let next = next_window(us, hit, limit_us);
        state.set(if next == 0 { (4, 32) } else { (next, 0) });
        hit
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_retains_its_filter() {
        assert_eq!(null_slots(true, 128, 2048), 128);
        assert_eq!(null_slots(true, 0, 2048), 0);
        assert_eq!(null_slots(true, 2048, 2048), 2048);
        assert_eq!(null_slots(false, 128, 1_000_000), 1_000_000);
    }

    #[test]
    fn compact_blocks_respect_headroom_and_explicitly_smaller_sizes() {
        for (budget, room, expected) in [
            (0, 0, 128),
            (6, 1, 16),
            (8, 2, 32),
            (8, 4, 64),
            (12, 6, 128),
        ] {
            assert_eq!(
                texture_block(128 << 20, budget << 30, room << 30),
                expected << 20
            );
            assert_eq!(texture_block(8 << 20, budget << 30, room << 30), 8 << 20);
        }
    }

    #[test]
    fn short_waits_back_off_and_cannot_exceed_the_cap() {
        let mut us = 8;
        for _ in 0..50 {
            us = next_window(us, true, 24);
        }
        assert_eq!(us, 24);
        for _ in 0..5 {
            us = next_window(us, false, 24);
        }
        assert_eq!(us, 0);
        assert!(!finish_nearby(0, || panic!("disabled")));
        assert!(!finish_nearby(16, || false));
    }
}
