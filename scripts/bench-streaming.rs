//! Synthetic CPU comparison. Includes index construction in every pass.
//! No allocator or rendering work is timed. Run with rustc --edition 2024 -O.
#[path = "../crates/larp-gpu/src/mips/compaction.rs"]
mod compaction;
use compaction::{Retiring, SparseHeaps};
use std::hint::black_box;
use std::time::Instant;

fn median_ns(mut f: impl FnMut() -> u64) -> u128 {
    let mut samples = [0; 11];
    for ns in &mut samples {
        let start = Instant::now();
        for _ in 0..64 {
            black_box(f());
        }
        *ns = start.elapsed().as_nanos() / 64;
    }
    samples.sort_unstable();
    samples[5]
}

fn main() {
    // Exercise both contiguous and scattered addresses. Include misses
    // and repeat lookups, as in a pass over many textures on the same heap.
    let heap = |n: u64| 0x1000_0000 + (n * 67 % 257) * 4096;
    let ids = (0..64).map(heap).collect::<Vec<_>>();
    let mut state = 17u32;
    let probes = (0..16_384)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            heap(u64::from(state >> 24))
        })
        .collect::<Vec<_>>();
    println!("heaps,probes,scan_ns,index_ns");
    for n in [1, 4, 8, 16, 32, 64] {
        let ids = &ids[..n];
        let scan = || {
            let ids = black_box(ids);
            black_box(&probes)
                .iter()
                .map(|&id| ids.iter().position(|&v| v == id).unwrap_or(99) as u64)
                .sum()
        };
        let index = || {
            let map = SparseHeaps::new(black_box(ids));
            black_box(&probes)
                .iter()
                .map(|&id| map.rank(id).unwrap_or(99) as u64)
                .sum()
        };
        assert_eq!(scan(), index());
        println!(
            "{n},{},{},{}",
            probes.len(),
            median_ns(scan),
            median_ns(index)
        );
    }
    let schedule = (0..256)
        .map(|i| (i / 64, i % 64 * 4096))
        .collect::<Vec<_>>();
    let original = || {
        let mut q = std::collections::VecDeque::new();
        let mut total = 0;
        for frame in 0..32_u64 {
            for &(submission, bytes) in black_box(&schedule) {
                q.push_back((frame * 4 + submission, frame, bytes));
            }
            let finished = frame.saturating_sub(2) * 4;
            q.retain(|&(s, f, _)| finished < s || frame < f + 3);
            total += q.iter().map(|e| e.2).sum::<u64>();
        }
        total
    };
    let grouped = || {
        let mut q = Retiring::default();
        let mut total = 0;
        for frame in 0..32_u64 {
            for &(submission, bytes) in black_box(&schedule) {
                q.add(frame * 4 + submission, frame, bytes);
            }
            total += q.outstanding(frame.saturating_sub(2) * 4, frame, 3);
        }
        total
    };
    assert_eq!(original(), grouped());
    println!(
        "32 frames of 256 releases, original {} ns, grouped {} ns",
        median_ns(original),
        median_ns(grouped)
    );
}
