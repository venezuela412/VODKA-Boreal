//! Feedback from real presents. Reduce ambient spawning only, leaving
//! scripted actors, the saved profile and render resolution untouched.
const LEVELS: &[u32] = &[100, 80, 65, 50];
// These are multipliers of the requested preset, not counts of live actors.
const PRESERVED: &[u32] = &[100, 90, 80];
// If a restored level cannot last two slow windows, require more stable
// windows before trying that same step again. Normal recovery stays at 8 s.
const TRIAL_US: u64 = 4_000_000;
const STABLE_WINDOWS: [u8; 3] = [4, 8, 16];

#[derive(Default, Copy, Clone)]
struct Window {
    us: u64,
    frames: u64,
    late: u64,
    last_late_us: u64,
    pressure_frames: u64,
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
        let threshold = if fps == 45 { 1_015_000 } else { 1_050_000 };
        if !saturated && cost > threshold {
            self.last_late_us = self.us;
            self.pressure_frames += 1;
        }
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
    preserve: bool,
    moderate: bool,
    good: u8,
    level: usize,
    cooldown_us: u64,
    trial_us: u64,
    retries: u8,
    settling: bool,
}

impl Load {
    pub(super) fn pause(&mut self) {
        // Preserve the applied multiplier across a loading screen.
        *self = Self {
            level: self.level,
            target: self.target,
            preserve: self.preserve,
            ..Self::default()
        };
    }

    fn reduce(&mut self, levels: &[u32]) -> Option<u32> {
        let old = self.level;
        let retry = self.trial_us > 0;
        let retries = self.retries;
        self.level = (self.level + 1).min(levels.len() - 1);
        self.pause();
        if retry {
            self.retries = (retries + 1).min((STABLE_WINDOWS.len() - 1) as u8);
        }
        // Leave time for the world to respond to the new spawn rates.
        self.cooldown_us = 1_000_000;
        self.settling = true;
        (old != self.level).then_some(levels[self.level])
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
        self.sample_with_policy(us, fps, blocked, saturated, false)
    }

