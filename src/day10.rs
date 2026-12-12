use rustc_hash::FxHashMap;
use std::collections::{hash_map::Entry, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point {
    x: usize,
    y: usize,
}

/// Sentinel for "unreachable" in the cost matrix — small enough that
/// summing a handful of them won't overflow i64 potentials.
const UNREACHABLE: usize = 1_000_000_000;

fn parse_regions(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions = vec![];
    let mut cur: Vec<Vec<char>> = vec![];
    for line in input.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                regions.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(line.chars().collect());
        }
    }
    if !cur.is_empty() {
        regions.push(cur);
    }
    regions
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

/// Direction offsets (dx, dy), indexed 0=Up, 1=Down, 2=Left, 3=Right.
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
fn bfs_single(grid: &[Vec<char>], start: Point) -> FxHashMap<Point, usize> {
    let mut dist = FxHashMap::default();
    let mut queue = VecDeque::new();
    dist.insert(start, 0);
    queue.push_back((start, 0));

    while let Some((pt, d)) = queue.pop_front() {
        for np in walkable_neighbors(grid, pt) {
            if let Entry::Vacant(e) = dist.entry(np) {
                e.insert(d + 1);
                queue.push_back((np, d + 1));
            }
        }
    }

    dist
}

/// Multiply region costs, returning None on overflow or infeasibility.
fn multiply_region_costs(
    regions: &[Vec<Vec<char>>],
    solver: fn(&[Vec<char>]) -> Option<usize>,
) -> Option<i64> {
    let mut product = 1i64;
    for region in regions {
        let v = solver(region)?;
        product = product.checked_mul(v as i64)?;
    }
    Some(product)
}

