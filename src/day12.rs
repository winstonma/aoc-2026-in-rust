use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Shape {
    cells: Vec<(usize, usize)>,
    width: usize,
    height: usize,
    id: usize,
}

// A shape "baked" for a specific grid width, using linear indices
#[derive(Debug, Clone)]
struct BakedShape {
    offsets: Vec<usize>, // Linear offsets: (r*w + c)
    #[allow(dead_code)]
    width: usize,
    #[allow(dead_code)]
    height: usize,
    #[allow(dead_code)]
    id: usize,
    #[allow(dead_code)]
    size: usize,         // Number of filled cells
}

impl Shape {
    fn new(rows: Vec<Vec<bool>>, id: usize) -> Self {
        let height = rows.len();
        let width = if height > 0 { rows[0].len() } else { 0 };
        let mut cells = Vec::new();
        for r in 0..height {
            for c in 0..width {
                if rows[r][c] { cells.push((r, c)); }
            }
        }
        let mut s = Shape { cells, width, height, id };
        s.trim()
    }

    fn rotate(&self) -> Shape {
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells {
            new_cells.push((c, self.height - 1 - r));
        }
        new_cells.sort_unstable();
        let mut s = Shape { cells: new_cells, width: self.height, height: self.width, id: self.id };
        s.trim()
    }

    fn flip(&self) -> Shape {
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells {
            new_cells.push((r, self.width - 1 - c));
        }
        new_cells.sort_unstable();
        let mut s = Shape { cells: new_cells, width: self.width, height: self.height, id: self.id };
        s.trim()
    }

    fn trim(&mut self) -> Shape {
        if self.cells.is_empty() { return self.clone(); }
        let min_r = self.cells.iter().map(|c| c.0).min().unwrap();
        let min_c = self.cells.iter().map(|c| c.1).min().unwrap();
        let mut new_cells = Vec::new();
        for &(r, c) in &self.cells { new_cells.push((r - min_r, c - min_c)); }
        new_cells.sort_unstable();
        let max_r = new_cells.iter().map(|c| c.0).max().unwrap();
        let max_c = new_cells.iter().map(|c| c.1).max().unwrap();
        Shape { cells: new_cells, width: max_c + 1, height: max_r + 1, id: self.id }
    }

