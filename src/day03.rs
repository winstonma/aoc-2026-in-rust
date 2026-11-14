pub fn part_one(input: &str) -> i64 {
    input
        .lines()
        .map(|line| {
            let mut max_prefix: Option<u8> = None;
            let mut max_value: i64 = 0;

            for digit in line.bytes() {
                if let Some(prefix) = max_prefix {
                    let value =
                        ((prefix - b'0') as i64) * 10 + (digit - b'0') as i64;
                    max_value = max_value.max(value);
                }
                max_prefix =
                    Some(max_prefix.map_or(digit, |max| max.max(digit)));
            }

            max_value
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
            let mut result = String::new();
            let mut start_idx = 0usize; // Start searching from this index
            let mut to_pick = 12; // Number of digits still to pick

            while to_pick > 0 && start_idx < bytes.len() {
                // We must leave at least (to_pick - 1) digits to the right
                // So the latest position we can pick from is at index (bytes.len() - to_pick)
                let max_possible_end = bytes.len() - to_pick;

                let mut max_digit = b'0';
                let mut max_pos = start_idx;

                // Use an iterator to find the maximum digit in the valid range
                // This resolves the clippy::needless_range_loop warning
                for (i, &byte) in bytes
                    .iter()
                    .enumerate()
                    .take(max_possible_end + 1)
                    .skip(start_idx)
                {
                    if byte > max_digit {
                        max_digit = byte;
                        max_pos = i;
                    }
                }

                // Add the largest digit to our result
                result.push(max_digit as char);
                // Move start index to after the selected digit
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
