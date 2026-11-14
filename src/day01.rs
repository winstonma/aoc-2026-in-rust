#[derive(Debug, Clone, Copy)]
enum Direction {
    Right,
    Left,
}

/// Represents the dial with positions 0-99 in a circular fashion
struct Dial {
    position: i32,
}

impl Dial {
    /// Creates a new dial starting at position 50
    fn new() -> Self {
        Self { position: 50 }
    }

    /// Rotates the dial in the given direction by the given distance
    fn rotate(&mut self, direction: Direction, distance: i32) {
        self.position = match direction {
            Direction::Right => (self.position + distance).rem_euclid(100),
            Direction::Left => (self.position - distance).rem_euclid(100),
        };
    }

    /// Rotates the dial and counts how many times it passes 0 using mathematical calculation
    fn rotate_with_count(
        &mut self,
        distance: i32,
        direction: Direction,
    ) -> i32 {
        let start_pos = self.position;
        let full_cycles = distance / 100;
        let remaining = distance % 100;

        let crosses = match direction {
            Direction::Right => {
                // Moving right: cross 0 if we go past position 0 (from 99 to 0)
                let end_pos = start_pos + remaining;
                full_cycles + if end_pos >= 100 { 1 } else { 0 }
            }
            Direction::Left => {
                // Moving left: cross 0 if we go below position 0 (from 0 to 99)
                full_cycles + if start_pos < remaining { 1 } else { 0 }
            }
        };

        self.position = match direction {
            Direction::Right => (start_pos + distance).rem_euclid(100),
            Direction::Left => (start_pos - distance).rem_euclid(100),
        };

        crosses
    }

    /// Returns true if the dial is pointing at 0
    fn is_at_zero(&self) -> bool {
        self.position == 0
    }
}

/// Parse an instruction line into a direction and distance
fn parse_instruction(line: &str) -> Option<(Direction, i32)> {
    let (direction_str, distance_str) = line.split_at(1);
    let distance = distance_str.parse::<i32>().ok()?;
    let direction = match direction_str {
        "R" => Direction::Right,
        "L" => Direction::Left,
        _ => return None,
    };
    Some((direction, distance))
}

// Function to calculate the number of times the dial points at 0 after rotations
pub fn part_one(input: &str) -> i32 {
    let mut dial = Dial::new();
    let mut zero_count = 0;

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((direction, distance)) = parse_instruction(line) {
            dial.rotate(direction, distance);

            // Count if the dial points at 0 after this rotation
            if dial.is_at_zero() {
                zero_count += 1;
            }
        }
    }

    zero_count
}

// Function to calculate the number of times the dial points at 0 during or after any rotation
pub fn part_two(input: &str) -> i32 {
    let mut dial = Dial::new();
    let mut zero_count = 0;

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((direction, distance)) = parse_instruction(line) {
            zero_count += dial.rotate_with_count(distance, direction);
        }
    }

    zero_count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(1, 1);
        assert_eq!(part_one(&input1), 3);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(1, 1);
        assert_eq!(part_two(&input2), 6);
    }
}
