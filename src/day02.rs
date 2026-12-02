// The repeating color sequence the robot travels along, starting on 'r'.
const COLORS: &[u8] = b"roygbv";

// Distance the robot travels to reach the next waypoint of `color` from its current
// position `cur` (an index into COLORS). Wraps around the repeating sequence, and a
// waypoint already underneath counts as a full cycle of 6. Returns `None` if `color`
// is not part of the repeating sequence.
fn step_distance(cur: usize, color: u8) -> Option<i32> {
    let tgt = COLORS.iter().position(|&x| x == color)?;
    let dist = ((tgt as i32 - cur as i32) % 6 + 6) % 6;
    Some(if dist == 0 { 6 } else { dist })
}

// Robot travels along an infinite repeating sequence of colors "roygbv",
// starting on a red waypoint. Each instruction names the color of the next
// waypoint to reach; the robot always moves forward to the very next
// waypoint of that color. Returns the total distance traveled.
pub fn part_one(input: &str) -> i32 {
    let mut pos = 0i32; // index into the repeating color sequence (starts on 'r')
    let mut total = 0i32;
    for c in input.bytes() {
        let cur = (pos % 6) as usize;
        if let Some(step) = step_distance(cur, c) {
            total += step;
            pos += step;
        }
    }
    total
}

// The robot always takes the instruction that moves it the furthest. Greedily pick, at
// each step, the still-remaining instruction whose next waypoint of that color is the
// greatest distance ahead of the robot's current position.
pub fn part_two(input: &str) -> i32 {
    let mut counts = [0i32; COLORS.len()];
    for c in input.bytes() {
        if let Some(i) = COLORS.iter().position(|&x| x == c) {
            counts[i] += 1;
        }
    }
    let mut pos = 0i32; // index into the repeating color sequence (starts on 'r')
    let mut total = 0i32;
    let remaining: i32 = counts.iter().sum();
    for _ in 0..remaining {
        let cur = (pos % 6) as usize;
        // choose the remaining instruction that moves the robot the furthest
        let mut best_step = -1i32;
        let mut best_color = COLORS[0];
        for (i, count) in counts.iter().enumerate() {
            if *count > 0 {
                if let Some(step) = step_distance(cur, COLORS[i]) {
                    if step > best_step {
                        best_step = step;
                        best_color = COLORS[i];
                    }
                }
            }
        }
        counts[COLORS.iter().position(|&x| x == best_color).unwrap()] -= 1;
        total += best_step;
        pos += best_step;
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
        assert_eq!(part_one(&input1), 11);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(2, 2);
        assert_eq!(part_two(&input2), 103);
    }
}
