//! Synthetic exact-cache lookup, replacement and invalidation.
//! No D3D calls or game data. Each sample covers 16 384 invalidations.
#[path = "../crates/larp-gpu/src/draw/exact.rs"]
mod exact;

use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

type CopyRef = Arc<u64>;

#[derive(Default)]
struct Previous {
    slots: Vec<Option<(u64, u64, CopyRef)>>,
    filled: usize,
}

impl Previous {
    fn get(&mut self, address: u64, len: u64) -> Option<&CopyRef> {
        if self.slots.is_empty() {
            self.slots.resize_with(64, || None);
        }
        let i = slot(address, len);
        self.slots[i]
            .as_ref()
            .filter(|(a, l, _)| *a == address && *l == len)
            .map(|(_, _, s)| s)
    }

    fn insert(&mut self, address: u64, len: u64, found: CopyRef) -> &CopyRef {
        let i = slot(address, len);
        if self.slots[i].is_none() {
            self.filled += 1;
        }
        self.slots[i] = Some((address, len, found));
        &self.slots[i].as_ref().unwrap().2
    }

    fn clear(&mut self) {
        if self.filled > 0 {
            self.slots.iter_mut().for_each(|s| *s = None);
            self.filled = 0;
        }
    }
}

fn slot(a: u64, len: u64) -> usize {
    let h = (a ^ a >> 17 ^ len.rotate_left(29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (h >> 58) as usize % 64
}

fn measure(mut pass: impl FnMut() -> u64) -> (u64, u128) {
    let mut samples = [0; 11];
    let expected = pass();
    for sample in &mut samples {
        let start = Instant::now();
        let sum = pass();
        *sample = start.elapsed().as_nanos();
        assert_eq!(sum, expected);
    }
    samples.sort_unstable();
    (expected, samples[5])
}

fn main() {
    // Reproducible addresses spanning all slots. A second lookup of each
    // entry must hit before the frame/descriptor sequence changes.
    let keys: Vec<_> = (0..64)
        .map(|n| (0..).map(|a| a * 4096).find(|a| slot(*a, 32) == n).unwrap())
        .collect();
    let held = Arc::new(1u64);
    println!("occupied,previous_ns,current_ns");
    for n in [1, 2, 4, 8, 16, 32, 64] {
        let ids = black_box(&keys[..n]);
        macro_rules! time {
            ($table:expr) => {{
                let mut cache = $table;
                measure(|| {
                    let mut sum = 0;
                    for _ in 0..16_384 {
                        for &address in black_box(ids) {
                            if cache.get(address, 32).is_none() {
                                sum += **cache.insert(address, 32, held.clone());
                            }
                        }
                        for &address in black_box(ids) {
                            sum += **cache.get(address, 32).unwrap();
                        }
                        cache.clear();
                    }
                    sum
                })
            }};
        }
        let prev = time!(Previous::default());
        let next = time!(exact::Exact::<CopyRef>::default());
        assert_eq!(prev.0, next.0);
        assert_eq!(prev.0, n as u64 * 32768);
        assert_eq!(Arc::strong_count(&held), 1);
        println!("{n},{},{}", prev.1, next.1);
    }
}
