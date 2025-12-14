// Using Vec<bool> instead of BitVec for faster random access (byte addressing vs bit twiddling).
// For small grids common in tiling puzzles, the memory overhead is negligible, but CPU speedup is significant.
type Grid = Vec<bool>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shape {
    cells: Vec<(usize, usize)>,
    width: usize,
    height: usize,
    id: usize,
}

#[derive(Debug, Clone)]
pub struct BakedShape {
    offsets: Vec<usize>,
    width: usize,
    // Pre-calculate the max offset for fast bounds checking
    max_offset: usize,
}

impl Shape {
    pub fn size(&self) -> usize {
        self.cells.len()
    }

    fn new(rows: Vec<Vec<bool>>, id: usize) -> Self {
        let height = rows.len();
        let width = if height > 0 { rows[0].len() } else { 0 };
        let mut cells = Vec::new();
        for r in 0..height {
            for c in 0..width {
                if rows[r][c] {
                    cells.push((r, c));
                }
            }
        }
        let mut s = Shape {
            cells,
            width,
            height,
            id,
        };
        s.trim()
    }

    fn rotate(&self) -> Shape {
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells {
            new_cells.push((c, self.height - 1 - r));
        }
        new_cells.sort_unstable();
        let mut s = Shape {
            cells: new_cells,
            width: self.height,
            height: self.width,
            id: self.id,
        };
        s.trim()
    }