    // Convert (r,c) shape to linear offsets for a specific grid width
    fn bake(&self, grid_width: usize) -> BakedShape {
        let offsets = self.cells.iter()
            .map(|&(r, c)| r * grid_width + c)
            .collect();
        BakedShape {
            offsets,
            width: self.width,
            height: self.height,
            id: self.id,
            size: self.cells.len(),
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
// Only runs when strictly necessary
fn can_fit_remaining(
    grid: &Vec<bool>,
    grid_width: usize,
    grid_height: usize,
    needed_area: usize,
    min_shape_size: usize,
    start_search: usize,
) -> bool {
    let mut visited = vec![false; grid.len()];

    // Optimization: Don't initialize full visited array logic, just track locally
    // Actually, simple visited array is fine, but we only scan from start_search

    let mut potentially_usable_area = 0;
    let size = grid.len();

    for i in start_search..size {
        if !grid[i] && !visited[i] {
            let mut region_size = 0;
            let mut queue = VecDeque::new();
            queue.push_back(i);
            visited[i] = true;

            while let Some(curr) = queue.pop_front() {
                region_size += 1;
                let r = curr / grid_width;
                let c = curr % grid_width;

                // Inline neighbors for speed
                if r > 0 {
                    let next = curr - grid_width;
                    if !grid[next] && !visited[next] { visited[next] = true; queue.push_back(next); }
                }
                if r < grid_height - 1 {
                    let next = curr + grid_width;
                    if !grid[next] && !visited[next] { visited[next] = true; queue.push_back(next); }
                }
                if c > 0 {
                    let next = curr - 1;
                    if !grid[next] && !visited[next] { visited[next] = true; queue.push_back(next); }
                }
                if c < grid_width - 1 {
                    let next = curr + 1;
                    if !grid[next] && !visited[next] { visited[next] = true; queue.push_back(next); }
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
    grid: &mut Vec<bool>,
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
    // Instead of counting false in grid, we use the tracker
    let needed_area: usize = reqs[req_idx..].iter().map(|(_, size)| size).sum();
    if current_empty_count < needed_area {
        return false;
    }

    // --- Optimization 2: Conditional Connectivity Pruning ---
    // Only run expensive BFS if the "slack" (waste allowed) is small.
    // Heuristic: If we have < 15 extra empty cells, check for dead-end islands.
    // If we have tons of space, it's faster to just try fitting pieces.
    if current_empty_count - needed_area < 16 {
        let min_shape_size = reqs.last().map(|x| x.1).unwrap_or(0);
        if !can_fit_remaining(grid, grid_width, grid_height, needed_area, min_shape_size, min_free_idx) {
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
        if grid[pos] { continue; }

        let c = pos % grid_width; // Need 'c' for boundary check

        let start_v = if same_as_prev && pos == start_pos_constraint { last_var_idx } else { 0 };

        for (v_idx, shape) in shapes.iter().enumerate().skip(start_v) {
            // 1. Boundary Check (Pre-check logic)
            // If shape width goes off the right edge, skip
            if c + shape.width > grid_width { continue; }
            // If shape height goes off bottom, skip (linear check handles this implicitly but safety first)
            if pos + shape.offsets.last().unwrap_or(&0) >= grid_len { continue; }

            // 2. Collision Check (Linearized)
            let mut fits = true;
            for &offset in &shape.offsets {
                if grid[pos + offset] {
                    fits = false;
                    break;
                }
            }

            if fits {
                // 3. Place
                for &offset in &shape.offsets {
                    grid[pos + offset] = true;
                }

                // Update min_free_idx
                let mut next_min = min_free_idx;
                while next_min < grid_len && grid[next_min] {
                    next_min += 1;
                }

                // 4. Recurse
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
                    current_empty_count - shape_size // Update tracker
                ) {
                    return true;
                }

                // 5. Backtrack
                for &offset in &shape.offsets {
                    grid[pos + offset] = false;
                }
            }
        }
    }

    false
}

fn parse_input(input: &str) -> (Vec<Vec<Shape>>, Vec<(usize, usize, Vec<usize>)>) {
    let parts: Vec<&str> = input.split("\n\n").collect();
    let mut shapes_raw = Vec::new();
    let mut regions_raw = "";

    for p in parts {
         let first_line = p.lines().next().unwrap_or("");
         if first_line.contains("x") && first_line.contains(":") && !first_line.contains("#") {
             regions_raw = p;
         } else {
             shapes_raw.push(p);
         }
    }

    let mut shape_variations = Vec::new();
    for s_str in shapes_raw {
        let lines: Vec<&str> = s_str.lines().collect();
        if lines.len() < 2 { continue; }
        let mut grid = Vec::new();
        for line in lines.iter().skip(1) {
             if line.trim().is_empty() { continue; }
             let row: Vec<bool> = line.chars().map(|c| c == '#').collect();
             grid.push(row);
        }
        if grid.is_empty() { continue; }
        let id = shape_variations.len();
        let base = Shape::new(grid, id);
        let vars = get_all_variations(&base);
        shape_variations.push(vars);
    }

    let mut regions = Vec::new();
    for line in regions_raw.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 2 { continue; }
        let dim_parts: Vec<&str> = parts[0].split('x').collect();
        let width = dim_parts[0].parse().unwrap();
        let height = dim_parts[1].parse().unwrap();
        let count_parts: Vec<&str> = parts[1].split_whitespace().collect();
        let mut counts = Vec::new();
        for c in count_parts { counts.push(c.parse().unwrap()); }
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
                let size = variations[s_id].first().map(|s| s.cells.len()).unwrap_or(0);
                for _ in 0..count {
                    requirements.push((s_id, size));
                }
            }
        }
        // Critical Heuristic: Sort largest shapes first
        requirements.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        // Pre-bake shapes for THIS grid width
        // This converts (r,c) logic to purely linear offsets for speed
        let baked_variations: Vec<Vec<BakedShape>> = variations.iter()
            .map(|vars| vars.iter().map(|s| s.bake(w)).collect())
            .collect();

        let mut grid = vec![false; w * h];
        let total_cells = w * h;

        if solve(w, h, &mut grid, &requirements, 0, &baked_variations, 0, 0, 0, total_cells) {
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