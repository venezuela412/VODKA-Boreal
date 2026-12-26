//! Feedback from real presents. Reduce ambient spawning only, leaving
//! scripted actors, the saved profile and render resolution untouched.
const LEVELS: [u32; 4] = [100, 80, 65, 50];

#[derive(Default, Copy, Clone)]
struct Window {
    us: u64,
    frames: u64,
    late: u64,
    // Limit each frame's contribution to 1.5 budgets. Never subtract
    // overlapping worker times from wall time.
    cost: u64,
    blocked: u64,
    saturated: u64,
}

impl Window {
    fn push(&mut self, us: u64, fps: u32, blocked: bool, saturated: bool) {
        self.us += us;
        self.frames += 1;
        self.blocked += u64::from(blocked);
        self.saturated += u64::from(saturated);
        let cost = if blocked {
            1_000_000
        } else {
            (us * u64::from(fps)).min(1_500_000)
        };
        self.late += u64::from(cost > 1_050_000);
        self.cost += cost;
    }

    fn over(&self, threshold: u64) -> bool {
        self.cost > self.frames * threshold
    }
}

#[derive(Default, Copy, Clone)]
pub(super) struct Load {
    slow: Window,
    fast: Window,
    target: u32,
    moderate: bool,
    good: u8,
    level: usize,
    cooldown_us: u64,
}

impl Load {
    pub(super) fn pause(&mut self) {
        // Preserve the applied multiplier across a loading screen.
        *self = Self {
            level: self.level,
            target: self.target,
            ..Self::default()
        };
    }

    fn reduce(&mut self) -> Option<u32> {
        let old = self.level;
        self.level = (self.level + 1).min(LEVELS.len() - 1);
        self.pause();
        // Leave time for the world to respond to the new spawn rates.
        self.cooldown_us = 1_000_000;
        (old != self.level).then_some(LEVELS[self.level])
    }

    #[cfg(test)]
    fn record(&mut self, us: u64, fps: u32) -> Option<u32> {
        self.sample(us, fps, false, false)
    }

