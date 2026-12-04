//! Day 4 — Reprinted Barcodes
//!
//! A barcode printer repeats a short *unit* of color instructions and cuts off
//! the overflow, producing a barcode of any desired length. Given a target
//! barcode (with `?` marking unreadable colors), find the shortest unit that
//! can produce it.
//!
//! For a unit of length `k`, position `i` always shows the unit's color at
//! `i % k`. So for a fixed `k` every *known* color sharing a residue class
//! mod `k` must be identical; `?` imposes no constraint and simply takes
//! whatever color the unit supplies. The answer for a barcode is the smallest
//! such `k`.

/// Fewest instructions to reprint a single barcode.
///
/// For a candidate unit length `k`, position `i` always shows the unit's color
/// at `i % k`, so every *known* color sharing a residue class mod `k` must be
/// identical. We return the smallest `k` that works.
///
/// `seen`/`color` are reused across candidates and stamped with a generation
/// number, so there is no per-`k` reset: a cell from an earlier `k` simply has
/// an older generation and is treated as unset.
///
/// This is O(n²) worst case but exits at the first valid `k`, so on the real
/// part-two barcode (n = 20,000, answer 1,640) it runs ~2 ms in release. A
/// full-autocorrelation bitset version (no early exit) benchmarked at ~29 ms on
/// the same input — about 15× slower — and was reverted; it would only pay off
/// if every candidate `k` had to be checked anyway, or via FFT/NTT correlation.
fn shortest_unit(barcode: &[u8]) -> usize {
    let n = barcode.len();
    if n == 0 {
        return 0;
    }
    let mut seen: Vec<u32> = vec![0; n];
    let mut color: Vec<u8> = vec![b'?'; n];
    for generation in 1u32..=n as u32 {
        let k = generation as usize;
        let mut r = 0usize;
        let mut ok = true;
        for &c in barcode.iter() {
            if c == b'?' {
                r += 1;
                if r == k {
                    r = 0;
                }
                continue;
            }
            if seen[r] == generation && color[r] != c {
                ok = false;
                break;
            }
            seen[r] = generation;
            color[r] = c;
            r += 1;
            if r == k {
                r = 0;
            }
        }
        if ok {
            return generation as usize;
        }
    }
    n
}

/// Total number of instructions required to reprint every barcode.
pub fn part_one(input: &str) -> i32 {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| shortest_unit(line.as_bytes()) as i32)
        .sum()
}

/// Fewest instructions to reprint the single giant barcode formed by removing
/// all newlines from the document.
pub fn part_two(input: &str) -> i32 {
    let barcode: String = input.lines().collect();
    shortest_unit(barcode.as_bytes()) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input = read_example(4, 1);
        assert_eq!(part_one(&input), 16);
    }

    #[test]
    fn example_part_two() {
        let input = read_example(4, 2);
        assert_eq!(part_two(&input), 16);
    }
}
