//! Adjust ambient spawning, never the saved profile or the render resolution.
//! A single hitch cannot move the setting. Recovery deliberately takes longer
//! than a reduction so new spawns do not immediately undo a gain in a busy area.

const WINDOW_US: u64 = 2_000_000;
const LEVELS: [u32; 4] = [100, 80, 65, 50];

#[derive(Default, Copy, Clone)]
pub(super) struct Load {
    elapsed: u64,
    frames: u64,
    late: u64,
    good: u8,
    level: usize,
}

impl Load {
    pub(super) fn pause(&mut self) {
        // Keep the density through a loading screen. Do not mix samples
        // from different scenes or count a pause as spare capacity.
        *self = Self {
            level: self.level,
            ..Self::default()
        };
    }

    pub(super) fn record(&mut self, us: u64, fps: u32) -> Option<u32> {
        if !(2_000..=200_000).contains(&us) || !matches!(fps, 45 | 60) {
            self.pause();
            return None;
        }
        let fps = u64::from(fps);
        self.elapsed += us;
        self.frames += 1;
        self.late += u64::from(us * fps > 1_100_000);
        if self.elapsed < WINDOW_US {
            return None;
        }
        let old = self.level;
        // Test both the mean and frequency. One long shader stall, or
        // alternating short and long presents on a fixed-refresh panel,
        // should not empty the streets when average throughput is on target.
        if self.late * 5 >= self.frames && self.elapsed * fps > self.frames * 1_060_000 {
            self.level = (self.level + 1).min(LEVELS.len() - 1);
            self.good = 0;
        } else if self.late * 20 <= self.frames && self.elapsed * fps <= self.frames * 1_025_000 {
            self.good += 1;
            if self.good == 4 {
                self.level = self.level.saturating_sub(1);
                self.good = 0;
            }
        } else {
            self.good = 0;
        }
        self.elapsed = 0;
        self.frames = 0;
        self.late = 0;
        (old != self.level).then_some(LEVELS[self.level])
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
        for (fps, target) in [(45, 22_223), (60, 16_667)] {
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
}
