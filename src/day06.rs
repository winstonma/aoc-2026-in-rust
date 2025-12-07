// Helper function to get the padded line grid
fn get_padded_lines(lines: &[&str]) -> Vec<String> {
    let max_len = lines.iter().map(|line| line.len()).max().unwrap_or(0);
    lines.iter()
        .map(|line| format!("{:<width$}", line, width = max_len))
        .collect()
}

// Helper function to find separator columns (vertical columns of spaces)
fn find_separators(padded_lines: &[String]) -> Vec<(usize, usize)> {
    if padded_lines.is_empty() {
        return vec![];
    }

    let max_len = padded_lines[0].len();
    let mut separators = Vec::new();

    for col_idx in 0..max_len {
        let is_separator = padded_lines.iter().all(|line| {
            line.chars().nth(col_idx).unwrap_or(' ') == ' '
        });
        if is_separator {
            separators.push(col_idx);
        }
    }

    // Group consecutive separator positions into separator ranges
    let mut separator_ranges = Vec::new();
    if !separators.is_empty() {
        let mut current_start = separators[0];
        let mut current_end = separators[0];

        for &pos in separators.iter().skip(1) {
            if pos == current_end + 1 {
                // Consecutive separator
                current_end = pos;
            } else {
                // New separator range
                separator_ranges.push((current_start, current_end));
                current_start = pos;
                current_end = pos;
            }
        }
        separator_ranges.push((current_start, current_end));
    }

    separator_ranges
}

// Helper function to get content column ranges based on separator positions
fn get_content_ranges(max_len: usize, separator_ranges: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut content_ranges = Vec::new();

    if separator_ranges.is_empty() {
        // No separators found, entire width is one column
        content_ranges.push((0, max_len));
    } else {
        // Build columns based on separators
        let mut pos = 0;

        for (sep_start, sep_end) in separator_ranges {
            if pos < *sep_start {
                // There's content between previous separator and this one
                content_ranges.push((pos, *sep_start));
            }
            pos = *sep_end + 1; // Move past this separator
        }

        // Handle content after the last separator
        if pos < max_len {
            content_ranges.push((pos, max_len));
        }
    }

    content_ranges
}

pub fn part_one(input: &str) -> i64 {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return 0;
    }

    // Pad all lines to the same length with spaces
    let padded_lines = get_padded_lines(&lines);
    let max_len = padded_lines[0].len();

    // Find separator columns and content ranges
    let separator_ranges = find_separators(&padded_lines);
    let content_ranges = get_content_ranges(max_len, &separator_ranges);

    // Now process each number column
    let mut total = 0;

    for (start, end) in &content_ranges {
        // Extract this column from each line
        let column_lines: Vec<String> = padded_lines.iter()
            .map(|line| {
                let chars: Vec<char> = line.chars().collect();
                chars[*start..*end].iter().collect()
            })
            .collect();

        // Last line should be the operator line
        if column_lines.len() < 2 {
            continue;
        }

        let operator_line = column_lines.last().unwrap();
        let mut numbers = Vec::new();

        // Parse all lines except the last one as numbers
        for j in 0..column_lines.len() - 1 {
            let num_str = column_lines[j].trim();
            if !num_str.is_empty() {
                if let Ok(num) = num_str.parse::<i64>() {
                    numbers.push(num);
                }
            }
        }

        // Extract the operator from the operator line
        let mut operator = '+';
        for ch in operator_line.chars() {
            if ch == '+' || ch == '*' {
                operator = ch;
                break;
            }
        }

        // Calculate the result for this problem
        let result = if !numbers.is_empty() {
            match operator {
                '+' => numbers.iter().sum(),
                '*' => numbers.iter().product(),
                _ => 0,
            }
        } else {
            0
        };

        total += result;
    }

    total
}

pub fn part_two(input: &str) -> i64 {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return 0;
    }

    // Pad all lines to the same length with spaces
    let padded_lines = get_padded_lines(&lines);
    let max_len = padded_lines[0].len();

    // Find separator columns and problem ranges
    let separator_ranges = find_separators(&padded_lines);
    let problem_ranges = get_content_ranges(max_len, &separator_ranges);

    // For each problem range, collect all digits by their column position
    let mut total = 0;

    for (range_start, range_end) in &problem_ranges {
        // Map column positions to digits that appear there
        let mut col_digits: Vec<Vec<char>> = vec![Vec::new(); max_len];

        // Process each number row to extract digits and their positions
        for row_idx in 0..(padded_lines.len() - 1) { // All rows except the operator row
            let line = &padded_lines[row_idx];
            let chars: Vec<char> = line.chars().collect();

            // Find all numbers in this row
            let mut i = 0;
            while i < chars.len() {
                if chars[i].is_ascii_digit() {
                    // Extract the full number
                    let num_start = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    let num_end = i;

                    let num_str: String = chars[num_start..num_end].iter().collect();

                    // Map each digit of this number to its column position
                    for (j, digit_char) in num_str.chars().enumerate() {
                        let col_pos = num_start + j;
                        if col_pos < col_digits.len() {
                            col_digits[col_pos].push(digit_char);
                        }
                    }
                } else {
                    i += 1;
                }
            }
        }

        // Extract the operators for this problem range (from operator row)
        let operator_line = &padded_lines[padded_lines.len() - 1]; // Last line
        let op_chars: Vec<char> = operator_line.chars().collect();

        // Build numbers from digits in the range
        let mut numbers = Vec::new();
        for col in *range_start..*range_end {
            if col < col_digits.len() && !col_digits[col].is_empty() {
                let num_str: String = col_digits[col].iter().collect();
                if let Ok(num) = num_str.parse::<i64>() {
                    numbers.push(num);
                }
            }
        }

        // Find operator for this range
        let mut operator = '+';
        for col in *range_start..*range_end {
            if col < op_chars.len() && (op_chars[col] == '+' || op_chars[col] == '*') {
                operator = op_chars[col];
                break;
            }
        }

        // Calculate the result for this problem
        let result = if !numbers.is_empty() {
            match operator {
                '+' => numbers.iter().sum(),
                '*' => numbers.iter().product(),
                _ => 0,
            }
        } else {
            0
        };

        total += result;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(6, 1);
        assert_eq!(part_one(&input1), 4277556);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(6, 2);
        assert_eq!(part_two(&input2), 3263827);
    }
}