    pub(super) fn sample_with_policy(
        &mut self,
        us: u64,
        fps: u32,
        blocked: bool,
        saturated: bool,
        preserve: bool,
    ) -> Option<u32> {
        if self.target != fps || self.preserve != preserve {
            let restore = self.level != 0;
            *self = Self {
                target: fps,
                preserve,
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
        // The cap still drives presentation. Protected profiles only ask
        // for fewer ambient spawns when the 45 FPS floor is at risk.
        let levels = if preserve { PRESERVED } else { LEVELS };
        let budget_fps = if preserve { 45 } else { fps };
        if self.trial_us > 0 {
            self.trial_us = self.trial_us.saturating_sub(us);
            if self.trial_us == 0 {
                self.retries = 0;
            }
        }
        self.cooldown_us = self.cooldown_us.saturating_sub(us);
        self.slow.push(us, budget_fps, blocked, saturated);
        // Fast response for targets above 45. Require many late frames together with
        // a real loss of throughput. A busy GPU suppresses both cuts.
        if fps >= 50 && self.cooldown_us == 0 {
            self.fast.push(us, budget_fps, blocked, saturated);
            if self.fast.us >= 500_000 {
                let w = std::mem::take(&mut self.fast);
                let pressure = w.frames >= 12
                    && w.pressure_frames > 0
                    && w.late * 5 >= w.frames * 2
                    && w.saturated * 2 < w.frames
                    && w.blocked * 5 < w.frames
                    && w.over(1_055_000);
                if pressure && (w.over(1_200_000) || self.moderate) {
                    return self.reduce(levels);
                }
                self.moderate = pressure;
            }
        }
        if self.slow.us < 2_000_000 {
            return None;
        }
        let w = std::mem::take(&mut self.slow);
        // At the minimum cap, a constant 23 ms (~43 FPS) otherwise
        // misses the 5% late threshold indefinitely. Ignore brief jitter.
        let drift = budget_fps == 45 && w.pressure_frames * 4 >= w.frames * 3 && w.over(1_015_000);
        // The slow window includes the cooldown. On the first window
        // after a cut, require fresh evidence in the last half second.
        if ((w.late * 5 >= w.frames && w.over(1_060_000)) || drift)
            && w.blocked * 5 < w.frames
            && w.saturated * 2 < w.frames
            && w.pressure_frames > 0
            && (!self.settling || w.us - w.last_late_us < 500_000)
        {
            return self.reduce(levels);
        }
        self.settling = false;
        // Recovery uses the unmodified cost; a load stall cannot count as headroom.
        // For protected 50/60 profiles, require a sustained ~49 FPS
        // before restoring traffic. At a 45 cap use the original test.
        let recovery_fps = if preserve { fps.min(50) } else { fps };
        if self.level != 0
            && w.late * 20 <= w.frames
            && w.blocked == 0
            && w.us * u64::from(recovery_fps) <= w.frames * 1_025_000
        {
            self.good += 1;
            // The retry delay belongs to this step alone. Once the higher
            // level holds, the next step starts with the normal requirement.
            let goal = STABLE_WINDOWS[self.retries as usize];
            if self.good >= goal {
                self.good = 0;
                self.level -= 1;
                self.fast = Window::default();
                self.moderate = false;
                self.trial_us = TRIAL_US;
                return Some(levels[self.level]);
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

    #[test]
    fn failed_recoveries_wait_longer_only_for_the_unstable_step() {
        for (fps, budget, frames, late) in [
            (45, 22_223, 90, 80),
            (50, 20_000, 100, 20),
            (60, 16_667, 120, 20),
        ] {
            let mut l = Load::default();
            assert_eq!(feed(&mut l, fps, 25_000, late), [80]);
            for windows in [4, 8, 16, 16] {
                assert!(feed(&mut l, fps, budget, frames * windows - 1).is_empty());
                assert_eq!(l.record(budget, fps), Some(100));
                assert_eq!(feed(&mut l, fps, 25_000, late), [80]);
            }
            // A successful step resets the retry delay. A later load spike
            // gets the original recovery period instead of the longer one.
            assert_eq!(feed(&mut l, fps, budget, frames * 16), [100]);
            assert!(feed(&mut l, fps, budget, frames * 2).is_empty());
            assert_eq!(feed(&mut l, fps, 25_000, late), [80]);
            assert_eq!(feed(&mut l, fps, budget, frames * 4), [100]);
        }
    }

    #[test]
    fn a_further_cut_or_load_screen_does_not_inherit_the_delay() {
        let mut l = Load::default();
        assert_eq!(feed(&mut l, 50, 25_000, 20), [80]);
        assert_eq!(feed(&mut l, 50, 20_000, 400), [100]);
        assert_eq!(feed(&mut l, 50, 25_000, 20), [80]);
        let mut other = l;
        l.pause();
        assert_eq!(feed(&mut l, 50, 20_000, 400), [100]);
        assert_eq!(feed(&mut other, 50, 25_000, 59), [65]);
        assert_eq!(feed(&mut other, 50, 20_000, 400), [80]);
    }

    #[test]
    fn a_settled_window_does_not_trigger_a_second_cut() {
        for (fps, budget, late) in [(45, 22_223, 80), (50, 20_000, 20), (60, 16_667, 20)] {
            let mut l = Load::default();
            assert_eq!(feed(&mut l, fps, 25_000, late), [80]);
            assert!(feed(&mut l, fps, 25_000, 40).is_empty());
            assert!(feed(&mut l, fps, budget, fps as usize * 2).is_empty());
        }
    }

    #[test]
    fn recent_gpu_or_asset_stalls_do_not_validate_a_stale_cpu_cut() {
        for (blocked, gpu) in [(true, false), (false, true)] {
            let mut l = Load::default();
            assert_eq!(feed(&mut l, 45, 25_000, 80), [80]);
            assert!(feed(&mut l, 45, 30_000, 40).is_empty());
            assert!(feed(&mut l, 45, 22_223, 26).is_empty());
            for _ in 0..10 {
                assert_eq!(l.sample(25_000, 45, blocked, gpu), None);
            }
        }
    }

    #[test]
    fn small_sustained_misses_at_the_floor_are_distinct_from_jitter() {
        let mut l = Load::default();
        assert_eq!(feed(&mut l, 45, 23_000, 87), [80]);
        assert!(feed(&mut Load::default(), 45, 22_500, 800).is_empty());
        for (blocked, gpu) in [(true, false), (false, true)] {
            let mut l = Load::default();
            for _ in 0..800 {
                assert_eq!(l.sample(23_000, 45, blocked, gpu), None);
            }
        }
        let mut l = Load::default();
        for us in [23_000, 21_444].into_iter().cycle().take(900) {
            assert_eq!(l.record(us, 45), None);
        }
    }

    #[test]
    fn short_gpu_bursts_alone_do_not_trigger_either_window() {
        for fps in [45, 50, 60] {
            let mut l = Load::default();
            for i in 0..900 {
                let gpu = i % 5 < 2;
                let us = if gpu {
                    33_333
                } else {
                    1_000_000 / u64::from(fps)
                };
                assert_eq!(l.sample(us, fps, false, gpu), None);
            }
        }
    }

    #[test]
    fn protected_profiles_accept_the_whole_45_to_60_band() {
        for cap in [45, 50, 60] {
            for dt in [16_667, 18_182, 20_000, 20_833, 22_222, 22_223] {
                let mut l = Load::default();
                for _ in 0..1800 {
                    assert_eq!(l.sample_with_policy(dt, cap, false, false, true), None);
                }
            }
        }
    }

    #[test]
    fn protected_profiles_limit_cuts_and_require_room_before_recovery() {
        for cap in [45, 50, 60] {
            let mut l = Load::default();
            let samples = |l: &mut Load, dt, count| {
                (0..count)
                    .filter_map(|_| l.sample_with_policy(dt, cap, false, false, true))
                    .collect::<Vec<_>>()
            };
            assert_eq!(samples(&mut l, 32_000, 1000), [90, 80]);
            l.pause();
            assert!(samples(&mut l, 32_000, 500).is_empty());
            if cap > 45 {
                assert!(samples(&mut l, 21_500, 1000).is_empty());
            }
            assert_eq!(samples(&mut l, 1_000_000 / u64::from(cap), 1500), [90, 100]);
        }
    }

    #[test]
    fn protected_profiles_ignore_gpu_and_streaming_and_reset_on_switch() {
        for cap in [45, 50, 60] {
            let mut l = Load::default();
            for (gpu, assets) in [(true, false), (false, true)] {
                for _ in 0..500 {
                    assert_eq!(l.sample_with_policy(33_333, cap, assets, gpu, true), None);
                }
            }
            assert_eq!(feed(&mut l, cap, 32_000, 600), [80, 65, 50]);
            assert_eq!(
                l.sample_with_policy(20_000, cap, false, false, true),
                Some(100)
            );
            assert_eq!(l.sample_with_policy(20_000, cap, false, false, true), None);
            assert!(
                (0..150).any(|_| l.sample_with_policy(32_000, cap, false, false, true) == Some(90))
            );
            assert_eq!(
                l.sample_with_policy(33_333, 0, false, false, true),
                Some(100)
            );
        }
    }
}
