// Directions for 8 adjacent positions
const DIRECTIONS: [(i32, i32); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1),           (0, 1),
    (1, -1),  (1, 0),  (1, 1)
];

/// Count adjacent paper rolls for a given position
fn count_adjacent_rolls(grid: &[Vec<char>], r: usize, c: usize) -> u32 {
    let rows = grid.len();
    if rows == 0 {
        return 0;
    }
    let cols = grid[0].len();

    let mut count = 0;

    for (dr, dc) in DIRECTIONS.iter() {
        let new_r = r as i32 + dr;
        let new_c = c as i32 + dc;

        // Check if the adjacent position is within bounds
        if new_r >= 0 && new_r < rows as i32 && new_c >= 0 && new_c < cols as i32 {
            let adj_r = new_r as usize;
            let adj_c = new_c as usize;
            if grid[adj_r][adj_c] == '@' {
                count += 1;
            }
        }
    }

    count
}

pub fn part_one(input: &str) -> i64 {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = grid.len();
    if rows == 0 {
        return 0;
    }
    let cols = grid[0].len();

    let mut accessible_count = 0;

    for r in 0..rows {
        for c in 0..cols {
            // Check if current position has a paper roll
            if grid[r][c] == '@' {
                // Count adjacent paper rolls
                let adjacent_count = count_adjacent_rolls(&grid, r, c);

                // If fewer than 4 adjacent rolls, this roll is accessible
                if adjacent_count < 4 {
                    accessible_count += 1;
                }
            }
        }
    }

    accessible_count
}

pub fn part_two(input: &str) -> i64 {
    // Parse the input grid
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let rows = grid.len();
    if rows == 0 {
        return 0;
    }
    let cols = grid[0].len();

    // Create a grid to store adjacent counts for each position
    let mut adjacent_counts = vec![vec![0u32; cols]; rows];

    // Initialize adjacent counts for all positions
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '@' {
                adjacent_counts[r][c] = count_adjacent_rolls(&grid, r, c);
            }
        }
    }

    // Queue of positions that can be removed
    let mut to_remove = Vec::new();

    // Find initial positions that can be removed
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '@' && adjacent_counts[r][c] < 4 {
                to_remove.push((r, c));
            }
        }
    }

    let mut total_removed = 0i64;

    // Process the queue until it's empty
    let mut idx = 0;
    while idx < to_remove.len() {
        let (r, c) = to_remove[idx];
        idx += 1;

        if grid[r][c] == '.' {
            continue; // Already removed
        }

        // Remove the roll
        grid[r][c] = '.';
        total_removed += 1;

        // Update adjacent counts for neighboring cells
        for (dr, dc) in DIRECTIONS.iter() {
            let new_r = r as i32 + dr;
            let new_c = c as i32 + dc;

            // Check if the adjacent position is within bounds
            if new_r >= 0 && new_r < rows as i32 && new_c >= 0 && new_c < cols as i32 {
                let adj_r = new_r as usize;
                let adj_c = new_c as usize;

                if grid[adj_r][adj_c] == '@' {
                    // Decrement the count since we removed a neighboring roll
                    if adjacent_counts[adj_r][adj_c] > 0 {
                        adjacent_counts[adj_r][adj_c] -= 1;

                        // If the count is now below 4, this position can be removed
                        if adjacent_counts[adj_r][adj_c] < 4 {
                            to_remove.push((adj_r, adj_c));
                        }
                    }
                }
            }
        }
    }

    total_removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(4, 1);
        assert_eq!(part_one(&input1), 13);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(4, 2);
        assert_eq!(part_two(&input2), 43);
    }
}
