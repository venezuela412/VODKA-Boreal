//! Enumerate only vertex buffers read by the layout, in increasing order.

#[inline]
pub(super) fn active(mut mask: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let index = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(index)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn same_slots_as_full_scan_including_empty_sparse_and_high_bit() {
        for small in 0u32..=0xffff {
            for mask in [small, small << 16, small | small.reverse_bits(), !small] {
                assert!(super::active(mask).eq((0..32).filter(|i| mask & (1_u32 << i) != 0)));
            }
        }
    }
}
