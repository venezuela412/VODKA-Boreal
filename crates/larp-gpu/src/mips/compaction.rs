//! Per-pass bookkeeping for texture compaction. No GPU calls or locks.

use std::collections::VecDeque;

pub(super) const MAX_SPARSE: usize = 64;

/// Map the allocator's heap IDs to their original position, which is the
/// relocation priority. We never keep a heap ID past this compaction pass.
/// A byte stores a one-based position, with zero marking the end of a probe.
pub(super) struct SparseHeaps<'a> {
    ids: &'a [u64],
    slots: [u8; 256],
}

impl<'a> SparseHeaps<'a> {
    // The IDs are aligned addresses. Take high bits after multiplication so
    // adjacent heaps don't cluster in the low bits of the same bucket.
    #[inline]
    fn bucket(id: u64) -> usize {
        (id.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 56) as usize
    }

    pub(super) fn new(ids: &'a [u64]) -> Self {
        let mut slots = [0; 256];
        // The small list and unexpected larger inputs use the original scan.
        if (5..=MAX_SPARSE).contains(&ids.len()) {
            for (index, &id) in ids.iter().enumerate() {
                let mut slot = Self::bucket(id);
                while slots[slot] != 0 {
                    slot = (slot + 1) & 255;
                }
                slots[slot] = (index + 1) as u8;
            }
        }
        Self { ids, slots }
    }

    #[inline]
    pub(super) fn rank(&self, id: u64) -> Option<usize> {
        if !(5..=MAX_SPARSE).contains(&self.ids.len()) {
            return self.ids.iter().position(|&x| x == id);
        }
        let mut slot = Self::bucket(id);
        loop {
            let at = usize::from(self.slots[slot]).checked_sub(1)?;
            if self.ids[at] == id {
                return Some(at);
            }
            slot = (slot + 1) & 255;
        }
    }
}

/// Drops in one frame and one submission become reusable at the same
/// time. Only combine adjacent entries with both stamps equal. Preserve
/// the caller's exact GPU completion and frame grace checks.
#[derive(Default)]
pub(super) struct Retiring {
    batches: VecDeque<(u64, u64, u64)>,
}

impl Retiring {
    #[inline]
    pub(super) fn add(&mut self, submission: u64, frame: u64, bytes: u64) {
        if let Some((last, at, size)) = self.batches.back_mut()
            && *last == submission
            && *at == frame
            && let Some(total) = size.checked_add(bytes)
        {
            *size = total;
            return;
        }
        self.batches.push_back((submission, frame, bytes));
    }

    pub(super) fn outstanding(&mut self, finished: u64, frame: u64, grace: u64) -> u64 {
        let mut total = 0u64;
        self.batches.retain(|&(started, at, bytes)| {
            let pending = finished < started || frame.saturating_sub(at) < grace;
            if pending {
                total = total.saturating_add(bytes);
            }
            pending
        });
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_priority_matches_scan_for_aligned_ids_duplicates_and_misses() {
        let mut ids = (1..=MAX_SPARSE as u64 + 2)
            .rev()
            .map(|n| n << 16)
            .collect::<Vec<_>>();
        ids[31] = ids[2];
        for n in 0..=ids.len() {
            let heaps = SparseHeaps::new(&ids[..n]);
            for id in (0..100).map(|id| id << 16).chain([u64::MAX, 1]) {
                assert_eq!(heaps.rank(id), ids[..n].iter().position(|&x| x == id));
            }
        }
    }

    #[test]
    fn collisions_wrap_around_without_false_matches() {
        let ids = (1..)
            .filter(|&n| SparseHeaps::bucket(n) == 255)
            .take(MAX_SPARSE + 1)
            .collect::<Vec<_>>();
        let heaps = SparseHeaps::new(&ids[..MAX_SPARSE]);
        for (i, &id) in ids.iter().enumerate() {
            assert_eq!(heaps.rank(id), (i < MAX_SPARSE).then_some(i));
        }
    }

    #[test]
    fn grouped_releases_match_individual_accounting_through_stalls() {
        let mut retiring = Retiring::default();
        let mut baseline = VecDeque::new();
        for frame in 0..800u64 {
            for i in 0..(frame * 23 % 256) {
                let item = (frame * 8 + i / 32, frame, 4096 * (1 + i % 33));
                baseline.push_back(item);
                retiring.add(item.0, item.1, item.2);
            }
            // GPU completion can stall across several frames. Some frames
            // also skip trimming because the kept side is empty.
            if frame % 7 == 0 {
                continue;
            }
            let finished = frame / 5 * 40;
            baseline.retain(|&(s, f, _)| s > finished || f + 3 > frame);
            let expected: u64 = baseline.iter().map(|e| e.2).sum();
            assert_eq!(retiring.outstanding(finished, frame, 3), expected);
        }
    }

    #[test]
    fn release_batches_keep_both_clocks_and_late_drops() {
        let mut retiring = Retiring::default();
        for _ in 0..1024 {
            retiring.add(7, 9, 64);
        }
        assert_eq!(retiring.batches.len(), 1);
        retiring.add(8, 9, 2);
        retiring.add(8, 10, 4);
        assert_eq!(retiring.batches.len(), 3);
        assert_eq!(retiring.outstanding(7, 11, 3), 65542);
        assert_eq!(retiring.outstanding(7, 12, 3), 6);
        retiring.add(9, 12, 8);
        assert_eq!(retiring.outstanding(8, 12, 3), 12);
        assert_eq!(retiring.outstanding(8, 15, 3), 8);
        assert_eq!(retiring.outstanding(9, 15, 3), 0);
    }
}
