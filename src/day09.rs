use std::collections::HashMap;
use itertools::Itertools; // Requires 'itertools' in Cargo.toml

// Helper function to parse input into coordinates
fn parse_coordinates(input: &str) -> Vec<(i64, i64)> {
    input.lines()
        .flat_map(|line| line.split_once(','))
        .map(|(x, y)| (x.trim().parse().unwrap(), y.trim().parse().unwrap()))
        .collect()
}

pub fn part_one(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);

    // Use tuple_combinations to replace nested loops
    red_tiles.iter().tuple_combinations()
        .map(|(p1, p2)| ((p1.0 - p2.0).abs() + 1) * ((p1.1 - p2.1).abs() + 1))
        .max()
        .unwrap_or(0)
}

pub fn part_two(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);
    if red_tiles.is_empty() { return 0; }

    // Coordinate Compression using itertools
    let xs = red_tiles.iter().map(|p| p.0).unique().sorted().collect_vec();
    let ys = red_tiles.iter().map(|p| p.1).unique().sorted().collect_vec();

    let x_map: HashMap<_, _> = xs.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let y_map: HashMap<_, _> = ys.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    let (w, h) = (xs.len().saturating_sub(1), ys.len().saturating_sub(1));
    if w == 0 || h == 0 { return 0; }

    // Grid: 1 = invalid/outside, 0 = valid/inside
    let mut invalid_grid = vec![vec![1; h]; w];

    // Scanline algorithm using tuple_windows for edges
    // Chain the first point to the end to close the loop
    let edges = red_tiles.iter().chain(red_tiles.first())
        .tuple_windows::<(&_, &_)>()
        .collect_vec();

    for (j, (&y_start, &y_end)) in ys.iter().tuple_windows().enumerate() {
        // Find vertical edges spanning this Y-interval
        let intersections = edges.iter()
            .filter(|(p1, p2)| {
                // Is vertical? And does it span the current scanline strip?
                p1.0 == p2.0 && p1.1.min(p2.1) <= y_start && p1.1.max(p2.1) >= y_end
            })
            .map(|(p1, _)| p1.0)
            .sorted()
            .collect_vec();

        // Even-Odd rule: fill between pairs of x-coordinates
        for (x_start, x_end) in intersections.iter().tuple_windows().step_by(2) {
            let xi_start = x_map[x_start];
            let xi_end = x_map[x_end];
            for xi in xi_start..xi_end {
                invalid_grid[xi][j] = 0;
            }
        }
    }

    // Build 2D Prefix Sum
    let mut prefix = vec![vec![0; h + 1]; w + 1];
    for x in 0..w {
        for y in 0..h {
            prefix[x+1][y+1] = invalid_grid[x][y]
                + prefix[x][y+1] + prefix[x+1][y] - prefix[x][y];
        }
    }

    // Check all pairs using tuple_combinations
    red_tiles.iter().tuple_combinations()
        .filter_map(|(p1, p2)| {
            if p1.0 == p2.0 || p1.1 == p2.1 { return None; }

            let (min_x, max_x) = (p1.0.min(p2.0), p1.0.max(p2.0));
            let (min_y, max_y) = (p1.1.min(p2.1), p1.1.max(p2.1));

            let (xi1, xi2) = (x_map[&min_x], x_map[&max_x]);
            let (yi1, yi2) = (y_map[&min_y], y_map[&max_y]);

            // Sum of invalid blocks in rectangle
            let invalid = prefix[xi2][yi2] - prefix[xi1][yi2] - prefix[xi2][yi1] + prefix[xi1][yi1];

            (invalid == 0).then(|| ((max_x - min_x).abs() + 1) * ((max_y - min_y).abs() + 1))
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(9, 1);
        assert_eq!(part_one(&input1), 50);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(9, 2);
        assert_eq!(part_two(&input2), 24);
    }
}