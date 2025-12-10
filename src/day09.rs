use std::collections::HashMap;

// Helper function to parse input into coordinates
fn parse_coordinates(input: &str) -> Vec<(i64, i64)> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let mut parts = line.split(',');
            let x = parts.next()?.trim().parse::<i64>().ok()?;
            let y = parts.next()?.trim().parse::<i64>().ok()?;
            // Check that there are no extra parts
            if parts.next().is_none() {
                Some((x, y))
            } else {
                None
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);

    let mut max_area = 0;

    // For each pair of red tiles, calculate the area of rectangle they form as opposite corners
    for i in 0..red_tiles.len() {
        for j in i + 1..red_tiles.len() {
            let (x1, y1) = red_tiles[i];
            let (x2, y2) = red_tiles[j];

            // Calculate the area of the rectangle formed by these two points as opposite corners
            // Add 1 because we're counting unit squares inclusively
            let width = (x1 - x2).abs() + 1;
            let height = (y1 - y2).abs() + 1;
            let area = width * height;

            // Update the maximum area if this is larger
            max_area = max_area.max(area);
        }
    }

    max_area
}

pub fn part_two(input: &str) -> i64 {
    let red_tiles = parse_coordinates(input);
    if red_tiles.is_empty() {
        return 0;
    }

    // Coordinate Compression
    // Collect all unique X and Y coordinates to create a compressed grid
    let mut xs: Vec<i64> = red_tiles.iter().map(|(x, _)| *x).collect();
    let mut ys: Vec<i64> = red_tiles.iter().map(|(_, y)| *y).collect();
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();

    // Map coordinates to their compressed indices
    let x_map: HashMap<i64, usize> = xs.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let y_map: HashMap<i64, usize> = ys.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    let w = xs.len().saturating_sub(1);
    let h = ys.len().saturating_sub(1);

    if w == 0 || h == 0 {
        return 0;
    }

    // Grid of invalid regions. 1 = invalid/outside, 0 = valid/inside.
    // cell [x][y] represents the rectangular region:
    // x-range: [xs[x], xs[x+1]-1]
    // y-range: [ys[y], ys[y+1]-1]
    // Initialize as 1 (outside)
    let mut invalid_grid = vec![vec![1; h]; w];

    // Precompute vertical edges for scanline algorithm
    let vertical_edges: Vec<(i64, i64, i64)> = (0..red_tiles.len())
        .filter_map(|i| {
            let p1 = red_tiles[i];
            let p2 = red_tiles[(i + 1) % red_tiles.len()];

            if p1.0 == p2.0 {
                let (min_y, max_y) = if p1.1 < p2.1 { (p1.1, p2.1) } else { (p2.1, p1.1) };
                Some((p1.0, min_y, max_y))
            } else {
                None
            }
        })
        .collect();

    // Scanline algorithm to fill valid regions (Point-in-Polygon approach)
    // Iterate over each horizontal strip defined by the compressed Y coordinates
    for j in 0..h {
        let y_start = ys[j];
        let y_end = ys[j+1];

        // We want to find vertical polygon edges that completely span this Y-interval.
        // An edge spans the interval if it starts <= y_start and ends >= y_end (or vice versa).
        let mut intersections: Vec<i64> = vertical_edges
            .iter()
            .filter(|&&(_, min_y, max_y)| min_y <= y_start && max_y >= y_end)
            .map(|&(x, _, _)| x)
            .collect();
        intersections.sort_unstable();

        // Apply Even-Odd rule: areas between pairs of intersections are INSIDE.
        for k in (0..intersections.len()).step_by(2) {
            if k + 1 >= intersections.len() { break; }
            let x_start = intersections[k];
            let x_end = intersections[k+1];

            let xi_start = x_map[&x_start];
            let xi_end = x_map[&x_end];

            // Mark all compressed columns between these X-coordinates as valid (0)
            for xi in xi_start..xi_end {
                invalid_grid[xi][j] = 0;
            }
        }
    }

    // Build 2D Prefix Sum array for O(1) validity checks
    // prefix[x][y] stores the sum of 'invalid_grid' in the rectangle (0,0) to (x-1, y-1)
    let mut prefix = vec![vec![0; h + 1]; w + 1];
    for x in 0..w {
        for y in 0..h {
            prefix[x+1][y+1] = invalid_grid[x][y]
                + prefix[x][y+1]
                + prefix[x+1][y]
                - prefix[x][y];
        }
    }

    let mut max_area = 0;

    // Check all pairs of red tiles
    for i in 0..red_tiles.len() {
        for j in i + 1..red_tiles.len() {
            let (x1, y1) = red_tiles[i];
            let (x2, y2) = red_tiles[j];

            // Skip degenerate rectangles (lines or points)
            if x1 == x2 || y1 == y2 { continue; }

            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);

            // Get compressed indices
            let xi1 = x_map[&min_x];
            let xi2 = x_map[&max_x];
            let yi1 = y_map[&min_y];
            let yi2 = y_map[&max_y];

            // Check if the sum of invalid blocks in this rectangle is 0
            // The rectangle covers compressed grid cells [xi1, xi2-1] x [yi1, yi2-1]
            let invalid_count = prefix[xi2][yi2]
                - prefix[xi1][yi2]
                - prefix[xi2][yi1]
                + prefix[xi1][yi1];

            if invalid_count == 0 {
                let width = (max_x - min_x).abs() + 1;
                let height = (max_y - min_y).abs() + 1;
                max_area = max_area.max(width * height);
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