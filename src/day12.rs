use bitvec::prelude::*;
use std::collections::HashSet;

// Using BitVec for memory efficiency.
// Note: You must add `bitvec = "1"` to your Cargo.toml
type Grid = BitVec;
type ShapeVariations = Vec<Vec<Shape>>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shape {
    cells: Box<[(usize, usize)]>,
    width: usize,
    height: usize,
    id: usize,
}

#[derive(Debug, Clone)]
pub struct BakedShape {
    offsets: Box<[usize]>,
    width: usize,
    max_offset: usize,
}

impl Shape {
    pub fn size(&self) -> usize {
        self.cells.len()
    }

    fn new(rows: Vec<Vec<bool>>, id: usize) -> Self {
        let height = rows.len();
        let width = rows.first().map_or(0, |r| r.len());

        let cells: Box<[_]> = rows
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(_, &filled)| filled)
                    .map(move |(c, _)| (r, c))
            })
            .collect();

        let mut s = Shape {
            cells,
            width,
            height,
            id,
        };
        s.trim()
    }

    fn rotate(&self) -> Shape {
        let new_cells: Vec<_> = self
            .cells
            .iter()
            .map(|&(r, c)| (c, self.height - 1 - r))
            .collect();

        let mut s = Shape {
            cells: new_cells.into_boxed_slice(),
            width: self.height,
            height: self.width,
            id: self.id,
        };
        s.trim()
    }

    fn flip(&self) -> Shape {
        let new_cells: Vec<_> = self
            .cells
            .iter()
            .map(|&(r, c)| (r, self.width - 1 - c))
            .collect();

        let mut s = Shape {
            cells: new_cells.into_boxed_slice(),
            width: self.width,
            height: self.height,
            id: self.id,
        };
        s.trim()
    }

    fn trim(&mut self) -> Shape {
        if self.cells.is_empty() {
            return self.clone();
        }

        let min_r = self.cells.iter().map(|c| c.0).min().unwrap();
        let min_c = self.cells.iter().map(|c| c.1).min().unwrap();

        let mut new_cells: Vec<_> = self
            .cells
            .iter()
            .map(|&(r, c)| (r - min_r, c - min_c))
            .collect();

        // Sort for consistent canonical representation
        new_cells.sort_unstable();

        let max_r = new_cells.iter().map(|c| c.0).max().unwrap();
        let max_c = new_cells.iter().map(|c| c.1).max().unwrap();

        Shape {
            cells: new_cells.into_boxed_slice(),
            width: max_c + 1,
            height: max_r + 1,
            id: self.id,
        }
    }

    pub fn bake(&self, grid_width: usize) -> BakedShape {
        let offsets: Box<[usize]> = self
            .cells
            .iter()
            .map(|&(r, c)| r * grid_width + c)
            .collect();
        let max_offset = offsets.last().copied().unwrap_or(0);

        BakedShape {
            offsets,
            width: self.width,
            max_offset,
        }
    }
}

pub fn get_all_variations(base: &Shape) -> Vec<Shape> {
    let mut variations = HashSet::with_capacity(8);
    let mut curr = base.clone();

    for _ in 0..4 {
        variations.insert(curr.clone());
        variations.insert(curr.flip());
        curr = curr.rotate();
    }

    let mut result: Vec<_> = variations.into_iter().collect();
    // Sort to ensure deterministic behavior for solver heuristics
    result.sort_by(|a, b| a.cells.cmp(&b.cells));
    result
}

struct SolverContext<'a> {
    reqs: &'a [(usize, usize)],
    variations: &'a [Vec<BakedShape>],
    needed_areas: Box<[usize]>,
    max_offsets: Box<[usize]>,
}

pub struct TilingSolver<'a> {
    grid_width: usize,
    grid_height: usize,
    grid: Grid,

    // Optimization: Use u32 generation counter instead of clearing bool array
    // This makes "resetting" visited O(1) instead of O(N)
    visited: Vec<u32>,
    visited_gen: u32,

    queue: Vec<usize>,
    ctx: SolverContext<'a>,
}

impl<'a> TilingSolver<'a> {
    pub fn new(
        grid_width: usize,
        grid_height: usize,
        reqs: &'a [(usize, usize)],
        variations: &'a [Vec<BakedShape>],
    ) -> Self {
        let size = grid_width * grid_height;

        let mut needed_areas = vec![0; reqs.len() + 1];
        let mut total = 0;

        for i in (0..reqs.len()).rev() {
            total += reqs[i].1;
            needed_areas[i] = total;
        }

        let max_offsets = variations
            .iter()
            .map(|vars| vars.iter().map(|v| v.max_offset).max().unwrap_or(0))
            .collect::<Vec<_>>();

        TilingSolver {
            grid_width,
            grid_height,
            grid: BitVec::repeat(false, size),
            visited: vec![0; size],
            visited_gen: 0,
            queue: Vec::with_capacity(size),
            ctx: SolverContext {
                reqs,
                variations,
                needed_areas: needed_areas.into_boxed_slice(),
                max_offsets: max_offsets.into_boxed_slice(),
            },
        }
    }

