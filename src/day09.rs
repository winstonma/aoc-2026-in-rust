use grid::Grid;
use itertools::Itertools;
use std::collections::HashMap;

// Helper function to parse input into coordinates
fn parse_coordinates(input: &str) -> Vec<(i64, i64)> {
    input
        .lines()
        .flat_map(|line| line.split_once(','))
        .map(|(x, y)| (x.trim().parse().unwrap(), y.trim().parse().unwrap()))
        .collect()
}

pub fn part_one(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);

    red_tiles
        .iter()
        .tuple_combinations()
        .map(|(p1, p2)| ((p1.0 - p2.0).abs() + 1) * ((p1.1 - p2.1).abs() + 1))
        .max()
        .unwrap_or(0)
}

pub fn part_two(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);
    if red_tiles.is_empty() {
        return 0;
    }

    // 1. Coordinate Compression
    let xs = red_tiles
        .iter()
        .map(|p| p.0)
        .unique()
        .sorted()
        .collect_vec();
    let ys = red_tiles
        .iter()
        .map(|p| p.1)
        .unique()
        .sorted()
        .collect_vec();

    let x_map: HashMap<_, _> =
        xs.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let y_map: HashMap<_, _> =
        ys.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    // 2. Pre-compute Point Data
    // We store the grid indices (xi, yi) alongside the raw coordinates (x, y)
    // This eliminates HashMap lookups in the hot loop later.
    struct PointData {
        xi: usize,
        yi: usize,
        x: i64,
        y: i64,
    }

    let points: Vec<PointData> = red_tiles
        .iter()
        .map(|p| PointData {
            xi: x_map[&p.0],
            yi: y_map[&p.1],
            x: p.0,
            y: p.1,
        })
        .collect();

    let (w, h) = (xs.len().saturating_sub(1), ys.len().saturating_sub(1));
    if w == 0 || h == 0 {
        return 0;
    }

    // Grid: 1 = invalid/outside, 0 = valid/inside
    let mut invalid_grid = Grid::init(w, h, 1u8);

    // 3. Optimized Grid Construction (Inverted Scanline)
    // Instead of scanning every row and filtering all edges (O(H * N)),
    // we iterate edges and mark the rows they cover (O(N * Avg_Edge_Height)).
    let edges = red_tiles
        .iter()
        .chain(red_tiles.first())
        .tuple_windows::<(&_, &_)>()
        .collect_vec();

    let mut row_intersections: Vec<Vec<usize>> = vec![vec![]; h];

    for (p1, p2) in edges {
        // We only care about vertical edges for the even-odd rule
        if p1.0 == p2.0 {
            let (y_min, y_max) = (p1.1.min(p2.1), p1.1.max(p2.1));
            let x = p1.0;
            let xi = x_map[&x]; // Grid X index

            // Find the range of grid rows this edge covers
            let yi_start = y_map[&y_min];
            let yi_end = y_map[&y_max];

            // Add this vertical line to all relevant rows
            for j in yi_start..yi_end {
                row_intersections[j].push(xi);
            }
        }
    }

    // Process rows to fill the grid
    for j in 0..h {
        row_intersections[j].sort_unstable();
        // Fill space between pairs of vertical lines
        for chunk in row_intersections[j].chunks_exact(2) {
            if let [start_xi, end_xi] = chunk {
                for xi in *start_xi..*end_xi {
                    invalid_grid[(xi, j)] = 0;
                }
            }
        }
    }

    // 4. Build 2D Prefix Sum (using i32 to save space/time, assuming grid fits in RAM)
    let mut prefix = Grid::init(w + 1, h + 1, 0i32);
    for x in 0..w {
        for y in 0..h {
            prefix[(x + 1, y + 1)] = (invalid_grid[(x, y)] as i32)
                + prefix[(x, y + 1)]
                + prefix[(x + 1, y)]
                - prefix[(x, y)];
        }
    }

    // 5. Single-threaded Pair Check
    let mut max_area = 0;

    // Check all pairs (i, j) where i < j
    for i in 0..points.len() {
        let p1 = &points[i];

        for j in (i + 1)..points.len() {
            let p2 = &points[j];

            if p1.x == p2.x || p1.y == p2.y {
                continue;
            }

            // Using pre-computed indices (Direct Access)
            let (xi1, xi2) = (p1.xi.min(p2.xi), p1.xi.max(p2.xi));
            let (yi1, yi2) = (p1.yi.min(p2.yi), p1.yi.max(p2.yi));

            // Sum of invalid blocks in rectangle
            let invalid_count =
                prefix[(xi2, yi2)] - prefix[(xi1, yi2)] - prefix[(xi2, yi1)]
                    + prefix[(xi1, yi1)];

            if invalid_count == 0 {
                let area =
                    ((p1.x - p2.x).abs() + 1) * ((p1.y - p2.y).abs() + 1);
                if area > max_area {
                    max_area = area;
                }
            }
        }
    }

    max_area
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
