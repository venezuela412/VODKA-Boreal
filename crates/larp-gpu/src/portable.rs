//! Small, device-independent decisions for the portable renderer.
//! The standalone timing tests exercise these without a D3D12 device.
use std::cell::Cell;
use std::time::{Duration, Instant};

const MIB: u64 = 1 << 20;
const GIB: u64 = 1024 * MIB;

/// Add up to 256 MiB of headroom to the normal DXGI target. Taper
/// continuously from 8 to 10 GiB so a fluctuating budget cannot switch
/// between two different targets on consecutive frames.
pub(crate) fn margin(budget: u64, normal: u64) -> u64 {
    let extra = (10 * GIB).saturating_sub(budget) / 8;
    (budget / 16).min(normal.saturating_add(extra)).max(normal)
}

/// Sweep once a second. Only continuously empty heaps are eligible.
/// Paging stalls and overspend retain the caller's emergency policy.
pub(crate) fn spare_age(budget: u64, used: u64, target: u64) -> Option<u64> {
    if budget == 0 || budget >= 10 * GIB {
        return None;
    }
    let room = budget.saturating_sub(used);
    if room <= 256 * MIB {
        Some(2000)
    } else if used >= target.saturating_sub(128 * MIB) {
        Some(4000)
    } else {
        None
    }
}

/// Before the soft target, trim the cold mip cache gradually. The caller
/// accounts for textures awaiting the GPU fence as already freed. Beyond
/// the target or when the cache exceeds its explicit limit, do not defer.
pub(crate) fn trim_goal(budget: u64, used: u64, target: u64, free: u64, goal: u64) -> u64 {
    if budget == 0 || budget >= 10 * GIB || used >= target {
        return goal;
    }
    let step = if target - used <= 128 * MIB {
        32 * MIB
    } else {
        16 * MIB
    };
    goal.min(free.saturating_add(step))
}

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
    fn small_budget_has_extra_room_without_a_cliff_at_eight_gib() {
        let soft = |b: u64| b.saturating_sub(margin(b, (b / 32).max(160 * MIB)));
        assert_eq!(soft(0), 0);
        assert_eq!(soft(2 * GIB), 2 * GIB - 160 * MIB);
        assert_eq!(soft(7 * GIB), 7 * GIB - 448 * MIB);
        assert_eq!(soft(8 * GIB), 8 * GIB - 512 * MIB);
        assert_eq!(soft(10 * GIB), 10 * GIB - 320 * MIB);
        assert_eq!(soft(16 * GIB), 16 * GIB - 512 * MIB);
        for mb in 1..=16_384 {
            let b = mb * MIB;
            let change = soft(b).checked_sub(soft(b - MIB)).unwrap();
            assert!(change <= MIB + MIB / 8);
        }
    }

    #[test]
    fn spare_heaps_age_out_only_close_to_the_budget() {
        let b = 8 * GIB;
        let t = b - 512 * MIB;
        assert_eq!(spare_age(b, t - 129 * MIB, t), None);
        assert_eq!(spare_age(b, t - 128 * MIB, t), Some(4000));
        assert_eq!(spare_age(b, b - 256 * MIB, t), Some(2000));
        assert_eq!(spare_age(10 * GIB, 10 * GIB, t), None);
        assert_eq!(spare_age(0, 0, 0), None);
    }

    #[test]
    fn short_spikes_defer_cold_cache_drops_but_not_urgent_work() {
        let b = 7 * GIB;
        let t = b - 448 * MIB;
        let goal = 192 * MIB;
        let free = 8 * MIB;
        assert_eq!(trim_goal(b, t - 200 * MIB, t, free, goal), 24 * MIB);
        assert_eq!(trim_goal(b, t - MIB, t, free, goal), 40 * MIB);
        assert_eq!(trim_goal(b, t, t, free, goal), goal);
        assert_eq!(trim_goal(b, b, t, free, goal), goal);
        assert_eq!(trim_goal(b, t - MIB, t, free, MIB), MIB);
        assert_eq!(trim_goal(12 * GIB, t - MIB, t, free, goal), goal);
    }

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