    fn check_connectivity(
        &mut self,
        needed_area: usize,
        min_shape_size: usize,
        start_search: usize,
        largest_remaining_shape: usize,
    ) -> bool {
        // Increment generation to implicitly "clear" visited
        self.visited_gen += 1;
        self.queue.clear();

        let mut potentially_usable_area = 0;
        let mut max_component_found = 0;

        for i in start_search..self.grid.len() {
            // Check grid and generation check
            // Note: bitvec indexing returns a proxy bit reference
            if !self.grid[i] && self.visited[i] != self.visited_gen {
                let mut region_size = 0;
                self.queue.push(i);
                self.visited[i] = self.visited_gen;

                while let Some(curr) = self.queue.pop() {
                    region_size += 1;

                    // Unrolled neighbor checks for performance
                    // Avoids allocating [Option; 4] array in inner loop
                    let r = curr / self.grid_width;
                    let c = curr % self.grid_width;

                    // Up
                    if r > 0 {
                        let next = curr - self.grid_width;
                        if !self.grid[next]
                            && self.visited[next] != self.visited_gen
                        {
                            self.visited[next] = self.visited_gen;
                            self.queue.push(next);
                        }
                    }
                    // Down
                    if r < self.grid_height - 1 {
                        let next = curr + self.grid_width;
                        if !self.grid[next]
                            && self.visited[next] != self.visited_gen
                        {
                            self.visited[next] = self.visited_gen;
                            self.queue.push(next);
                        }
                    }
                    // Left
                    if c > 0 {
                        let next = curr - 1;
                        if !self.grid[next]
                            && self.visited[next] != self.visited_gen
                        {
                            self.visited[next] = self.visited_gen;
                            self.queue.push(next);
                        }
                    }
                    // Right
                    if c < self.grid_width - 1 {
                        let next = curr + 1;
                        if !self.grid[next]
                            && self.visited[next] != self.visited_gen
                        {
                            self.visited[next] = self.visited_gen;
                            self.queue.push(next);
                        }
                    }
                }

                if region_size >= min_shape_size {
                    potentially_usable_area += region_size;
                    max_component_found =
                        max_component_found.max(region_size);

                    // Optimization: If we already found enough area, stop early?
                    // No, because we might need to know if we have fragmentation.
                    // But if we found a massive component that fits everything, we might be good.
                    if potentially_usable_area >= needed_area
                        && max_component_found >= largest_remaining_shape
                    {
                        return true;
                    }
                }
            }
        }

        // Critical Pruning:
        // 1. Is total area enough?
        // 2. Is the largest connected component big enough to hold the largest remaining piece?
        potentially_usable_area >= needed_area
            && max_component_found >= largest_remaining_shape
    }

    pub fn solve(&mut self, _total_cells: usize) -> bool {
        self.solve_recursive(0, 0, 0, 0, _total_cells)
    }

    fn solve_recursive(
        &mut self,
        req_idx: usize,
        last_pos: usize,
        last_var_idx: usize,
        min_free_idx: usize,
        current_empty_count: usize,
    ) -> bool {
        if req_idx >= self.ctx.reqs.len() {
            return true;
        }

        let needed_area = self.ctx.needed_areas[req_idx];
        if current_empty_count < needed_area {
            return false;
        }

        let (shape_id, shape_size) = self.ctx.reqs[req_idx];
        let grid_len = self.grid.len();

        // Find the next actual free cell
        let mut next_min = min_free_idx;
        // Use unsafe get_unchecked for performance.
        // BitVec::get_unchecked returns a BitRef proxy which we must dereference.
        while next_min < grid_len
            && unsafe { *self.grid.get_unchecked(next_min) }
        {
            next_min += 1;
        }

        if next_min == grid_len {
            return false; // Should have been caught by area check, but safety net
        }

        // --- Pruning Heuristics ---

        // 1. Isolated Single Cell Pruning
        // If the smallest remaining shape is > 1, but we have an isolated single empty cell, fail.
        let min_shape_size = self.ctx.reqs.last().map(|x| x.1).unwrap_or(0);

        if min_shape_size > 1 {
            let r = next_min / self.grid_width;
            let c = next_min % self.grid_width;

            let has_neighbor = (r > 0
                && !self.grid[next_min - self.grid_width])
                || (r < self.grid_height - 1
                    && !self.grid[next_min + self.grid_width])
                || (c > 0 && !self.grid[next_min - 1])
                || (c < self.grid_width - 1 && !self.grid[next_min + 1]);

            if !has_neighbor {
                return false;
            }
        }

        // 2. Connectivity Pruning
        // Trigger if free space is tight OR if we just placed a large object
        if current_empty_count.saturating_sub(needed_area) < 20 {
            // We need to pass the largest remaining shape size to the check
            // We can approximate this or calculate it.
            // Since reqs are sorted (mostly), the current one is likely the largest or close to it.
            // But to be safe, we look at the current one.
            let largest_remaining = shape_size; // Approximation: assumes sorted desc

            if !self.check_connectivity(
                needed_area,
                min_shape_size,
                next_min,
                largest_remaining,
            ) {
                return false;
            }
        }

        // --- Backtracking ---

        let shapes = &self.ctx.variations[shape_id];
        let same_as_prev =
            req_idx > 0 && self.ctx.reqs[req_idx - 1].0 == shape_id;

        // Optimization: Start scan from `next_min`.
        // We generally want to fill from top-left.
        // `last_pos` optimization is only valid if `same_as_prev`.
        let start_scan =
            (if same_as_prev { last_pos } else { 0 }).max(next_min);

        let global_max_offset = self.ctx.max_offsets[shape_id];
        let end_scan =
            grid_len.saturating_sub(global_max_offset).min(grid_len);

        for pos in start_scan..end_scan {
            if unsafe { *self.grid.get_unchecked(pos) } {
                continue;
            }

            let c = pos % self.grid_width;
            let start_v = if same_as_prev && pos == last_pos {
                last_var_idx
            } else {
                0
            };

            for (v_idx, shape) in shapes.iter().enumerate().skip(start_v) {
                // Bounds check optimization
                if c + shape.width > self.grid_width
                    || pos + shape.max_offset >= grid_len
                {
                    continue;
                }

                // Check collision
                let mut can_place = true;
                for &o in shape.offsets.as_ref() {
                    // Safe to use unchecked because of bounds check above
                    if unsafe { *self.grid.get_unchecked(pos + o) } {
                        can_place = false;
                        break;
                    }
                }

                if can_place {
                    // Place
                    for &o in shape.offsets.as_ref() {
                        unsafe {
                            // BitVec specific unsafe set
                            self.grid.set_unchecked(pos + o, true);
                        }
                    }

                    // Recurse
                    if self.solve_recursive(
                        req_idx + 1,
                        pos,
                        v_idx,
                        next_min, // Pass the known minimum we started with
                        current_empty_count - shape_size,
                    ) {
                        return true;
                    }

                    // Unplace
                    for &o in shape.offsets.as_ref() {
                        unsafe {
                            // BitVec specific unsafe set
                            self.grid.set_unchecked(pos + o, false);
                        }
                    }
                }
            }
        }
        false
    }
}

