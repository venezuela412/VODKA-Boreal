//! Run with rustc --edition 2024 --test scripts/test-frame-pacing.rs.
//! Exercise the same frame-time and vertex-slot logic without a GPU or a game.
#[path = "../crates/larp-hle/src/population/adaptive.rs"]
mod adaptive;
#[path = "../crates/larp-gpu/src/draw/vertex_slots.rs"]
mod vertex_slots;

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
