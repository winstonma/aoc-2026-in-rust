// The repeating color sequence the robot travels along, starting on 'r'.
const COLORS: &[u8] = b"roygbv";
const N: usize = COLORS.len();
const INVALID: u8 = u8::MAX;

// byte -> color index, or INVALID
const LUT: [u8; 256] = {
    let mut t = [INVALID; 256];
    let mut i = 0;
    while i < N {
        t[COLORS[i] as usize] = i as u8;
        i += 1;
    }
    t
};

/// Distance (1..=6) from color index `cur` to the next waypoint of color index `tgt`.
/// A waypoint already underneath counts as a full cycle of 6.
#[inline]
fn step(cur: u8, tgt: u8) -> i32 {
    ((tgt + 11 - cur) % 6 + 1) as i32
}

// Robot travels along an infinite repeating sequence of colors "roygbv",
// starting on a red waypoint. Each instruction names the color of the next
// waypoint to reach; the robot always moves forward to the very next
// waypoint of that color. Returns the total distance traveled.
pub fn part_one(input: &str) -> i64 {
    let (mut cur, mut total) = (0u8, 0i64);
    for b in input.bytes() {
        let tgt = LUT[b as usize];
        if tgt != INVALID {
            total += step(cur, tgt) as i64;
            cur = tgt;
        }
    }
    total
}

// The robot always takes the instruction that moves it the furthest. Greedily pick, at
// each step, the still-remaining instruction whose next waypoint of that color is the
// greatest distance ahead of the robot's current position.
pub fn part_two(input: &str) -> i64 {
    let mut counts = [0i64; N];
    for b in input.bytes() {
        let t = LUT[b as usize];
        if t != INVALID {
            counts[t as usize] += 1;
        }
    }
    // The greedy "furthest first" choice visits colors in the order r, v, b, g, y, o,
    // skipping any with a zero count, consuming every instruction of a color before
    // leaving it. Only the counts matter, so instruction order is irrelevant.
    let (mut cur, mut total) = (0u8, 0i64);
    for t in [0u8, 5, 4, 3, 2, 1] {
        let n = counts[t as usize];
        if n > 0 {
            total += step(cur, t) as i64 + 6 * (n - 1);
            cur = t;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(2, 1);
        assert_eq!(part_one(&input1), 11i64);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(2, 2);
        assert_eq!(part_two(&input2), 103i64);
    }
}
