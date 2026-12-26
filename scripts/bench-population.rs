//! Exercise the real population controller with a deterministic feedback model.
//! This is a controller test, not a game benchmark or a prediction of game FPS.
//! rustc --edition 2024 -O scripts/bench-population.rs -o bench-population
#[path = "../crates/larp-hle/src/population/adaptive.rs"]
mod adaptive;

const SECOND: u64 = 1_000_000;
const DENSE_END: u64 = 120 * SECOND;
const END: u64 = DENSE_END + 90 * SECOND;

fn run(fps: u32, limit: u32, delay: u64, gpu: bool, assets: bool) {
    // A dense street can sustain at most 'limit' percent of the preset.
    // Above that, the model supplies 26 ms presents instead of the cap.
    // Delay the effect of a spawn change to represent actors leaving the scene.
    // After two minutes the route clears, regardless of the controller.
    let budget = SECOND.div_ceil(u64::from(fps));
    let mut load = adaptive::Load::default();
    let mut request = 100;
    let mut applied = 100;
    let mut pending = std::collections::VecDeque::new();
    let (mut now, mut changes, mut missed, mut late_us, mut restored) = (0, 0, 0, 0, 0u64);
    while now < END {
        while let Some(&(due, next)) = pending.front() {
            if due > now {
                break;
            }
            applied = next;
            pending.pop_front();
        }
        let dense = now < DENSE_END;
        let slow = dense && (applied > limit || gpu || assets);
        let dt = if slow { 26_000 } else { budget };
        if slow {
            missed += 1;
            late_us += dt;
        }
        now += dt;
        if let Some(percent) = load.sample(dt, fps, assets && dense, gpu && dense) {
            assert_ne!(request, percent);
            changes += u32::from(dense);
            request = percent;
            pending.push_back((now + delay, request));
            if request == 100 {
                restored = now;
            }
        }
    }
    assert_eq!(request, 100);
    if gpu || assets || limit == 100 {
        assert_eq!(changes, 0);
    }
    let scene = if gpu {
        "gpu"
    } else if assets {
        "assets"
    } else {
        "traffic"
    };
    println!(
        "{scene},{fps},{limit},{},{changes},{missed},{},{}",
        delay / 1000,
        late_us / 1000,
        restored.saturating_sub(DENSE_END) / 1000
    );
}

fn main() {
    println!("scene,cap,threshold_pct,response_ms,changes,slow_frames,slow_ms,restore_ms");
    for fps in [45, 50, 60] {
        for limit in [100, 80, 65, 50] {
            for delay in [0, 250_000, 1_000_000] {
                run(fps, limit, delay, false, false);
            }
        }
        run(fps, 80, 250_000, true, false);
        run(fps, 80, 250_000, false, true);
    }
}
