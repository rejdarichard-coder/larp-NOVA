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

// ReVictory-RDNA3 cc28bd6b8 and 68017d430: an interrupted build can
// have the same layout but incomplete supporting arrays. A zero-count
// table still has one null descriptor word.
pub(crate) fn complete(
    count: u32,
    entries: usize,
    records: usize,
    words: usize,
    places: usize,
) -> bool {
    entries == records && words == count.max(1) as usize && places == words
}

#[test]
fn nova_descriptor_reuse_needs_all_backing_arrays() {
    assert!(complete(0, 0, 0, 1, 1));
    assert!(complete(128, 4, 4, 128, 128));
    for size in [0, 1, 3, 5, 127, 129] {
        assert!(!complete(128, 4, size, 128, 128));
        assert!(!complete(128, 4, 4, size, 128));
        assert!(!complete(128, 4, 4, 128, size));
    }
}

// Synthetic payload accounting only. Start with 32 known zero words.
// Every eighth allocation uses CBV alignment, the rest are raw lists.
#[test]
fn nova_synthetic_mixed_payload() {
    let mut used = [0u64; 2];
    let mut submitted = 0;
    let mut old = vec![0u32; 32];
    for i in 0..65536usize {
        let raw = i % 8 != 0;
        let n = if raw { 4 * (1 + (i * 19) % 32) } else { 256 };
        for j in 0..2 {
            used[j] = span(used[j], n as u64, j == 1 && raw).unwrap().end;
        }
        let mut new = old.clone();
        new[i % 32] += 1;
        new[(i + 1) % 32] += 1;
        let r = changed(Some(&old), &new);
        submitted += r.len();
        old[r.clone()].copy_from_slice(&new[r]);
        assert_eq!(old, new);
    }
    assert_eq!(used, [16_777_216, 6_815_692]);
    assert_eq!(submitted, 192_512);
}
