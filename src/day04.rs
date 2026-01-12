use std::ops::{Index, IndexMut};

// Local Grid implementation to replace external crate
struct Grid<T> {
    data: Vec<T>,
    cols: usize,
    rows: usize,
}

impl<T> Grid<T> {
    fn from_vec(data: Vec<T>, cols: usize) -> Self {
        let rows = if cols == 0 { 0 } else { data.len() / cols };
        Self { data, cols, rows }
    }

    fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            Some(&self.data[row * self.cols + col])
        } else {
            None
        }
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn cols(&self) -> usize {
        self.cols
    }

    fn indexed_iter(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.data
            .iter()
            .enumerate()
            .map(move |(i, val)| ((i / self.cols, i % self.cols), val))
    }
}

impl<T: Clone> Grid<T> {
    fn init(rows: usize, cols: usize, value: T) -> Self {
        Self {
            data: vec![value; rows * cols],
            cols,
            rows,
        }
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[row * self.cols + col]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.data[row * self.cols + col]
    }
}

// Directions for 8 adjacent positions
const DIRECTIONS: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// Count adjacent paper rolls for a given position
fn count_adjacent_rolls(grid: &Grid<char>, row: usize, col: usize) -> u32 {
    DIRECTIONS
        .iter()
        .filter_map(|(dr, dc)| {
            let new_r = row as i32 + dr;
            let new_c = col as i32 + dc;

            if new_r >= 0
                && new_r < grid.rows() as i32
                && new_c >= 0
                && new_c < grid.cols() as i32
            {
                grid.get(new_r as usize, new_c as usize)
            } else {
                None
            }
        })
        .filter(|&&ch| ch == '@')
        .count() as u32
}

pub fn part_one(input: &str) -> i64 {
    let rows: Vec<Vec<char>> =
        input.lines().map(|line| line.chars().collect()).collect();
    if rows.is_empty() {
        return 0;
    }

    let cols = rows[0].len();
    let grid = Grid::from_vec(rows.into_iter().flatten().collect(), cols);

    grid.indexed_iter()
        .filter(|&((r, c), &ch)| {
            ch == '@' && count_adjacent_rolls(&grid, r, c) < 4
        })
        .count() as i64
}

pub fn part_two(input: &str) -> i64 {
    let rows: Vec<Vec<char>> =
        input.lines().map(|line| line.chars().collect()).collect();
    if rows.is_empty() {
        return 0;
    }
    let cols = rows[0].len();

    let mut grid = Grid::from_vec(rows.into_iter().flatten().collect(), cols);
    let mut adjacent_counts = Grid::init(grid.rows(), grid.cols(), 0u32);

    // Initialize adjacent counts for all positions
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if grid[(r, c)] == '@' {
                adjacent_counts[(r, c)] = count_adjacent_rolls(&grid, r, c);
            }
        }
    }

    // Queue of positions that can be removed
    let mut to_remove: Vec<(usize, usize)> = grid
        .indexed_iter()
        .filter(|&((r, c), &ch)| ch == '@' && adjacent_counts[(r, c)] < 4)
        .map(|((r, c), _)| (r, c))
        .collect();

    let mut total_removed = 0i64;
    let mut idx = 0;

    while idx < to_remove.len() {
        let (r, c) = to_remove[idx];
        idx += 1;

        if grid[(r, c)] == '.' {
            continue;
        }

        grid[(r, c)] = '.';
        total_removed += 1;

        // Update adjacent counts for neighboring cells
        for (dr, dc) in DIRECTIONS.iter() {
            let new_r = r as i32 + dr;
            let new_c = c as i32 + dc;

            if new_r >= 0
                && new_r < grid.rows() as i32
                && new_c >= 0
                && new_c < grid.cols() as i32
            {
                let adj_r = new_r as usize;
                let adj_c = new_c as usize;

                if grid[(adj_r, adj_c)] == '@'
                    && adjacent_counts[(adj_r, adj_c)] > 0
                {
                    adjacent_counts[(adj_r, adj_c)] -= 1;

                    if adjacent_counts[(adj_r, adj_c)] < 4 {
                        to_remove.push((adj_r, adj_c));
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
