//! Run with rustc --edition 2024 --test scripts/test-frame-pacing.rs.
//! Exercise the same frame-time and vertex-slot logic without a GPU or a game.
#[path = "../crates/larp-hle/src/population/adaptive.rs"]
mod adaptive;
#[path = "../crates/larp-gpu/src/mips/compaction.rs"]
mod compaction;
#[path = "../crates/larp-gpu/src/draw/vertex_slots.rs"]
mod vertex_slots;
#[path = "../crates/larp-gpu/src/draw/exact.rs"]
mod exact;

#[test]
fn first_population_change_in_six_seconds() {
    // microseconds per present, asset stall, saturated GPU, expected time in ms
    for (us, stall, gpu, expected) in [
        (25_000, false, false, Some(500)),
        (18_000, false, false, Some(1008)),
        (16_667, false, false, None),
        (25_000, false, true, None),
        (25_000, true, false, None),
    ] {
        let mut load = adaptive::Load::default();
        let change = (1..=6_000_000 / us).find_map(|frame| {
            load.sample(us, 60, stall, gpu)
                .map(|percent| (frame * us / 1000, percent))
        });
        assert_eq!(change, expected.map(|ms| (ms, 80)), "{us} {stall} {gpu}");
    }
}

#[test]
fn isolated_texture_stalls_do_not_thin_a_stable_crowd() {
    let mut load = adaptive::Load::default();
    for _ in 0..120 {
        for _ in 0..29 {
            assert_eq!(load.sample(16_667, 60, false, false), None);
        }
        assert_eq!(load.sample(100_000, 60, true, false), None);
    }
}

#[path = "../crates/larp-gpu/src/portable.rs"]
mod portable;

#[test]
fn gpu_saturation_does_not_remove_ambient_traffic() {
    for cap in [45, 50, 60] {
        let mut load = adaptive::Load::default();
        for _ in 0..900 {
            assert_eq!(load.sample(33_333, cap, false, true), None);
        }
        assert!((0..100).any(|_| load.sample(33_333, cap, false, false) == Some(80)));
    }
}

#[test]
fn fifty_has_a_twenty_ms_budget_and_ignores_asset_and_gpu_stalls() {
    for (us, asset, gpu, first) in [
        (20_000, false, false, None),
        (22_222, false, false, Some(46)),
        (25_000, false, false, Some(20)),
        (28_000, true, false, None),
        (28_000, false, true, None),
    ] {
        let mut l = adaptive::Load::default();
        let change = (1..=500).find(|_| l.sample(us, 50, asset, gpu) == Some(80));
        assert_eq!(change, first);
    }
}

#[test]
fn compare_portable_eviction_goals_to_the_previous_policy() {
    // All values are MiB. Replay a spike 20 MiB before the new soft target
    // with 32 MiB of space in the texture heaps. Compare demand for free
    // space, not actual bytes released (the cache holds whole textures).
    const MIB: u64 = 1 << 20;
    for (size, previous, current, old_goal, new_goal) in [
        (4096, 3936, 3840, 108, 32),
        (6144, 5952, 5760, 140, 32),
        (7168, 6944, 6720, 172, 32),
        (8192, 7936, 7680, 204, 32),
        (9216, 8928, 8800, 396, 32),
        (10240, 9920, 9920, 588, 588),
        (16384, 15872, 15872, 972, 972),
    ] {
        let budget = size * MIB;
        let normal = (budget / 32).max(160 * MIB);
        let target = budget - portable::margin(budget, normal);
        let reserve = (budget / 16).clamp(256 * MIB, 1024 * MIB);
        let used = target - 20 * MIB;
        let free = 32 * MIB;
        assert_eq!(budget - normal, previous * MIB);
        assert_eq!(target, current * MIB);
        assert_eq!((used + reserve).saturating_sub(previous * MIB + free), old_goal * MIB);
        let asked = (used + reserve).saturating_sub(target);
        let goal = portable::trim_goal(budget, used, target, free, asked);
        assert_eq!(goal.saturating_sub(free), new_goal * MIB);
        // Full demand is restored at the target, including an overspend.
        for used in [target, budget, budget + 250 * MIB] {
            let asked = used + reserve - target;
            assert_eq!(portable::trim_goal(budget, used, target, free, asked), asked);
        }
    }
}
