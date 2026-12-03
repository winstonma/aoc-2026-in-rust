/// Parses the map and returns the coordinates of every tree (`#`), plus the
/// grid dimensions.
fn tree_coordinates(input: &str) -> (Vec<(i64, i64)>, usize, usize) {
    let mut trees: Vec<(i64, i64)> = Vec::new();
    let mut height = 0usize;
    let mut width = 0usize;
    for (y, line) in input.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        width = line.len();
        for (x, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                trees.push((x as i64, y as i64));
            }
        }
        height = y + 1;
    }
    (trees, width.max(height), height)
}

/// Builds a dense boolean grid marking tree positions for O(1) membership tests.
fn tree_grid(width: usize, height: usize, trees: &[(i64, i64)]) -> Vec<bool> {
    let mut grid = vec![false; width * height];
    for &(x, y) in trees {
        grid[y as usize * width + x as usize] = true;
    }
    grid
}

/// Returns true if the grid contains a tree at `(x, y)`.
fn has_tree(grid: &[bool], x: i64, y: i64, width: usize) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    let x = x as usize;
    let y = y as usize;
    y < grid.len() / width && x < width && grid[y * width + x]
}

/// Count the number of times four trees (`#`) occur exactly at the four corners
/// of a grid-aligned (axis-aligned) square.
///
/// For each pair of trees sharing a row or column, treat them as one side of a
/// square and check the other two corners. Counting from the left vertical side
/// and the top horizontal side yields two hits per square, so divide by two.
pub fn part_one(input: &str) -> i32 {
    let (trees, width, height) = tree_coordinates(input);
    let grid = tree_grid(width, height, &trees);

    let mut count = 0i64;
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (x1, y1) = trees[i];
            let (x2, y2) = trees[j];
            if x1 == x2 {
                // Vertical side; square extends to the right.
                let s = y2 - y1;
                if has_tree(&grid, x1 + s, y1, width)
                    && has_tree(&grid, x1 + s, y2, width)
                {
                    count += 1;
                }
            } else if y1 == y2 {
                // Horizontal side; square extends downward.
                let s = x2 - x1;
                if has_tree(&grid, x1, y1 + s, width)
                    && has_tree(&grid, x2, y1 + s, width)
                {
                    count += 1;
                }
            }
        }
    }

    (count / 2) as i32
}

/// Count squares at any rotation (axis-aligned or tilted) whose four corners
/// are all trees.
///
/// For each tree taken as a starting corner and every other tree taken as an
/// adjacent corner, the directed edge between them defines exactly one square
/// on one side. Iterating over all ordered pairs means each square is produced
/// once per its four directed edges, so the total is divided by four.
pub fn part_two(input: &str) -> i32 {
    let (trees, width, height) = tree_coordinates(input);
    let grid = tree_grid(width, height, &trees);

    let mut count = 0i64;
    for a in trees.iter().copied() {
        for b in trees.iter().copied() {
            if a == b {
                continue;
            }
            let (x1, y1) = a;
            let (x2, y2) = b;
            let dx = x2 - x1;
            let dy = y2 - y1;
            // The other two corners of the square to one side of edge a->b.
            let x3 = x2 - dy;
            let y3 = y2 + dx;
            let x4 = x1 - dy;
            let y4 = y1 + dx;
            if has_tree(&grid, x3, y3, width) && has_tree(&grid, x4, y4, width) {
                count += 1;
            }
        }
    }

    (count / 4) as i32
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
