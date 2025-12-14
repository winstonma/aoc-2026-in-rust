use std::collections::{HashSet, VecDeque};
// Import bitvec essentials for the grid
use bitvec::prelude::*;

// Define the Grid type using BitVec for memory efficiency
type Grid = BitVec<usize, Lsb0>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Shape {
    cells: Vec<(usize, usize)>,
    width: usize,
    height: usize,
    id: usize,
}

// A shape "baked" for a specific grid width, using linear indices.
// Cleaned up to only contain necessary fields for optimization.
#[derive(Debug, Clone)]
struct BakedShape {
    offsets: Vec<usize>, // Linear offsets: (r*w + c) relative to the top-left cell of the shape.
    width: usize, // Only width is needed for the column boundary check (pos % w + shape.width > w).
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

    // Convert (r,c) shape to linear offsets for a specific grid width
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
    let mut variations = HashSet::new();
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

// Optimized Connectivity Check
fn can_fit_remaining(
    // Grid type changed to BitVec
    grid: &Grid,
    grid_width: usize,
    grid_height: usize,
    needed_area: usize,
    min_shape_size: usize,
    start_search: usize,
) -> bool {
    // Use BitVec for visited tracking for memory efficiency
    let mut visited: BitVec<usize, Lsb0> = bitvec![0; grid.len()];

    let mut potentially_usable_area = 0;
    let size = grid.len();

    for i in start_search..size {
        // Accessing grid[i] works on BitVec
        if !grid[i] && !visited[i] {
            let mut region_size = 0;
            let mut queue = VecDeque::new();
            queue.push_back(i);
            visited.set(i, true);

            while let Some(curr) = queue.pop_front() {
                region_size += 1;
                let r = curr / grid_width;
                let c = curr % grid_width;

                // Inline neighbors for speed
                if r > 0 {
                    let next = curr - grid_width;
                    if !grid[next] && !visited[next] {
                        visited.set(next, true);
                        queue.push_back(next);
                    }
                }
                if r < grid_height - 1 {
                    let next = curr + grid_width;
                    if !grid[next] && !visited[next] {
                        visited.set(next, true);
                        queue.push_back(next);
                    }
                }
                if c > 0 {
                    let next = curr - 1;
                    if !grid[next] && !visited[next] {
                        visited.set(next, true);
                        queue.push_back(next);
                    }
                }
                if c < grid_width - 1 {
                    let next = curr + 1;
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

fn solve(
    grid_width: usize,
    grid_height: usize,
    // Grid type changed to &mut BitVec
    grid: &mut Grid,
    reqs: &[(usize, usize)], // (shape_id, size)
    req_idx: usize,
    variations_map: &Vec<Vec<BakedShape>>,
    last_pos: usize,
    last_var_idx: usize,
    min_free_idx: usize,
    current_empty_count: usize, // Optimization: Track empty cells
) -> bool {
    // Base case
    if req_idx >= reqs.len() {
        return true;
    }

    // --- Optimization 1: O(1) Area Pruning ---
    let needed_area: usize =
        reqs[req_idx..].iter().map(|(_, size)| size).sum();
    if current_empty_count < needed_area {
        return false;
    }

    // --- Optimization 2: Conditional Connectivity Pruning ---
    // Only run expensive BFS if the "slack" (waste allowed) is small.
    if current_empty_count - needed_area < 16 {
        let min_shape_size = reqs.last().map(|x| x.1).unwrap_or(0);
        if !can_fit_remaining(
            grid,
            grid_width,
            grid_height,
            needed_area,
            min_shape_size,
            min_free_idx,
        ) {
            return false;
        }
    }

    let (shape_id, shape_size) = reqs[req_idx];
    let shapes = &variations_map[shape_id];

    // Symmetry breaking
    let same_as_prev = req_idx > 0 && reqs[req_idx - 1].0 == shape_id;
    let start_pos_constraint = if same_as_prev { last_pos } else { 0 };
    let start_scan = start_pos_constraint.max(min_free_idx);
    let grid_len = grid.len();

    for pos in start_scan..grid_len {
        // Accessing grid[pos] works on BitVec
        if grid[pos] {
            continue;
        }

        let c = pos % grid_width;

        let start_v = if same_as_prev && pos == start_pos_constraint {
            last_var_idx
        } else {
            0
        };

        for (v_idx, shape) in shapes.iter().enumerate().skip(start_v) {
            // 1. Boundary Check (using pre-baked width)
            if c + shape.width > grid_width {
                continue;
            }

            // Safety check for height/bottom boundary
            // We use the last (largest) offset in the baked list.
            if let Some(&max_offset) = shape.offsets.last() {
                if pos + max_offset >= grid_len {
                    continue;
                }
            } else {
                continue; // Should not happen for valid shapes
            }

            // 2. Collision Check (Linearized and O(Shape Area))
            let mut fits = true;
            for &offset in &shape.offsets {
                // Bounds check is implicitly handled by the outer loop and the safety check above
                if grid[pos + offset] {
                    fits = false;
                    break;
                }
            }

            if fits {
                // 3. Place (Assignment grid[index] = value works on BitVec)
                for &offset in &shape.offsets {
                    grid.set(pos + offset, true);
                }

                // Update min_free_idx using optimized bitvec search
                let next_min = if min_free_idx < grid_len {
                    // Use BitSlice::first_zero() for word-level optimized search
                    grid[min_free_idx..]
                        .first_zero()
                        .map(|idx| min_free_idx + idx)
                        .unwrap_or(grid_len)
                } else {
                    grid_len
                };

                // 4. Recurse (using the updated empty cell count)
                if solve(
                    grid_width,
                    grid_height,
                    grid,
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

                // 5. Backtrack (Assignment grid[index] = value works on BitVec)
                for &offset in &shape.offsets {
                    grid.set(pos + offset, false);
                }
            }
        }
    }

    false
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
        // Flatten requirements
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
        // Critical Heuristic: Sort largest shapes first
        requirements
            .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        // Pre-bake shapes for THIS grid width
        let baked_variations: Vec<Vec<BakedShape>> = variations
            .iter()
            .map(|vars| vars.iter().map(|s| s.bake(w)).collect())
            .collect();

        // Use BitVec::repeat(false, size) for efficient initialization
        let mut grid: Grid = BitVec::repeat(false, w * h);
        let total_cells = w * h;

        if solve(
            w,
            h,
            &mut grid,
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