/// Minimum-cost assignment via the Hungarian algorithm (square matrix).
fn solve_assignment(cost_matrix: &[Vec<usize>]) -> usize {
    let n = cost_matrix.len();
    assert!(n > 0);
    assert!(cost_matrix.iter().all(|row| row.len() == n), "Hungarian requires a square matrix");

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

fn solve_region(grid: &[Vec<char>]) -> Option<usize> {
    let robots = find_points(grid, '@');
    let shelters = find_points(grid, 'S');
    if robots.is_empty() {
        return Some(0);
    }
    if shelters.is_empty() || robots.len() != shelters.len() {
        return None;
    }

    let cost_matrix: Vec<Vec<usize>> = robots
        .iter()
        .map(|&robot| {
            let dist = bfs_single(grid, robot);
            shelters
                .iter()
                .map(|s| dist.get(s).copied().unwrap_or(UNREACHABLE))
                .collect()
        })
        .collect();

    let result = solve_assignment(&cost_matrix);
    if result >= UNREACHABLE {
        None // no valid assignment exists
    } else {
        Some(result)
    }
}

// ---- Part Two: broadcast mode with A* search ----

/// Maximum number of robots supported by the search.
const MAX_ROBOTS: usize = 16;

/// Flat grid representation for fast lookups in the A* hot loop.
struct FlatGrid {
    width: usize,
    /// dist_to_shelter[y * width + x] (u16::MAX = unreachable)
    dist_to_shelter: Vec<u16>,
    shelter_dist: Vec<Vec<u16>>,
    /// is_shelter[y * width + x]
    is_shelter: Vec<bool>,
    /// next_cell[cell_idx * 4 + di] = neighbor cell index, or u16::MAX if blocked.
    next_cell: Vec<u16>,
}

impl FlatGrid {
    fn new(grid: &[Vec<char>], shelters: &[Point]) -> Self {
        let height = grid.len();
        let width = grid[0].len();
        assert!(grid.iter().all(|r| r.len() == width), "ragged grid not supported");
        let len = height * width;
        assert!(len <= u16::MAX as usize, "grid too large for u16 cell indices");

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

        // Precompute neighbor cell indices: next_cell[cell * 4 + di].
        let mut next_cell = vec![u16::MAX; len * 4];
        for idx in 0..len {
            if !walkable[idx] {
                continue;
            }
            let x = idx % width;
            let y = idx / width;
            for di in 0..4 {
                let nx = x as i64 + DIR_DX[di];
                let ny = y as i64 + DIR_DY[di];
                if nx >= 0 && ny >= 0 && (nx as usize) < width && (ny as usize) < height {
                    let nidx = ny as usize * width + nx as usize;
                    if walkable[nidx] {
                        next_cell[idx * 4 + di] = nidx as u16;
                    }
                }
            }
        }

        // Multi-source BFS from shelters using flat array.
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
                let nidx = next_cell[idx * 4 + di];
                if nidx != u16::MAX && dist_to_shelter[nidx as usize] == u16::MAX {
                    dist_to_shelter[nidx as usize] = d + 1;
                    queue.push_back(nidx as usize);
                }
            }
        }

        let mut shelter_dist = Vec::with_capacity(shelters.len());
        for &s in shelters {
            let mut distances = vec![u16::MAX; len];
            let start = s.y * width + s.x;
            distances[start] = 0;
            queue.push_back(start);
            while let Some(idx) = queue.pop_front() {
                for di in 0..4 {
                    let next = next_cell[idx * 4 + di];
                    if next != u16::MAX && distances[next as usize] == u16::MAX {
                        distances[next as usize] = distances[idx] + 1;
                        queue.push_back(next as usize);
                    }
                }
            }
            shelter_dist.push(distances);
        }

        Self { width, dist_to_shelter, shelter_dist, is_shelter, next_cell }
    }

    /// Move a robot in direction `dir_idx`. Returns new cell index, or current if blocked.
    #[inline]
    fn move_robot(&self, cell_idx: usize, dir_idx: usize) -> u16 {
        let n = self.next_cell[cell_idx * 4 + dir_idx];
        if n == u16::MAX {
            cell_idx as u16 // blocked — stay in place
        } else {
            n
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

    fn bottleneck(&self, positions: &[u16]) -> Option<usize> {
        fn augment(
            robot: usize,
            adj: &[u32],
            seen: &mut u32,
            owner: &mut [usize; MAX_ROBOTS],
        ) -> bool {
            let mut candidates = adj[robot] & !*seen;
            while candidates != 0 {
                let shelter = candidates.trailing_zeros() as usize;
                candidates &= candidates - 1;
                if *seen & (1 << shelter) != 0 {
                    continue;
                }
                *seen |= 1 << shelter;
                if owner[shelter] == usize::MAX || augment(owner[shelter], adj, seen, owner) {
                    owner[shelter] = robot;
                    return true;
                }
            }
            false
        }

        let matches = |limit: usize| {
            let mut adj = [0u32; MAX_ROBOTS];
            for (robot, &cell) in positions.iter().enumerate() {
                for (shelter, distances) in self.shelter_dist.iter().enumerate() {
                    let distance = distances[cell as usize];
                    if distance != u16::MAX && distance as usize <= limit {
                        adj[robot] |= 1 << shelter;
                    }
                }
            }
            let mut owner = [usize::MAX; MAX_ROBOTS];
            (0..positions.len()).all(|robot| augment(robot, &adj, &mut 0, &mut owner))
        };

        let mut lower = self.heuristic(positions);
        if matches(lower) {
            return Some(lower);
        }
        let mut upper = positions
            .iter()
            .flat_map(|&cell| self.shelter_dist.iter().map(move |d| d[cell as usize]))
            .filter(|&distance| distance != u16::MAX)
            .max()? as usize;
        if !matches(upper) {
            return None;
        }
        while lower + 1 < upper {
            let mid = lower + (upper - lower) / 2;
            if matches(mid) {
                upper = mid;
            } else {
                lower = mid;
            }
        }
        Some(upper)
    }

    #[inline]
    fn all_in_shelters(&self, positions: &[u16]) -> bool {
        positions.iter().all(|&p| self.is_shelter[p as usize])
    }

    /// Check if any robot position is unreachable from shelters.
    fn has_unreachable(&self, positions: &[u16]) -> bool {
        positions.iter().any(|&p| self.dist_to_shelter[p as usize] == u16::MAX)
    }
}

fn solve_region_broadcast(grid: &[Vec<char>]) -> Option<usize> {
    let robots = find_points(grid, '@');
    let shelters = find_points(grid, 'S');
    if robots.is_empty() {
        return Some(0);
    }
    if shelters.is_empty() || robots.len() != shelters.len() {
        return None;
    }

    let n = robots.len();
    assert!(n <= MAX_ROBOTS, "too many robots for fixed-size array");

    let fg = FlatGrid::new(grid, &shelters);
    let width = fg.width;

    // Convert robot positions to sorted cell indices.
    let mut initial_cells: Vec<u16> = robots
        .iter()
        .map(|r| (r.y * width + r.x) as u16)
        .collect();
    initial_cells.sort_unstable();

    // Early exit: if any robot can never reach a shelter, bail immediately.
    if fg.has_unreachable(&initial_cells) {
        return None;
    }

    // Components do not change as robots move. If each robot can reach only
    // one shelter, the feasibility check below makes that assignment forced,
    // so the nearest-shelter bound equals the bottleneck bound.
    let matching = initial_cells.iter().any(|&cell| {
        fg.shelter_dist
            .iter()
            .filter(|d| d[cell as usize] != u16::MAX)
            .count()
            > 1
    });
    let h0 = fg.bottleneck(&initial_cells)? as u32;
    match n {
        1..=2 => search_broadcast::<2>(&fg, &initial_cells, matching, h0),
        3..=4 => search_broadcast::<4>(&fg, &initial_cells, matching, h0),
        5..=8 => search_broadcast::<8>(&fg, &initial_cells, matching, h0),
        _ => search_broadcast::<MAX_ROBOTS>(&fg, &initial_cells, matching, h0),
    }
}

fn search_broadcast<const CAP: usize>(
    fg: &FlatGrid,
    initial_cells: &[u16],
    matching: bool,
    h0: u32,
) -> Option<usize> {
    let n = initial_cells.len();
    let mut init_key = [u16::MAX; CAP];
    init_key[..n].copy_from_slice(initial_cells);

    // The bottleneck heuristic is consistent, so f never decreases.
    let mut open = vec![Vec::new(); h0 as usize + 1];
    open[h0 as usize].push((init_key, 0));
    let mut f_cur = h0 as usize;

    let mut best_g: FxHashMap<[u16; CAP], u32> = FxHashMap::default();
    best_g.insert(init_key, 0);

    loop {
        while f_cur < open.len() && open[f_cur].is_empty() {
            f_cur += 1;
        }
        if f_cur == open.len() {
            return None;
        }

        let (positions, g) = open[f_cur].pop().unwrap();

        // Skip stale entries.
        if best_g.get(&positions).is_some_and(|&bg| bg < g) {
            continue;
        }

        let cur_cells = &positions[..n];
        if fg.all_in_shelters(cur_cells) {
            return Some(g as usize);
        }

        for dir_idx in 0..4 {
            // Build next state directly into a padded array — no Vec, no buf.
            let mut next = [u16::MAX; CAP];
            for (i, &p) in cur_cells.iter().enumerate() {
                next[i] = fg.move_robot(p as usize, dir_idx);
            }
            next[..n].sort_unstable();

            // Prune: collision check.
            if next[..n].windows(2).any(|w| w[0] == w[1]) {
                continue;
            }
            if next == positions {
                continue;
            }

            let next_g = g + 1;

            // Prune: dominated by a better path.
            match best_g.entry(next) {
                Entry::Occupied(mut entry) => {
                    if *entry.get() <= next_g {
                        continue;
                    }
                    entry.insert(next_g);
                }
                Entry::Vacant(entry) => {
                    entry.insert(next_g);
                }
            }

            let h = if matching {
                fg.bottleneck(&next[..n])
                    .expect("shelter reachability changed after a move")
            } else {
                fg.heuristic(&next[..n])
            } as u32;
            let f = (next_g + h) as usize;
            debug_assert!(f >= f_cur, "A* heuristic must be consistent");
            if f >= open.len() {
                open.resize_with(f + 1, Vec::new);
            }
            open[f].push((next, next_g));
        }
    }
}

/// Multiply the minimum instructions for each region.
pub fn part_one(input: &str) -> i64 {
    let regions = parse_regions(input);
    multiply_region_costs(&regions, solve_region).unwrap_or(-1)
}

/// Multiply the minimum broadcast instructions for each region.
pub fn part_two(input: &str) -> i64 {
    let regions = parse_regions(input);
    multiply_region_costs(&regions, solve_region_broadcast).unwrap_or(-1)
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
