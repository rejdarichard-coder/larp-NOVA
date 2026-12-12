//! CPU and shader lookup plans for AMD DXR. The GPU still checks both
//! words of each address. The directory only narrows the binary search.
pub(crate) fn ordered(addresses: &[u64], enabled: bool) -> Option<std::borrow::Cow<'_, [u64]>> {
    use std::borrow::Cow;
    if !enabled || addresses.len() < 16 {
        return None;
    }
    if addresses.is_sorted() {
        return Some(Cow::Borrowed(addresses));
    }
    let mut sorted = addresses.to_vec();
    sorted.sort_unstable();
    Some(Cow::Owned(sorted))
}

pub(crate) fn next(all: &[u64], sorted: Option<&[u64]>, at: u64) -> Option<u64> {
    match sorted {
        Some(s) => s.get(s.partition_point(|&a| a <= at)).copied(),
        None => all.iter().copied().filter(|&a| a > at).min(),
    }
}

// Select the eight highest varying address bits. All higher bits are
// identical, so buckets are in order, even across a 4 GiB boundary.
// Zero means no directory. Positive constants encode shift + 1.
pub(crate) fn directory(table: &[u64]) -> Option<(u32, [u32; 257])> {
    let n = table.len() / 2;
    if n < 512 || n > (u32::MAX as usize / 16) {
        return None;
    }
    let shift = 56u32.saturating_sub((table[0] ^ table[2 * n - 2]).leading_zeros());
    let mut bounds = [0; 257];
    let mut bucket = 0;
    for i in 0..n {
        let slot = ((table[2 * i] >> shift) & 255) as usize;
        while bucket <= slot {
            bounds[bucket] = i as u32;
            bucket += 1;
        }
    }
    bounds[bucket..].fill(n as u32);
    // Leave very skewed tables alone.
    if bounds.windows(2).any(|w| w[1] - w[0] > n as u32 / 4) {
        return None;
    }
    Some((shift + 1, bounds))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nova_scratch_exact_successors() {
        for n in [0, 1, 15, 16, 128, 4096] {
            let mut a: Vec<u64> = (0..n).map(|i| (i * 17 % 101) * 256).collect();
            for _ in 0..2 {
                let index = ordered(&a, true);
                for x in a.iter().copied().chain([0, u64::MAX, 257]) {
                    assert_eq!(next(&a, index.as_deref(), x), next(&a, None, x));
                }
                drop(index);
                a.sort_unstable();
            }
        }
    }

    #[test]
    fn nova_directory_preserves_full_width_lookup() {
        assert!(directory(&[]).is_none());
        for shift in [0, 8, 20, 22, 24, 26, 30, 32, 40, 52] {
            let mut table = Vec::new();
            for i in 0..4096u64 {
                table.extend([i << shift, !i]);
            }
            let (code, bounds) = directory(&table).unwrap();
            for k in (0..4096u64).flat_map(|i| {
                let x = i << shift;
                [x, x.wrapping_sub(1), x.wrapping_add(1), x ^ (1 << 63)]
            }) {
                let s = code - 1;
                let (lo, hi) = (k as u32, (k >> 32) as u32);
                let slot = if s >= 32 {
                    hi >> (s - 32)
                } else if s == 0 {
                    lo
                } else {
                    (lo >> s) | (hi << (32 - s))
                };
                let b = (slot & 255) as usize;
                let (a, z) = (bounds[b] as usize, bounds[b + 1] as usize);
                let mut left = a;
                let mut right = z;
                while left < right {
                    let mid = (left + right) / 2;
                    if table[2 * mid] < k {
                        left = mid + 1;
                    } else {
                        right = mid;
                    }
                }
                let found = left < 4096 && table[2 * left] == k;
                assert_eq!(found, k >> shift < 4096 && ((k >> shift) << shift) == k);
                if found {
                    assert_eq!(table[2 * left + 1], !(k >> shift));
                }
            }
        }
        let mut skewed = vec![0; 1024];
        skewed[1022] = u64::MAX;
        assert!(directory(&skewed).is_none());
    }
}
