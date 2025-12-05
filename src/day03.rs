pub fn part_one(input: &str) -> i64 {
    input
        .lines()
        .map(|line| {
            let chars: Vec<u8> = line.bytes().collect();
            let mut max_joltage = 0;

            // Try all possible pairs of batteries in the bank
            for i in 0..chars.len() {
                for j in (i + 1)..chars.len() {
                    let digit1 = (chars[i] - b'0') as i64;
                    let digit2 = (chars[j] - b'0') as i64;
                    let joltage = digit1 * 10 + digit2;
                    max_joltage = max_joltage.max(joltage);
                }
            }

            max_joltage
        })
        .sum()
}

pub fn part_two(input: &str) -> i64 {
    input
        .lines()
        .map(|line| {
            let bytes = line.as_bytes();

            if bytes.len() < 12 {
                // If there are fewer than 12 batteries, we can't turn on 12
                return 0;
            }

            // We need to find the combination of 12 digits that forms the largest possible number
            // The algorithm is to greedily pick the largest possible digit at each position
            // For each position in the result, we look ahead to see where we can still pick
            // enough remaining digits to fill our target of 12 digits
            let mut result = String::new();
            let mut start_idx = 0usize; // Start searching from this index
            let mut to_pick = 12; // Number of digits still to pick

            while to_pick > 0 && start_idx < bytes.len() {
                // We must leave at least (to_pick - 1) digits to the right
                // So the latest position we can pick from is at index (bytes.len() - to_pick)
                let max_possible_end = bytes.len() - to_pick;
                let mut max_digit = b'0';
                let mut max_pos = start_idx;

                // Find the largest digit within the valid range [start_idx, max_possible_end]
                for i in start_idx..=max_possible_end {
                    if bytes[i] > max_digit {
                        max_digit = bytes[i];
                        max_pos = i;
                    }
                }

                // Add the largest digit to our result
                result.push(max_digit as char);
                // Move start index to after the selected digit (greedily exclude previous digits)
                start_idx = max_pos + 1;
                to_pick -= 1;
            }

            result.parse::<i64>().unwrap_or(0)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(3, 1);
        assert_eq!(part_one(&input1), 357);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(3, 2);
        assert_eq!(part_two(&input2), 3121910778619);
    }
}
