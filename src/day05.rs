/// Parses ranges from string input in format "start-end" per line
/// Each line should contain two numbers separated by a hyphen
fn parse_ranges(range_str: &str) -> Vec<(i64, i64)> {
    range_str
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split('-').collect();
            let start = parts[0].trim().parse::<i64>().expect("Failed to parse start of range");
            let end = parts[1].trim().parse::<i64>().expect("Failed to parse end of range");
            (start, end)
        })
        .collect()
}

/// Merges overlapping ranges to improve efficiency of range lookups
/// Takes unsorted ranges and returns sorted non-overlapping merged ranges
fn merge_ranges(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if ranges.is_empty() {
        return ranges;
    }

    // Sort ranges by start point
    ranges.sort_by_key(|&(start, _)| start);

    let mut merged: Vec<(i64, i64)> = Vec::new();
    let mut current_start = ranges[0].0;
    let mut current_end = ranges[0].1;

    for (start, end) in ranges.into_iter().skip(1) {
        if start <= current_end + 1 {
            // Overlapping or touching ranges, merge them
            current_end = current_end.max(end);
        } else {
            // Non-overlapping range, add the previous one and start a new one
            merged.push((current_start, current_end));
            current_start = start;
            current_end = end;
        }
    }

    // Add the last range
    merged.push((current_start, current_end));
    merged
}

/// Parses ingredient IDs from string input, one ID per line
fn parse_ids(ids_str: &str) -> Vec<i64> {
    ids_str
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().parse::<i64>().expect("Failed to parse ID"))
        .collect()
}

/// Part 1: Count how many ingredient IDs are "fresh" (fall into any range)
///
/// The input consists of two sections separated by a blank line:
/// - First section: ranges in format "start-end" per line
/// - Second section: ingredient IDs, one per line
///
/// Returns the count of IDs that fall within at least one of the ranges.
pub fn part_one(input: &str) -> i64 {
    // Split the input into two parts: fresh ranges and available IDs
    let parts: Vec<&str> = input.split("\n\n").collect();
    let ranges_str = parts[0];
    let ids_str = parts[1];

    // Parse fresh ranges into a list of (start, end) tuples
    let ranges = parse_ranges(ranges_str);
    // Merge overlapping ranges for efficiency
    let merged_ranges = merge_ranges(ranges);

    // Parse available ingredient IDs into a list
    let ids = parse_ids(ids_str);

    // Count how many IDs are fresh (fall into any range)
    let mut fresh_count = 0;
    for id in ids {
        // Check if the ID falls into any merged range
        for &(start, end) in &merged_ranges {
            if id >= start && id <= end {
                fresh_count += 1;
                break; // Found in a range, no need to check other ranges
            }
        }
    }

    fresh_count
}

/// Part 2: Count total number of unique IDs covered by all ranges
///
/// Merges overlapping ranges and counts the total number of IDs
/// covered by the merged ranges.
///
/// Returns the total count of unique IDs in all ranges combined.
pub fn part_two(input: &str) -> i64 {
    // Extract the fresh ranges from the first section of input
    let ranges_str = input.split("\n\n").next().unwrap_or("");

    // Parse fresh ranges into a list of (start, end) tuples
    let ranges = parse_ranges(ranges_str);

    // Merge overlapping ranges
    let merged_ranges = merge_ranges(ranges);

    // Count all IDs in the merged ranges
    let mut total_count = 0;
    for (start, end) in &merged_ranges {
        total_count += end - start + 1; // Add the count of IDs in this range
    }

    total_count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(5, 1);
        assert_eq!(part_one(&input1), 3);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(5, 2);
        assert_eq!(part_two(&input2), 14);
    }
}
