//! Command-list upload placement and exact root constant updates.
use std::ops::Range;

// Raw SRV lists start on dwords. Every other allocation still begins
// on 256 bytes even after a packed list. See larpcity/larp 762f6076e.
pub(crate) fn span(used: u64, len: u64, packed: bool) -> Option<Range<u64>> {
    let alignment = if packed { 4 } else { 256 };
    let at = used.checked_next_multiple_of(alignment)?;
    let size = len.max(1).checked_next_multiple_of(alignment)?;
    Some(at..at.checked_add(size)?)
}

// Return one contiguous write, including unchanged words between edits.
// Unknown state or a changed parameter width requires a complete write.
pub(crate) fn changed(old: Option<&[u32]>, new: &[u32]) -> Range<usize> {
    let Some(old) = old.filter(|s| s.len() == new.len()) else {
        return 0..new.len();
    };
    let Some(first) = old.iter().zip(new).position(|(a, b)| a != b) else {
        return 0..0;
    };
    let trailing = old[first..]
        .iter()
        .zip(&new[first..])
        .rev()
        .take_while(|(a, b)| a == b)
        .count();
    first..new.len() - trailing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nova_mixed_scratch_no_overlap() {
        for used in 0..512 {
            for len in [0, 1, 4, 7, 16, 255, 256, 257, 4096] {
                for packed in [false, true] {
                    let s = span(used, len, packed).unwrap();
                    assert!(s.start >= used && s.end > s.start && s.end - s.start >= len);
                    assert_eq!(s.start % if packed { 4 } else { 256 }, 0);
                    let next = span(s.end, 1, false).unwrap();
                    assert!(next.start >= s.end && next.start % 256 == 0);
                }
            }
        }
        assert!(span(u64::MAX, 1, true).is_none());
        assert!(span(256, u64::MAX, false).is_none());
        assert_eq!(span(252, 4, true), Some(252..256));
    }

    #[test]
    fn nova_partial_constants_replay() {
        for len in 1..=64 {
            let mut gpu = vec![0; len];
            for i in 0..1024 {
                let mut next = gpu.clone();
                next[i % len] ^= i as u32;
                next[(i * 7 + 3) % len] ^= (i * 5) as u32;
                let range = changed(Some(&gpu), &next);
                gpu[range.clone()].copy_from_slice(&next[range]);
                assert_eq!(gpu, next);
                assert!(changed(Some(&gpu), &next).is_empty());
                assert_eq!(changed(None, &next), 0..len);
                assert_eq!(changed(Some(&gpu[1..]), &next), 0..len);
            }
        }
    }
}
