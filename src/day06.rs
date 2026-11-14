struct Grid<'a> {
    lines: Vec<&'a [u8]>,
    width: usize,
    height: usize,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
        let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
        let height = lines.len();
        Self {
            lines,
            width,
            height,
        }
    }

    // Identifies ranges of columns that contain content (problems)
    // Returns a vector of (start_col_inclusive, end_col_exclusive)
    fn get_problem_ranges(&self) -> Vec<(usize, usize)> {
        if self.width == 0 {
            return vec![];
        }

        let mut col_has_content = vec![false; self.width];

        // Single pass to mark columns that have non-space characters
        for line in &self.lines {
            for (i, &b) in line.iter().enumerate() {
                if b != b' ' {
                    col_has_content[i] = true;
                }
            }
        }

        // Group consecutive columns with content into ranges
        let mut ranges = Vec::new();
        let mut iter = (0..self.width).filter(|&col| col_has_content[col]);

        if let Some(mut start) = iter.next() {
            let mut end = start;
            for col in iter {
                if col == end + 1 {
                    // Consecutive, extend range
                    end = col;
                } else {
                    // Gap found, save current range and start new one
                    ranges.push((start, end + 1));
                    start = col;
                    end = col;
                }
            }
            // Don't forget the last range
            ranges.push((start, end + 1));
        }
        ranges
    }

    // Helper to extract the operator for a specific column range (from the last line)
    fn get_operator(&self, start: usize, end: usize) -> u8 {
        if self.height == 0 {
            return b'+';
        }
        let last_line = self.lines[self.height - 1];

        // Scan the range in the last line for an operator
        for c in start..end {
            if c < last_line.len() {
                let b = last_line[c];
                if b == b'+' || b == b'*' {
                    return b;
                }
            }
        }
        b'+' // Default fallback
    }
}

pub fn part_one(input: &str) -> i64 {
    let grid = Grid::new(input);
    if grid.height < 2 {
        return 0;
    }

    let ranges = grid.get_problem_ranges();
    let mut total = 0;

    for (start, end) in ranges {
        let mut numbers = Vec::new();

        // Process rows in this column block (excluding operator row)
        for row in 0..grid.height - 1 {
            let line = grid.lines[row];

            // Extract text slice for this range safely
            let line_len = line.len();
            if start < line_len {
                let effective_end = std::cmp::min(end, line_len);
                let slice = &line[start..effective_end];

                // Parse the slice as a string
                // We assume ASCII input, so from_utf8_lossy is effectively free/safe
                let s = String::from_utf8_lossy(slice);
                if let Ok(num) = s.trim().parse::<i64>() {
                    numbers.push(num);
                }
            }
        }

        let operator = grid.get_operator(start, end);
        if !numbers.is_empty() {
            match operator {
                b'+' => total += numbers.iter().sum::<i64>(),
                b'*' => total += numbers.iter().product::<i64>(),
                _ => {}
            }
        }
    }

    total
}

pub fn part_two(input: &str) -> i64 {
    let grid = Grid::new(input);
    if grid.height < 2 {
        return 0;
    }

    let ranges = grid.get_problem_ranges();
    let mut total = 0;

    for (start, end) in ranges {
        let mut numbers = Vec::new();

        // Iterate through columns in this problem range
        for col in start..end {
            let mut num_val: i64 = 0;
            let mut has_digits = false;

            // Scan down the rows for this specific column
            for row in 0..grid.height - 1 {
                let line = grid.lines[row];
                if col < line.len() {
                    let b = line[col];
                    if b.is_ascii_digit() {
                        // Accumulate digits: '1', '2' -> 1 * 10 + 2 = 12
                        num_val = num_val * 10 + (b - b'0') as i64;
                        has_digits = true;
                    }
                }
            }

            if has_digits {
                numbers.push(num_val);
            }
        }

        let operator = grid.get_operator(start, end);
        if !numbers.is_empty() {
            match operator {
                b'+' => total += numbers.iter().sum::<i64>(),
                b'*' => total += numbers.iter().product::<i64>(),
                _ => {}
            }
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
        let input1 = read_example(6, 1);
        assert_eq!(part_one(&input1), 4277556);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(6, 2);
        assert_eq!(part_two(&input2), 3263827);
    }
}
