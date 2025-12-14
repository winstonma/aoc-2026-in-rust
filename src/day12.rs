use bitvec::prelude::*;
use std::collections::VecDeque;

type Grid = BitVec<usize, Lsb0>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Shape {
    cells: Vec<(usize, usize)>,
    width: usize,
    height: usize,
    id: usize,
}

#[derive(Debug, Clone)]
struct BakedShape {
    offsets: Vec<usize>,
    width: usize,
}

impl Shape {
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

    fn bake(&self, grid_width: usize) -> BakedShape {
        let offsets = self
            .cells
            .iter()
            .map(|&(r, c)| r * grid_width + c)
            .collect();
        BakedShape {
            offsets,
            width: self.width,
        }
    }
}

fn get_all_variations(base: &Shape) -> Vec<Shape> {
    let mut variations = std::collections::HashSet::new();
    let mut curr = base.clone();
    for _ in 0..4 {
        variations.insert(curr.clone());
        variations.insert(curr.flip());
        curr = curr.rotate();
    }
    let mut result: Vec<Shape> = variations.into_iter().collect();
    result.sort_by(|a, b| a.cells.cmp(&b.cells));
    result
}

/// Struct to encapsulate the state of a single tiling attempt,
/// cleaning up the recursive function signature.
struct TilingSolver {
    grid_width: usize,
    grid_height: usize,
    grid: Grid,
    scratch_visited: Grid, // Reused buffer for connectivity checks
}

impl TilingSolver {
    fn new(grid_width: usize, grid_height: usize) -> Self {
        let size = grid_width * grid_height;
        TilingSolver {
            grid_width,
            grid_height,
            grid: BitVec::repeat(false, size),
            scratch_visited: BitVec::repeat(false, size),
        }
    }

    // Renamed and moved connectivity check into the solver struct
    // Reuses the `scratch_visited` buffer
    fn check_connectivity(
        &mut self,
        needed_area: usize,
        min_shape_size: usize,
        start_search: usize,
    ) -> bool {
        self.scratch_visited.fill(false);
        let grid_width = self.grid_width;
        let grid_height = self.grid_height;
        let grid = &self.grid;
        let visited = &mut self.scratch_visited;
        let size = grid.len();

        let mut potentially_usable_area = 0;

        for i in start_search..size {
            if !grid[i] && !visited[i] {
                let mut region_size = 0;
                let mut queue = VecDeque::new();
                queue.push_back(i);
                visited.set(i, true);

                while let Some(curr) = queue.pop_front() {
                    region_size += 1;
                    let r = curr / grid_width;
                    let c = curr % grid_width;

                    // FIX: Use Option to prevent calculating invalid indices (underflow)
                    // before the condition is checked.
                    let neighbors = [
                        if r > 0 { Some(curr - grid_width) } else { None }, // UP
                        if r < grid_height - 1 {
                            Some(curr + grid_width)
                        } else {
                            None
                        }, // DOWN
                        if c > 0 { Some(curr - 1) } else { None }, // LEFT
                        if c < grid_width - 1 {
                            Some(curr + 1)
                        } else {
                            None
                        }, // RIGHT
                    ];

                    for next in neighbors.into_iter().flatten() {
                        if !grid[next] && !visited[next] {
                            visited.set(next, true);
                            queue.push_back(next);
                        }
                    }
                }

                if region_size >= min_shape_size {
                    potentially_usable_area += region_size;
                }
            }
        }

        potentially_usable_area >= needed_area
    }