    fn flip(&self) -> Shape {
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells {
            new_cells.push((r, self.width - 1 - c));
        }
        new_cells.sort_unstable();
        let mut s = Shape {
            cells: new_cells,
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
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells {
            new_cells.push((r - min_r, c - min_c));
        }
        new_cells.sort_unstable();
        let max_r = new_cells.iter().map(|c| c.0).max().unwrap();
        let max_c = new_cells.iter().map(|c| c.1).max().unwrap();
        Shape {
            cells: new_cells,
            width: max_c + 1,
            height: max_r + 1,
            id: self.id,
        }
    }

    pub fn bake(&self, grid_width: usize) -> BakedShape {
        let offsets: Vec<usize> = self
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
    let mut variations = std::collections::HashSet::new();
    let mut curr = base.clone();
    for _ in 0..4 {
        variations.insert(curr.clone());
        variations.insert(curr.flip());
        curr = curr.rotate();
    }
    let mut result: Vec<Shape> = variations.into_iter().collect();
    // Deterministic sorting
    result.sort_by(|a, b| a.cells.cmp(&b.cells));
    result
}

/// Context struct to hold immutable data shared across recursion
struct SolverContext<'a> {
    reqs: &'a [(usize, usize)],
    variations: &'a [Vec<BakedShape>],
}

/// Solver struct encapsulating mutable state
pub struct TilingSolver<'a> {
    grid_width: usize,
    grid_height: usize,
    grid: Grid,
    visited: Vec<bool>, // Reused buffer for connectivity checks
    queue: Vec<usize>,  // Reused buffer for DFS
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
        TilingSolver {
            grid_width,
            grid_height,
            grid: vec![false; size],
            visited: vec![false; size],
            queue: Vec::with_capacity(size),
            ctx: SolverContext { reqs, variations },
        }
    }

    /// Checks if there is enough connected free space to fit the remaining requirements.
    /// Uses DFS (Stack) with reused buffers for zero allocation.
    fn check_connectivity(
        &mut self,
        needed_area: usize,
        min_shape_size: usize,
        start_search: usize,
    ) -> bool {
        // Reset buffers
        self.visited.fill(false);
        self.queue.clear();

        let grid_width = self.grid_width;
        let grid_height = self.grid_height;
        let grid = &self.grid;
        let size = grid.len();

        let mut potentially_usable_area = 0;

        for i in start_search..size {
            // Find an unvisited empty cell
            if !grid[i] && !self.visited[i] {
                let mut region_size = 0;

                // Start DFS
                self.queue.push(i);
                self.visited[i] = true;

                while let Some(curr) = self.queue.pop() {
                    region_size += 1;

                    // Neighbors logic
                    let r = curr / grid_width;
                    let c = curr % grid_width;

                    // Check Up
                    if r > 0 {
                        let next = curr - grid_width;
                        if !grid[next] && !self.visited[next] {
                            self.visited[next] = true;
                            self.queue.push(next);
                        }
                    }
                    // Check Down
                    if r < grid_height - 1 {
                        let next = curr + grid_width;
                        if !grid[next] && !self.visited[next] {
                            self.visited[next] = true;
                            self.queue.push(next);
                        }
                    }
                    // Check Left
                    if c > 0 {
                        let next = curr - 1;
                        if !grid[next] && !self.visited[next] {
                            self.visited[next] = true;
                            self.queue.push(next);
                        }
                    }
                    // Check Right
                    if c < grid_width - 1 {
                        let next = curr + 1;
                        if !grid[next] && !self.visited[next] {
                            self.visited[next] = true;
                            self.queue.push(next);
                        }
                    }
                }

                // Optimization: If we found enough area in this single region (or accumulated regions), return true
                if region_size >= min_shape_size {
                    potentially_usable_area += region_size;
                    if potentially_usable_area >= needed_area {
                        return true;
                    }
                }
            }
        }

        potentially_usable_area >= needed_area
    }

    pub fn solve(&mut self, total_cells: usize) -> bool {
        self.solve_recursive(0, 0, 0, 0, total_cells)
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

        // Calculate remaining area needed
        let needed_area: usize =
            self.ctx.reqs[req_idx..].iter().map(|(_, size)| size).sum();
        if current_empty_count < needed_area {
            return false;
        }

        let (shape_id, shape_size) = self.ctx.reqs[req_idx];
        let grid_len = self.grid.len();
        let grid_width = self.grid_width;

        // --- Pruning: Isolated Single Cells ---
        // If the smallest remaining piece is > 1, but we have an isolated single empty cell, we can't fill it.
        // We check min_free_idx because that's the first available spot.
        let min_shape_size = self.ctx.reqs.last().map(|x| x.1).unwrap_or(0);

        if min_shape_size > 1 && min_free_idx < grid_len {
            let r = min_free_idx / grid_width;
            let c = min_free_idx % grid_width;

            let has_neighbor = (r > 0
                && !self.grid[min_free_idx - grid_width])
                || (r < self.grid_height - 1
                    && !self.grid[min_free_idx + grid_width])
                || (c > 0 && !self.grid[min_free_idx - 1])
                || (c < grid_width - 1 && !self.grid[min_free_idx + 1]);

            if !has_neighbor {
                return false;
            }
        }

        // --- Pruning: Connectivity Check ---
        // Only run expensive flood fill when constraints are tight (e.g., slack < 20)
        // This is a heuristic that can be tuned.
        if current_empty_count.saturating_sub(needed_area) < 20 {
            if !self.check_connectivity(
                needed_area,
                min_shape_size,
                min_free_idx,
            ) {
                return false;
            }
        }

        // Setup search range
        let shapes = &self.ctx.variations[shape_id];
        let same_as_prev =
            req_idx > 0 && self.ctx.reqs[req_idx - 1].0 == shape_id;
        let start_pos_constraint = if same_as_prev { last_pos } else { 0 };
        let start_scan = start_pos_constraint.max(min_free_idx);

        // We can stop scanning when the shape can no longer physically fit in the remaining grid
        // finding the max offset of all variations helps prune the loop end.
        let global_max_offset =
            shapes.iter().map(|s| s.max_offset).max().unwrap_or(0);
        let max_valid_pos = if grid_len > global_max_offset {
            grid_len - global_max_offset
        } else {
            0
        };
        let end_scan = max_valid_pos.min(grid_len);

        for pos in start_scan..end_scan {
            if self.grid[pos] {
                continue;
            }

            let c = pos % grid_width;
            let start_v = if same_as_prev && pos == start_pos_constraint {
                last_var_idx
            } else {
                0
            };

            for (v_idx, shape) in shapes.iter().enumerate().skip(start_v) {
                // 1. Width boundary check
                if c + shape.width > grid_width {
                    continue;
                }

                // 2. Grid bounds check (using precalculated max_offset)
                if pos + shape.max_offset >= grid_len {
                    continue;
                }

                // 3. Collision check
                let mut fits = true;
                for &offset in &shape.offsets {
                    // Safety: bounds checked above
                    if unsafe { *self.grid.get_unchecked(pos + offset) } {
                        fits = false;
                        break;
                    }
                }

                if fits {
                    // Place shape
                    for &offset in &shape.offsets {
                        unsafe {
                            *self.grid.get_unchecked_mut(pos + offset) = true;
                        }
                    }

                    // Find next min_free_idx efficiently
                    let mut next_min = min_free_idx;
                    while next_min < grid_len && self.grid[next_min] {
                        next_min += 1;
                    }

                    // Recurse
                    if self.solve_recursive(
                        req_idx + 1,
                        pos,
                        v_idx,
                        next_min,
                        current_empty_count - shape_size,
                    ) {
                        return true;
                    }

                    // Backtrack
                    for &offset in &shape.offsets {
                        unsafe {
                            *self.grid.get_unchecked_mut(pos + offset) =
                                false;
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
) -> (Vec<Vec<Shape>>, Vec<(usize, usize, Vec<usize>)>) {
    let parts: Vec<&str> = input.split("\n\n").collect();
    let mut shapes_raw = Vec::new();
    let mut regions_raw = "";

    for p in parts {
        let first_line = p.lines().next().unwrap_or("");
        if first_line.contains("x")
            && first_line.contains(":")
            && !first_line.contains("#")
        {
            regions_raw = p;
        } else {
            shapes_raw.push(p);
        }
    }

    let mut shape_variations = Vec::new();
    for s_str in shapes_raw {
        let lines: Vec<&str> = s_str.lines().collect();
        if lines.len() < 2 {
            continue;
        }
        let mut grid = Vec::new();
        for line in lines.iter().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let row: Vec<bool> = line.chars().map(|c| c == '#').collect();
            grid.push(row);
        }
        if grid.is_empty() {
            continue;
        }
        let id = shape_variations.len();
        let base = Shape::new(grid, id);
        let vars = get_all_variations(&base);
        shape_variations.push(vars);
    }

    let mut regions = Vec::new();
    for line in regions_raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 2 {
            continue;
        }
        let dim_parts: Vec<&str> = parts[0].split('x').collect();
        let width = dim_parts[0].parse().unwrap();
        let height = dim_parts[1].parse().unwrap();
        let count_parts: Vec<&str> = parts[1].split_whitespace().collect();
        let mut counts = Vec::new();
        for c in count_parts {
            counts.push(c.parse().unwrap());
        }
        regions.push((width, height, counts));
    }
    (shape_variations, regions)
}

pub fn part_one(input: &str) -> i64 {
    let (variations, regions) = parse_input(input);
    let mut solved_count = 0;

    for (w, h, counts) in regions {
        let mut requirements = Vec::new();
        for (s_id, &count) in counts.iter().enumerate() {
            if s_id < variations.len() {
                let size = variations[s_id]
                    .first()
                    .map(|s| s.cells.len())
                    .unwrap_or(0);
                for _ in 0..count {
                    requirements.push((s_id, size));
                }
            }
        }

        // Sort largest pieces first (First-Fail Principle)
        requirements
            .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let baked_variations: Vec<Vec<BakedShape>> = variations
            .iter()
            .map(|vars| vars.iter().map(|s| s.bake(w)).collect())
            .collect();

        let mut solver =
            TilingSolver::new(w, h, &requirements, &baked_variations);
        let total_cells = w * h;

        if solver.solve(total_cells) {
            solved_count += 1;
        }
    }
    solved_count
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