    pub(super) fn sample(
        &mut self,
        us: u64,
        fps: u32,
        blocked: bool,
        saturated: bool,
    ) -> Option<u32> {
        if self.target != fps {
            let restore = self.level != 0;
            *self = Self {
                target: fps,
                ..Self::default()
            };
            if restore {
                return Some(100);
            }
        }
        if !(2_000..=200_000).contains(&us) || !matches!(fps, 45 | 50 | 60) {
            self.pause();
            return None;
        }
        self.cooldown_us = self.cooldown_us.saturating_sub(us);
        self.slow.push(us, fps, blocked, saturated);
        // Fast response for targets above 45. Require many late frames together with
        // a real loss of throughput. A busy GPU suppresses both cuts.
        if fps >= 50 && self.cooldown_us == 0 {
            self.fast.push(us, fps, blocked, saturated);
            if self.fast.us >= 500_000 {
                let w = std::mem::take(&mut self.fast);
                let pressure = w.frames >= 12
                    && w.late * 5 >= w.frames * 2
                    && w.saturated * 2 < w.frames
                    && w.blocked * 5 < w.frames
                    && w.over(1_055_000);
                if pressure && (w.over(1_200_000) || self.moderate) {
                    return self.reduce();
                }
                self.moderate = pressure;
            }
        }
        if self.slow.us < 2_000_000 {
            return None;
        }
        let w = std::mem::take(&mut self.slow);
        // Raising the output resolution can saturate the GPU for the whole
        // route. Give the same protection to the slow and fast windows.
        if w.late * 5 >= w.frames && w.over(1_060_000) && w.blocked * 5 < w.frames
            && w.saturated * 2 < w.frames
        {
            return self.reduce();
        }
        // Recovery uses the unmodified cost; a load stall cannot count as headroom.
        if w.late * 20 <= w.frames
            && w.blocked == 0
            && w.us * u64::from(fps) <= w.frames * 1_025_000
        {
            self.good += 1;
            if self.good == 4 {
                self.good = 0;
                if self.level != 0 {
                    self.level -= 1;
                    return Some(LEVELS[self.level]);
                }
            }
        } else {
            self.good = 0;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feed(l: &mut Load, fps: u32, us: u64, n: usize) -> Vec<u32> {
        (0..n).filter_map(|_| l.record(us, fps)).collect()
    }
    #[test]
    fn both_caps_react_to_sustained_drops_and_recover_one_step_after_eight_seconds() {
        for (fps, target) in [(45, 22_223), (50, 20_000), (60, 16_667)] {
            let mut l = Load::default();
            assert_eq!(feed(&mut l, fps, 32_000, 63 * 5), [80, 65, 50]);
            assert!(feed(&mut l, fps, target, fps as usize * 6).is_empty());
            assert_eq!(feed(&mut l, fps, target, fps as usize * 20), [65, 80, 100]);
        }
    }
    #[test]
    fn one_hitch_and_jitter_on_a_fixed_refresh_display_do_not_reduce_density() {
        let mut l = Load::default();
        for _ in 0..10 {
            assert_eq!(l.record(192_000, 45), None);
            assert!(feed(&mut l, 45, 22_222, 90).is_empty());
        }
        for us in [16_667, 16_667, 33_333].into_iter().cycle().take(900) {
            assert_eq!(l.record(us, 45), None);
        }
    }
    #[test]
    fn loading_and_invalid_samples_discard_partial_windows() {
        let mut l = Load::default();
        for _ in 0..20 {
            assert!(feed(&mut l, 45, 30_000, 64).is_empty());
            assert_eq!(l.record(800_000, 45), None);
        }
        assert!(feed(&mut l, 0, 45_000, 1000).is_empty());
        assert_eq!(feed(&mut l, 45, 40_000, 50), [80]);
        assert!(feed(&mut l, 45, 22_223, 270).is_empty());
        l.pause();
        assert!(feed(&mut l, 45, 22_223, 180).is_empty());
    }
    #[test]
    fn response_depends_on_the_requested_cap() {
        assert!(feed(&mut Load::default(), 45, 22_222, 300).is_empty());
        assert_eq!(feed(&mut Load::default(), 60, 22_222, 300), [80, 65, 50]);
    }

    #[test]
    fn fast_response_and_cooldown_respect_frame_budgets() {
        let mut l = Load::default();
        assert!(feed(&mut l, 60, 25_000, 19).is_empty());
        assert_eq!(l.record(25_000, 60), Some(80));
        assert!(feed(&mut l, 60, 25_000, 58).is_empty());
        assert_eq!(l.record(25_000, 60), Some(65));
        let mut mild = Load::default();
        assert!(feed(&mut mild, 60, 18_000, 55).is_empty());
        assert_eq!(mild.record(18_000, 60), Some(80));
        assert!(feed(&mut Load::default(), 60, 17_200, 400).is_empty());
    }

    #[test]
    fn compilation_gpu_pressure_and_fixed_refresh_do_not_trigger_fast_cuts() {
        for (blocked, gpu, n) in [(true, false, 300), (false, true, 79)] {
            let mut l = Load::default();
            for _ in 0..n {
                assert_eq!(l.sample(25_000, 60, blocked, gpu), None);
            }
        }
        let mut l = Load::default();
        for us in [8_333, 25_000].into_iter().cycle().take(1200) {
            assert_eq!(l.record(us, 60), None);
        }
        for _ in 0..12 {
            assert!(feed(&mut l, 60, 16_667, 30).is_empty());
            assert_eq!(l.record(170_000, 60), None);
        }
    }

    #[test]
    fn changed_target_restores_profile_and_forgets_prior_pressure() {
        let mut l = Load::default();
        assert_eq!(feed(&mut l, 60, 25_000, 20), [80]);
        assert_eq!(l.sample(22_222, 45, false, false), Some(100));
        assert!(feed(&mut l, 45, 22_222, 100).is_empty());
        assert_eq!(feed(&mut l, 60, 25_000, 20), [80]);
        assert_eq!(l.sample(33_333, 0, false, false), Some(100));
        assert!(feed(&mut l, 0, 33_333, 400).is_empty());
    }
}
