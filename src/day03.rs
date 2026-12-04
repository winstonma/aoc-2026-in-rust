/// Parses the map and returns the coordinates of every tree (`#`), plus the
/// grid dimensions.
///
/// Coordinates are stored as `i32` for cache density in the inner loops, and the
/// real width/height are returned so callers can index directly.
fn tree_coordinates(input: &str) -> (Vec<(i32, i32)>, usize, usize) {
    let mut trees: Vec<(i32, i32)> = Vec::new();
    let mut height = 0usize;
    let mut width = 0usize;
    for (y, line) in input.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let line = line.trim_end();
        width = line.len();
        for (x, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                trees.push((x as i32, y as i32));
            }
        }
        height = y + 1;
    }
    (trees, width, height)
}

/// Builds a dense boolean grid marking tree positions for O(1) membership tests.
fn tree_grid(width: usize, height: usize, trees: &[(i32, i32)]) -> Vec<bool> {
    let mut grid = vec![false; width * height];
    for &(x, y) in trees {
        grid[y as usize * width + x as usize] = true;
    }
    grid
}

/// Count the number of times four trees (`#`) occur exactly at the four corners
/// of a grid-aligned (axis-aligned) square.
///
/// Each tree is treated as the top-left corner of a square. Walking the side
/// length `s` is bounded by the grid edge, so there are no negative or bounds
/// checks and no square is counted twice.
pub fn part_one(input: &str) -> i32 {
    let (trees, w, h) = tree_coordinates(input);
    let grid = tree_grid(w, h, &trees);

    let mut count = 0i32;
    for &(x, y) in &trees {
        let (x, y) = (x as usize, y as usize);
        let max_s = (w - 1 - x).min(h - 1 - y);
        for s in 1..=max_s {
            if grid[y * w + x + s] && grid[(y + s) * w + x] && grid[(y + s) * w + x + s] {
                count += 1;
            }
        }
    }
    count
}

/// Count squares at any rotation (axis-aligned or tilted) whose four corners
/// are all trees.
///
/// Every square has four edges whose direction vectors are 90° rotations of
/// each other. Exactly one of them has `dx > 0 && dy >= 0`, so counting only
/// edges of that kind yields each square once with no `/ 4`.
///
/// Trees are parsed in row-major order, so `y2 >= y1` is guaranteed for
/// `j > i`. The far corner `x4 = x1 - dy` must be `>= 0`, so once `dy > x1` no
/// later tree can complete a square and the inner loop can break.
pub fn part_two(input: &str) -> i32 {
    let (trees, w, h) = tree_coordinates(input);
    let grid = tree_grid(w, h, &trees);

    let (h_i, w_us) = (h as i32, w);

    let mut count = 0i32;
    for i in 0..trees.len() {
        let (x1, y1) = trees[i];
        for &(x2, y2) in &trees[i + 1..] {
            let dy = y2 - y1;
            if dy > x1 {
                break; // x4 would be negative for this and all later trees
            }
            let dx = x2 - x1;
            if dx <= 0 {
                continue;
            }
            let (x3, y3) = (x2 - dy, y2 + dx);
            if y3 >= h_i {
                continue;
            }
            let (x4, y4) = (x1 - dy, y1 + dx);
            // x4 >= 0 holds (dy <= x1), x3 > x4, y4 <= y3 < h, x3 < w, so no
            // bounds checks are needed in the lookups below.
            if grid[y3 as usize * w_us + x3 as usize]
                && grid[y4 as usize * w_us + x4 as usize]
            {
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(3, 1);
        assert_eq!(part_one(&input1), 30);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(3, 2);
        assert_eq!(part_two(&input2), 196);
    }
}
