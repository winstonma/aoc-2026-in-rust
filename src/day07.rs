use itertools::Itertools;
use std::collections::HashMap;
use std::ops::Index;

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

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[row * self.cols + col]
    }
}

fn parse_grid(input: &str) -> Grid<char> {
    let rows: Vec<Vec<char>> =
        input.lines().map(|line| line.chars().collect()).collect();
    let cols = rows.first().map(|r| r.len()).unwrap_or(0);
    Grid::from_vec(rows.into_iter().flatten().collect(), cols)
}

fn find_start_position(grid: &Grid<char>) -> Option<(usize, usize)> {
    grid.indexed_iter()
        .find(|(_, &ch)| ch == 'S')
        .map(|((r, c), _)| (r, c))
}

pub fn part_one(input: &str) -> i64 {
    let grid = parse_grid(input);

    // Find the starting position 'S'
    let (start_row, start_col) =
        find_start_position(&grid).expect("Starting position 'S' not found");

    // Track active beam positions as (row, col)
    let mut active_beams = vec![(start_row, start_col)];
    let mut splits_count = 0;

    while !active_beams.is_empty() {
        let mut next_beams = Vec::new();

        for (row, col) in active_beams {
            // If we're at the bottom of the grid, the beam exits
            if row >= grid.rows() - 1 {
                continue;
            }

            let next_row = row + 1;
            let current_char = grid[(next_row, col)];

            match current_char {
                '^' => {
                    // Split the beam - create beams to the left and right
                    splits_count += 1;

                    // Add left beam if within bounds
                    if col > 0 {
                        next_beams.push((next_row, col - 1));
                    }

                    // Add right beam if within bounds
                    if col < grid.cols() - 1 {
                        next_beams.push((next_row, col + 1));
                    }
                }
                _ => {
                    // Continue downward
                    next_beams.push((next_row, col));
                }
            }
        }

        // Remove duplicate positions using itertools for efficiency
        active_beams = next_beams.into_iter().unique().collect();
    }

    splits_count
}

pub fn part_two(input: &str) -> i64 {
    let grid = parse_grid(input);

    // Find the starting position 'S'
    let (start_row, start_col) =
        find_start_position(&grid).expect("Starting position 'S' not found");

    // Use a queue-based approach to simulate quantum splitting
    // Store (row, col) -> count of particles that reach this position
    let mut particles_at_pos = HashMap::new();
    particles_at_pos.insert((start_row, start_col), 1i64);

    for _row in start_row..grid.rows() - 1 {
        let mut next_particles = HashMap::<(usize, usize), i64>::new();

        for ((cur_row, cur_col), particle_count) in particles_at_pos {
            let next_row = cur_row + 1;

            // If we're at the bottom row, particles stop here
            if next_row >= grid.rows() {
                continue;
            }

            let current_char = grid[(next_row, cur_col)];

            match current_char {
                '^' => {
                    // Split the beam - particle goes left and right
                    // Add left beam if within bounds
                    if cur_col > 0 {
                        *next_particles
                            .entry((next_row, cur_col - 1))
                            .or_insert(0) += particle_count;
                    }

                    // Add right beam if within bounds
                    if cur_col < grid.cols() - 1 {
                        *next_particles
                            .entry((next_row, cur_col + 1))
                            .or_insert(0) += particle_count;
                    }
                }
                _ => {
                    // Continue downward
                    *next_particles
                        .entry((next_row, cur_col))
                        .or_insert(0) += particle_count;
                }
            }
        }

        particles_at_pos = next_particles;
    }

    // Count total number of timelines (each particle represents a unique timeline path)
    particles_at_pos.values().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(7, 1);
        assert_eq!(part_one(&input1), 21);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(7, 2);
        assert_eq!(part_two(&input2), 40);
    }
}