    // The main recursive solver logic
    #[allow(clippy::too_many_arguments)]
    fn _solve_recursive(
        &mut self,
        reqs: &[(usize, usize)],
        req_idx: usize,
        variations_map: &Vec<Vec<BakedShape>>,
        last_pos: usize,
        last_var_idx: usize,
        min_free_idx: usize,
        current_empty_count: usize,
    ) -> bool {
        if req_idx >= reqs.len() {
            return true;
        }

        let needed_area: usize =
            reqs[req_idx..].iter().map(|(_, size)| size).sum();
        if current_empty_count < needed_area {
            return false;
        }

        let (shape_id, shape_size) = reqs[req_idx];
        let grid_len = self.grid.len();
        let grid_width = self.grid_width;

        // --- Optimization: Fast Fail for Isolated Single Cells ---
        let min_shape_size = reqs.last().map(|x| x.1).unwrap_or(0);
        if min_shape_size > 1 && min_free_idx < grid_len {
            let r = min_free_idx / grid_width;
            let c = min_free_idx % grid_width;
            let mut neighbors_free = 0;

            // Accessing self.grid directly. Note: && short-circuits, so subtraction is safe here.
            if r > 0 && !self.grid[min_free_idx - grid_width] {
                neighbors_free += 1;
            }
            if r < self.grid_height - 1
                && !self.grid[min_free_idx + grid_width]
            {
                neighbors_free += 1;
            }
            if c > 0 && !self.grid[min_free_idx - 1] {
                neighbors_free += 1;
            }
            if c < grid_width - 1 && !self.grid[min_free_idx + 1] {
                neighbors_free += 1;
            }

            if neighbors_free == 0 {
                return false;
            }
        }

        // --- Connectivity Pruning ---
        if current_empty_count - needed_area < 16 {
            // This is now a clean mutable borrow of self
            if !self.check_connectivity(
                needed_area,
                min_shape_size,
                min_free_idx,
            ) {
                return false;
            }
        }

        let shapes = &variations_map[shape_id];
        let same_as_prev = req_idx > 0 && reqs[req_idx - 1].0 == shape_id;
        let start_pos_constraint = if same_as_prev { last_pos } else { 0 };
        let start_scan = start_pos_constraint.max(min_free_idx);

        for pos in start_scan..grid_len {
            // Accessing self.grid directly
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
                // 1. Boundary Check
                if c + shape.width > grid_width {
                    continue;
                }

                if let Some(&max_offset) = shape.offsets.last() {
                    if pos + max_offset >= grid_len {
                        continue;
                    }
                } else {
                    continue;
                }

                // 2. Collision Check
                let mut fits = true;
                for &offset in &shape.offsets {
                    // Accessing self.grid directly
                    if self.grid[pos + offset] {
                        fits = false;
                        break;
                    }
                }

                if fits {
                    // 3. Place
                    for &offset in &shape.offsets {
                        // Accessing self.grid directly
                        self.grid.set(pos + offset, true);
                    }

                    // Update min_free_idx
                    let next_min = if min_free_idx < grid_len {
                        // Accessing self.grid directly
                        self.grid[min_free_idx..]
                            .first_zero()
                            .map(|idx| min_free_idx + idx)
                            .unwrap_or(grid_len)
                    } else {
                        grid_len
                    };

                    // 4. Recurse
                    // This is now a clean mutable borrow of self
                    if self._solve_recursive(
                        reqs,
                        req_idx + 1,
                        variations_map,
                        pos,
                        v_idx,
                        next_min,
                        current_empty_count - shape_size,
                    ) {
                        return true;
                    }

                    // 5. Backtrack
                    for &offset in &shape.offsets {
                        // Accessing self.grid directly
                        self.grid.set(pos + offset, false);
                    }
                }
            }
        }

        false
    }
}

fn parse_input(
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

        requirements
            .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let baked_variations: Vec<Vec<BakedShape>> = variations
            .iter()
            .map(|vars| vars.iter().map(|s| s.bake(w)).collect())
            .collect();

        // Initialize the solver state for this region
        let mut solver = TilingSolver::new(w, h);
        let total_cells = w * h;

        if solver._solve_recursive(
            &requirements,
            0,
            &baked_variations,
            0,
            0,
            0,
            total_cells,
        ) {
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
