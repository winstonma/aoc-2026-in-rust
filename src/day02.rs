// Parse ranges from the input string
fn parse_ranges(input: &str) -> Vec<(i64, i64)> {
    input
        .trim()
        .split(',')
        .filter(|s| !s.is_empty())
        .filter_map(|range_str| {
            range_str.split_once('-').map(|(start_str, end_str)| {
                (start_str.trim().parse().unwrap(), end_str.trim().parse().unwrap())
            })
        })
        .collect()
}

// Check if an ID is invalid (made of a sequence of digits repeated exactly twice)
fn is_invalid_id(id: i64) -> bool {
    let s = id.to_string();
    let len = s.len();

    // If the length is odd, it can't be made of a sequence repeated exactly twice
    if len % 2 != 0 {
        return false;
    }

    let half = len / 2;
    let (first_half, second_half) = s.split_at(half);
    first_half == second_half
}

// Check if a string is made of a sequence repeated at least min_repetitions times
fn has_repeated_sequence(s: &str, min_repetitions: usize) -> bool {
    let len = s.len();

    // Need at least min_repetitions * 1 character to have that many repetitions
    if len < min_repetitions {
        return false;
    }

    // Try different sequence lengths from 1 to len/2
    for seq_len in 1..=len/2 {
        // Check if the string length is divisible by sequence length
        if len % seq_len != 0 {
            continue;
        }

        let num_repetitions = len / seq_len;

        // If we don't have enough repetitions, skip this sequence length
        if num_repetitions < min_repetitions {
            continue;
        }

        let sequence = &s[..seq_len];

        // Check if the entire string is made of this sequence repeated
        let mut valid = true;
        for i in 0..num_repetitions {
            let start_idx = i * seq_len;
            let end_idx = start_idx + seq_len;
            if &s[start_idx..end_idx] != sequence {
                valid = false;
                break;
            }
        }

        if valid {
            return true;
        }
    }

    false
}

// Check if an ID is invalid (made of a sequence of digits repeated at least twice)
fn is_invalid_id_v2(id: i64) -> bool {
    let s = id.to_string();
    has_repeated_sequence(&s, 2)
}

pub fn part_one(input: &str) -> i64 {
    parse_ranges(input)
        .into_iter()
        .flat_map(|(start, end)| start..=end)
        .filter(|&id| is_invalid_id(id))
        .sum()
}

pub fn part_two(input: &str) -> i64 {
    parse_ranges(input)
        .into_iter()
        .flat_map(|(start, end)| start..=end)
        .filter(|&id| is_invalid_id_v2(id))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(2, 1);
        assert_eq!(part_one(&input1), 1227775554i64);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(2, 2);
        assert_eq!(part_two(&input2), 4174379265i64);
    }
}
