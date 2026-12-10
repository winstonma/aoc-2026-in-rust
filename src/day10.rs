use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point {
    x: usize,
    y: usize,
}

fn parse_regions(input: &str) -> Vec<Vec<Vec<char>>> {
    input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.chars().collect())
                .collect()
        })
        .collect()
}

fn find_points(grid: &[Vec<char>], target: char) -> Vec<Point> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, &ch)| ch == target)
                .map(move |(x, _)| Point { x, y })
        })
        .collect()
}

fn is_walkable(ch: char) -> bool {
    ch == '.' || ch == 'S' || ch == '@'
}

/// Direction offsets in (dx, dy), indexed 0=Up, 1=Down, 2=Left, 3=Right.
const DIR_DX: [i64; 4] = [0, 0, -1, 1];
const DIR_DY: [i64; 4] = [-1, 1, 0, 0];

/// Yield in-bounds neighbors of `p` that are walkable in `grid`.
fn walkable_neighbors(grid: &[Vec<char>], p: Point) -> impl Iterator<Item = Point> + '_ {
    (0..4).filter_map(move |di| {
        let nx = p.x as i64 + DIR_DX[di];
        let ny = p.y as i64 + DIR_DY[di];
        if nx < 0 || ny < 0 {
            return None;
        }
        let np = Point { x: nx as usize, y: ny as usize };
        if np.y < grid.len() && np.x < grid[np.y].len() && is_walkable(grid[np.y][np.x]) {
            Some(np)
        } else {
            None
        }
    })
}

/// BFS from a single source, returning distances to all reachable cells.
fn bfs_single(grid: &[Vec<char>], start: Point) -> HashMap<Point, usize> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back((start, 0));

    while let Some((pt, d)) = queue.pop_front() {
        for np in walkable_neighbors(grid, pt) {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(np) {
                e.insert(d + 1);
                queue.push_back((np, d + 1));
            }
        }
    }

    dist
}

/// Minimum-cost assignment via the Hungarian algorithm.
fn solve_assignment(cost_matrix: &[Vec<usize>]) -> usize {
    let n = cost_matrix.len();
    if n == 0 {
        return 0;
    }

    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; n + 1];
    let mut p = vec![0usize; n + 1];
    let mut way = vec![0usize; n + 1];

    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![i64::MAX; n + 1];
        let mut used = vec![false; n + 1];

        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = i64::MAX;
            let mut j1 = 0;

            for j in 1..=n {
                if !used[j] {
                    let cur = cost_matrix[i0 - 1][j - 1] as i64 - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }

            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }

            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }

        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }

    (1..=n).map(|j| cost_matrix[p[j] - 1][j - 1]).sum()
}

// ---- Part One: independent shortest paths + assignment ----

fn solve_region(grid: &[Vec<char>]) -> usize {
    let robots = find_points(grid, '@');
    let shelters = find_points(grid, 'S');
    if robots.is_empty() || shelters.is_empty() {
        return 0;
    }

    let cost_matrix: Vec<Vec<usize>> = robots
        .iter()
        .map(|&robot| {
            let dist = bfs_single(grid, robot);
            shelters
                .iter()
                .map(|s| dist.get(s).copied().unwrap_or(usize::MAX / 2))
                .collect()
        })
        .collect();

    solve_assignment(&cost_matrix)
}

// ---- Part Two: broadcast mode with A* search ----

/// Flat grid representation for fast lookups in the A* hot loop.
struct FlatGrid {
    width: usize,
    /// dist_to_shelter[y * width + x] — precomputed multi-source BFS (u16::MAX = unreachable)
    dist_to_shelter: Vec<u16>,
    /// is_shelter[y * width + x]
    is_shelter: Vec<bool>,
    /// neighbor_dirs[cell_idx * 4 + di] = 1 if direction `di` is walkable from that cell.
    neighbor_dirs: Vec<u8>,
}

impl FlatGrid {
    fn new(grid: &[Vec<char>], shelters: &[Point]) -> Self {
        let height = grid.len();
        let width = grid[0].len();
        let len = height * width;

        let mut walkable = vec![false; len];
        let mut is_shelter = vec![false; len];
        for (y, row) in grid.iter().enumerate() {
            for (x, &ch) in row.iter().enumerate() {
                let idx = y * width + x;
                if is_walkable(ch) {
                    walkable[idx] = true;
                }
                if ch == 'S' {
                    is_shelter[idx] = true;
                }
            }
        }

        // Precompute which directions are walkable from each cell
        let mut neighbor_dirs = vec![0u8; len * 4];
        for idx in 0..len {
            if !walkable[idx] {
                continue;
            }
            let x = idx % width;
            let y = idx / width;
            for di in 0..4 {
                let nx = x as i64 + DIR_DX[di];
                let ny = y as i64 + DIR_DY[di];
                if nx >= 0 && ny >= 0 {
                    let nidx = ny as usize * width + nx as usize;
                    if walkable[nidx] {
                        neighbor_dirs[idx * 4 + di] = 1;
                    }
                }
            }
        }

        // Multi-source BFS from shelters using flat array
        let mut dist_to_shelter = vec![u16::MAX; len];
        let mut queue = VecDeque::new();
        for &s in shelters {
            let idx = s.y * width + s.x;
            dist_to_shelter[idx] = 0;
            queue.push_back(idx);
        }
        while let Some(idx) = queue.pop_front() {
            let d = dist_to_shelter[idx];
            for di in 0..4 {
                if neighbor_dirs[idx * 4 + di] == 0 {
                    continue;
                }
                let nidx = match di {
                    0 => idx - width, // Up
                    1 => idx + width, // Down
                    2 => idx - 1,     // Left
                    _ => idx + 1,     // Right
                };
                if dist_to_shelter[nidx] == u16::MAX {
                    dist_to_shelter[nidx] = (d + 1) as u16;
                    queue.push_back(nidx);
                }
            }
        }

        Self { width, dist_to_shelter, is_shelter, neighbor_dirs }
    }

