//! Exact address/length cache for draw buffers without a reusable range.
//! Only the list that owns the cache touches it. Invalidation still drops
//! every live entry before returning, in ascending slot order.
const SLOTS: usize = u64::BITS as usize;

pub(super) struct Exact<T> {
    entries: Vec<Option<(u64, u64, T)>>,
    occupied: u64,
}

impl<T> Default for Exact<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            occupied: 0,
        }
    }
}

impl<T> Exact<T> {
    #[inline]
    fn index(address: u64, len: u64) -> usize {
        let h = (address ^ address >> 17 ^ len.rotate_left(29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (h >> 58) as usize
    }

    #[inline]
    pub(super) fn get(&self, address: u64, len: u64) -> Option<&T> {
        if self.occupied == 0 {
            return None;
        }
        let (a, l, shadow) = self.entries[Self::index(address, len)].as_ref()?;
        (*a == address && *l == len).then_some(shadow)
    }

    #[inline]
    pub(super) fn insert(&mut self, address: u64, len: u64, value: T) -> &T {
        if self.entries.is_empty() {
            self.entries.resize_with(SLOTS, || None);
        }
        let i = Self::index(address, len);
        self.occupied |= 1u64 << i;
        &self.entries[i].insert((address, len, value)).2
    }

    #[inline]
    pub(super) fn clear(&mut self) {
        while self.occupied != 0 {
            let i = self.occupied.trailing_zeros() as usize;
            self.occupied &= self.occupied - 1;
            self.entries[i] = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn misses_do_not_allocate_and_collisions_drop_the_old_copy() {
        let mut map = Exact::default();
        for address in 0..10_000 {
            assert!(map.get(address, 32).is_none());
        }
        assert_eq!(map.entries.capacity(), 0);
        let held = Arc::new(1);
        let address = (0..4096)
            .find(|a| Exact::<u64>::index(*a, 32) == 63)
            .unwrap();
        let other = (address + 1..8192)
            .find(|a| Exact::<u64>::index(*a, 32) == 63)
            .unwrap();
        map.insert(address, 32, held.clone());
        assert_eq!(map.occupied, 1 << 63);
        assert!(map.get(other, 32).is_none());
        assert!(map.get(address, 33).is_none());
        map.insert(other, 32, Arc::new(2));
        assert_eq!(Arc::strong_count(&held), 1);
        assert!(map.get(address, 32).is_none());
        assert_eq!(**map.get(other, 32).unwrap(), 2);
        map.clear();
        assert!(map.get(other, 32).is_none());
    }

    #[test]
    fn matches_the_old_table_including_overwrites_and_full_clears() {
        let mut map = Exact::default();
        let mut old = [None; 64];
        let mut all = 0u64;
        for i in 0..100_000u64 {
            let a = i.wrapping_mul(65537) % 481 * 4096;
            let l = i % 23;
            let h = (a ^ a >> 17 ^ l.rotate_left(29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let idx = (h >> 58) as usize % 64;
            let expected = old[idx].filter(|&(addr, len, _)| addr == a && len == l);
            assert_eq!(map.get(a, l).copied(), expected.map(|e| e.2));
            old[idx] = Some((a, l, i));
            assert_eq!(*map.insert(a, l, i), i);
            all |= map.occupied;
            if i % 577 == 0 || i % 577 < 12 {
                for (a, l, v) in old.iter().flatten() {
                    assert_eq!(map.get(*a, *l), Some(v));
                }
                old.fill(None);
                map.clear();
                assert!(map.entries.iter().all(Option::is_none));
            }
        }
        assert_eq!(all, u64::MAX);
    }
}