pub fn parse_input(
    input: &str,
) -> (ShapeVariations, Vec<(usize, usize, Vec<usize>)>) {
    let mut shape_variations = Vec::new();
    let mut regions = Vec::new();

    for block in input.split("\n\n") {
        let mut lines =
            block.lines().filter(|l| !l.trim().is_empty()).peekable();
        let header = match lines.peek() {
            Some(&h) => h,
            None => continue,
        };

        if header.contains('x')
            && header.contains(':')
            && !header.contains('#')
        {
            for line in lines {
                let mut parts = line.split(':');
                let dim_part = parts.next().unwrap_or("");
                let counts_part = parts.next().unwrap_or("");

                let dim: Vec<usize> = dim_part
                    .split('x')
                    .filter_map(|s| s.parse().ok())
                    .collect();
                let counts: Vec<usize> = counts_part
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();

                if dim.len() == 2 {
                    regions.push((dim[0], dim[1], counts));
                }
            }
        } else {
            let _ = lines.next();
            let grid: Vec<Vec<bool>> = lines
                .map(|l| l.chars().map(|c| c == '#').collect())
                .collect();
            if !grid.is_empty() {
                let id = shape_variations.len();
                shape_variations
                    .push(get_all_variations(&Shape::new(grid, id)));
            }
        }
    }
    (shape_variations, regions)
}

pub fn part_one(input: &str) -> i64 {
    let (variations, regions) = parse_input(input);

    // NOTE: To parallelize this, simply add `rayon` to Cargo.toml and use:
    // use rayon::prelude::*;
    // regions.par_iter().map(|(w, h, counts)| { ... }).sum()

    regions
        .iter()
        .map(|(w, h, counts)| {
            let mut requirements = Vec::new();
            for (s_id, &count) in counts.iter().enumerate() {
                if let Some(vars) = variations.get(s_id) {
                    let size = vars.first().map_or(0, |s| s.cells.len());
                    let var_count = vars.len();
                    // Heuristic: Prefer large shapes with few variations
                    let constraint_score = size * (9 - var_count);
                    for _ in 0..count {
                        requirements.push((s_id, size, constraint_score));
                    }
                }
            }

            requirements.sort_by(|a, b| {
                b.2.cmp(&a.2)
                    .then_with(|| b.1.cmp(&a.1))
                    .then_with(|| a.0.cmp(&b.0))
            });

            let solver_reqs: Vec<(usize, usize)> = requirements
                .into_iter()
                .map(|(id, size, _)| (id, size))
                .collect();

            let baked_variations: Vec<Vec<BakedShape>> = variations
                .iter()
                .map(|vars| vars.iter().map(|s| s.bake(*w)).collect())
                .collect();

            let mut solver =
                TilingSolver::new(*w, *h, &solver_reqs, &baked_variations);
            if solver.solve(w * h) {
                1
            } else {
                0
            }
        })
        .sum()
}

pub fn part_two(_input: &str) -> i64 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(12, 1);
        assert_eq!(part_one(&input1), 2);
    }
}