    /// Move a robot in direction `dir_idx`. Returns new cell index, or current if blocked.
    #[inline]
    fn move_robot(&self, cell_idx: usize, dir_idx: usize) -> usize {
        let base = cell_idx * 4;
        if self.neighbor_dirs[base + dir_idx] == 0 {
            return cell_idx;
        }
        match dir_idx {
            0 => cell_idx - self.width,
            1 => cell_idx + self.width,
            2 => cell_idx - 1,
            _ => cell_idx + 1,
        }
    }

    #[inline]
    fn heuristic(&self, positions: &[u16]) -> usize {
        positions
            .iter()
            .map(|&p| self.dist_to_shelter[p as usize] as usize)
            .max()
            .unwrap_or(0)
    }

    #[inline]
    fn all_in_shelters(&self, positions: &[u16]) -> bool {
        positions.iter().all(|&p| self.is_shelter[p as usize])
    }
}

/// A* state with fixed-size position array to avoid heap allocation.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
struct AstState {
    f: u32,
    g: u32,
    /// Sorted cell indices, packed into a fixed-size array.
    /// Only the first `n_robots` entries are meaningful; rest are u16::MAX.
    positions: [u16; 16],
}

fn solve_region_broadcast(grid: &[Vec<char>]) -> usize {
    let robots = find_points(grid, '@');
    let shelters = find_points(grid, 'S');
    if robots.is_empty() || shelters.is_empty() {
        return 0;
    }

    let n = robots.len();

    let fg = FlatGrid::new(grid, &shelters);
    let width = fg.width;

    // Convert robot positions to sorted cell indices
    let mut initial_cells: Vec<u16> = robots
        .iter()
        .map(|r| (r.y * width + r.x) as u16)
        .collect();
    initial_cells.sort_unstable();

    let h0 = fg.heuristic(&initial_cells) as u32;
    let mut open = BinaryHeap::new();
    open.push(Reverse(AstState { f: h0, g: 0, positions: {
        let mut p = [u16::MAX; 16];
        p[..n].copy_from_slice(&initial_cells);
        p
    }}));

    let mut best_g: HashMap<Vec<u16>, u32> = HashMap::new();
    best_g.insert(initial_cells, 0);

    // Reusable stack buffer to avoid Vec allocation in the inner loop.
    let mut buf = [0u16; 16];

    while let Some(Reverse(cur)) = open.pop() {
        let cur_cells = &cur.positions[..n];

        if fg.all_in_shelters(cur_cells) {
            return cur.g as usize;
        }

        // Skip stale entries
        if let Some(&bg) = best_g.get(cur_cells) {
            if bg < cur.g {
                continue;
            }
        }

        for dir_idx in 0..4 {
            // Fill stack buffer — no heap allocation
            let sorted = &mut buf[..n];
            for (i, &p) in cur_cells.iter().enumerate() {
                sorted[i] = fg.move_robot(p as usize, dir_idx) as u16;
            }
            sorted.sort_unstable();

            // Prune: collision check
            if sorted.windows(2).any(|w| w[0] == w[1]) {
                continue;
            }

            let g = cur.g + 1;

            // Prune: dominated by a better path
            if let Some(&bg) = best_g.get(sorted) {
                if bg <= g {
                    continue;
                }
            }
            best_g.insert(sorted.to_vec(), g);

            let h = fg.heuristic(sorted) as u32;
            let mut positions = [u16::MAX; 16];
            positions[..n].copy_from_slice(sorted);
            open.push(Reverse(AstState { f: g + h, g, positions }));
        }
    }

    usize::MAX
}

/// Multiply the minimum instructions for each region.
pub fn part_one(input: &str) -> i64 {
    parse_regions(input)
        .iter()
        .map(|region| solve_region(region) as i64)
        .product()
}

/// Multiply the minimum broadcast instructions for each region.
pub fn part_two(input: &str) -> i64 {
    let results: Option<Vec<i64>> = parse_regions(input)
        .iter()
        .map(|region| {
            let r = solve_region_broadcast(region);
            (r != usize::MAX).then_some(r as i64)
        })
        .collect();

    results.map_or(-1, |v| v.into_iter().product())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(10, 1);
        assert_eq!(part_one(&input1), 48384i64);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(10, 2);
        // From the problem description: 21 * 16 * 34 = 11424
        assert_eq!(part_two(&input2), 11424i64);
    }
}