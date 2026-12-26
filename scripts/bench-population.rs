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
    if std::env::args().nth(1).as_deref() == Some("--mixed") {
        return mixed_routes();
    }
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

// A sensitivity test, not a calibrated model of a specific APU or game.
// Alternate traffic and quiet periods, inject GPU and loading stalls, and
// let actual density follow the request gradually. All times are in µs.
fn mixed(fps: u32, peak: u64, pulse: u64, lag: u64, jitter: u64) {
    let mut load = adaptive::Load::default();
    let budget = SECOND.div_ceil(u64::from(fps));
    let (mut now, mut changes, mut over, mut density_time, mut late) = (0, 0, 0, 0, 0);
    // Effective density is in thousandths of a percentage point.
    let mut requested = 100u64;
    let mut slow_us = [0u64; 3];
    let mut slow_frames = 0u64;
    let mut effective = 100_000u64;
    while now < 180 * SECOND {
        let phase = now % (pulse + 10 * SECOND);
        let cost = if phase < pulse { peak } else { 2000 };
        let noise = if jitter == 0 {
            0
        } else {
            (now / 100_000).wrapping_mul(3_491_931_133) % jitter
        };
        let asset = now % (11 * SECOND) < 15_000;
        let gpu = now % (29 * SECOND) < SECOND;
        let dt = if asset {
            63_000
        } else if gpu {
            30_000
        } else {
            (11_000 + cost * effective / 100_000 + noise).max(budget)
        };
        if dt > budget * 105 / 100 {
            late += dt;
        }
        // Round up the nominal 45 FPS period just as the synthetic cap does.
        if dt > SECOND.div_ceil(45) {
            over += dt;
            // Each interval belongs to one simulated branch, in dt order.
            slow_us[if asset {
                0
            } else if gpu {
                1
            } else {
                2
            }] += dt;
            slow_frames += 1;
        }
        density_time += dt * requested;
        if lag == 0 {
            effective = requested * 1000;
        } else {
            let gap = (requested * 1000) as i64 - effective as i64;
            effective = (effective as i64 + gap * dt.min(lag) as i64 / lag as i64) as u64;
        }
        if let Some(percent) = load.sample(dt, fps, asset, gpu) {
            changes += 1;
            requested = u64::from(percent);
        }
        now += dt;
    }
    println!(
        "{fps},{peak},{},{},{jitter},{changes},{},{},{},{over},{},{},{},{slow_frames}",
        pulse / SECOND,
        lag / 1000,
        over / 1000,
        late / 1000,
        density_time * 100 / now,
        slow_us[0],
        slow_us[1],
        slow_us[2]
    );
}

fn mixed_routes() {
    println!(
        "cap,peak_us,dense_s,lag_ms,jitter_us,changes,over45_ms,late_ms,density_x100,over45_us,asset_us,gpu_us,traffic_us,slow_frames"
    );
    for fps in [45, 50, 60] {
        for peak in (8_000..=20_000).step_by(2_000) {
            for pulse in [5, 15, 30, 60, 180] {
                for lag in [0, 250, 1000, 2000, 4000] {
                    for jitter in [0, 2000] {
                        mixed(fps, peak, pulse * SECOND, lag * 1000, jitter);
                    }
                }
            }
        }
    }
}
