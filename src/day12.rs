use bitvec::prelude::*;
use itertools::Itertools;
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
    connected: bool,
}

#[derive(Debug, Clone)]
pub struct BakedShape {
    offsets: Box<[usize]>,
    width: usize,
    max_offset: usize,
    connected: bool,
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

        let mut visited = vec![false; cells.len()];
        let mut pending = Vec::new();
        if !cells.is_empty() {
            visited[0] = true;
            pending.push(0);
        }
        while let Some(idx) = pending.pop() {
            let (r, c) = cells[idx];
            for (i, &(next_r, next_c)) in cells.iter().enumerate() {
                if !visited[i] && r.abs_diff(next_r) + c.abs_diff(next_c) == 1
                {
                    visited[i] = true;
                    pending.push(i);
                }
            }
        }
        let connected = visited.into_iter().all(|seen| seen);

        let mut s = Shape {
            cells,
            width,
            height,
            id,
            connected,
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
            connected: self.connected,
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
            connected: self.connected,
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
            connected: self.connected,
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
            connected: self.connected,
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
    min_sizes: Box<[usize]>,
    connected: Box<[bool]>,
    max_first_offsets: Box<[usize]>,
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
        let mut min_sizes = vec![usize::MAX; reqs.len() + 1];
        let mut connected = vec![true; reqs.len() + 1];

        for i in (0..reqs.len()).rev() {
            let (id, piece_size) = reqs[i];
            needed_areas[i] = needed_areas[i + 1] + piece_size;
            min_sizes[i] = min_sizes[i + 1].min(piece_size);
            connected[i] = connected[i + 1]
                && variations[id].iter().all(|shape| shape.connected);
        }

        let max_first_offsets = variations
            .iter()
            .map(|vars| {
                vars.iter()
                    .filter_map(|shape| shape.offsets.first().copied())
                    .max()
                    .unwrap_or(0)
            })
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
                min_sizes: min_sizes.into_boxed_slice(),
                connected: connected.into_boxed_slice(),
                max_first_offsets: max_first_offsets.into_boxed_slice(),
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
        // Increment generation to implicitly "clear" visited.
        self.visited_gen = self.visited_gen.wrapping_add(1);
        if self.visited_gen == 0 {
            self.visited.fill(0);
            self.visited_gen = 1;
        }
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
        mut current_empty_count: usize,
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

        let mut next_min = min_free_idx;
        let min_shape_size = self.ctx.min_sizes[req_idx];
        loop {
            while next_min < grid_len
                && unsafe { *self.grid.get_unchecked(next_min) }
            {
                next_min += 1;
            }
            if next_min == grid_len {
                return false;
            }
            if !self.ctx.connected[req_idx] || min_shape_size <= 1 {
                break;
            }
            let r = next_min / self.grid_width;
            let c = next_min % self.grid_width;
            let has_neighbor = (r > 0
                && !self.grid[next_min - self.grid_width])
                || (r < self.grid_height - 1
                    && !self.grid[next_min + self.grid_width])
                || (c > 0 && !self.grid[next_min - 1])
                || (c < self.grid_width - 1 && !self.grid[next_min + 1]);

            if has_neighbor {
                break;
            }
            if current_empty_count == needed_area {
                return false;
            }
            // A connected piece larger than one cell cannot use this cell.
            current_empty_count -= 1;
            next_min += 1;
        }

        // Connectivity pruning assumes every remaining piece is connected.
        if self.ctx.connected[req_idx]
            && current_empty_count.saturating_sub(needed_area) < 20
        {
            if !self.check_connectivity(
                needed_area,
                min_shape_size,
                next_min,
                shape_size,
            ) {
                return false;
            }
        }

        // --- Backtracking ---

        let shapes = &self.ctx.variations[shape_id];
        let same_as_prev =
            req_idx > 0 && self.ctx.reqs[req_idx - 1].0 == shape_id;

        // The bounding-box origin may precede the shape's first filled cell.
        let start_scan = (if same_as_prev { last_pos } else { 0 }).max(
            next_min.saturating_sub(self.ctx.max_first_offsets[shape_id]),
        );

        for pos in start_scan..grid_len {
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

fn solve_region(
    w: usize,
    h: usize,
    counts: &[usize],
    variations: &[Vec<Shape>],
) -> bool {
    let (mut area, mut pieces, mut span) = (0, 0, 1);
    for (id, &count) in counts.iter().enumerate() {
        let Some(vars) = variations.get(id) else {
            continue;
        };
        let Some(shape) = vars.first() else {
            continue;
        };
        if count == 0 || shape.size() == 0 {
            continue;
        }
        area += count * shape.size();
        pieces += count;
        span = span.max(
            vars.iter()
                .map(|shape| shape.width.max(shape.height))
                .max()
                .unwrap_or(1),
        );
    }
    if area > w * h {
        return false;
    }
    if (w / span) * (h / span) >= pieces {
        return true;
    }

    // Uses itertools to chain the generation, sorting, and mapping of requirements
    let solver_reqs: Vec<_> = counts
        .iter()
        .enumerate()
        .flat_map(|(s_id, &count)| {
            variations.get(s_id).into_iter().flat_map(move |vars| {
                let size = vars.first().map_or(0, |s| s.cells.len());
                // Heuristic: Prefer large shapes with few variations
                let constraint_score = size * (9 - vars.len());
                std::iter::repeat_n(
                    (s_id, size, constraint_score),
                    if size == 0 { 0 } else { count },
                )
            })
        })
        .sorted_by(|a, b| {
            b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0))
        })
        .map(|(id, size, _)| (id, size))
        .collect();

    let baked_variations: Vec<Vec<BakedShape>> = variations
        .iter()
        .map(|vars| vars.iter().map(|s| s.bake(w)).collect())
        .collect();

    TilingSolver::new(w, h, &solver_reqs, &baked_variations).solve(w * h)
}

pub fn part_one(input: &str) -> i64 {
    let (variations, regions) = parse_input(input);

    regions
        .iter()
        .filter(|&&(w, h, ref counts)| {
            solve_region(w, h, counts, &variations)
        })
        .count() as i64
}

pub fn part_two(_input: &str) -> i64 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    fn shape(rows: &[&str], id: usize) -> Shape {
        Shape::new(
            rows.iter()
                .map(|row| row.chars().map(|c| c == '#').collect())
                .collect(),
            id,
        )
    }

    fn exact_search(
        w: usize,
        h: usize,
        reqs: &[usize],
        variations: &[Vec<Shape>],
        occupied: u64,
    ) -> bool {
        let Some((&id, remaining)) = reqs.split_first() else {
            return true;
        };
        for shape in &variations[id] {
            if shape.width > w || shape.height > h {
                continue;
            }
            for r in 0..=h - shape.height {
                for c in 0..=w - shape.width {
                    let mask =
                        shape.cells.iter().fold(0, |mask, &(dr, dc)| {
                            mask | (1 << ((r + dr) * w + c + dc))
                        });
                    if mask & occupied == 0
                        && exact_search(
                            w,
                            h,
                            remaining,
                            variations,
                            occupied | mask,
                        )
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn solve_with_occupied(
        w: usize,
        h: usize,
        reqs: &[(usize, usize)],
        variations: &[Vec<Shape>],
        occupied: &[usize],
    ) -> bool {
        let baked: Vec<Vec<_>> = variations
            .iter()
            .map(|vars| vars.iter().map(|shape| shape.bake(w)).collect())
            .collect();
        let mut solver = TilingSolver::new(w, h, reqs, &baked);
        for &idx in occupied {
            solver.grid.set(idx, true);
        }
        solver.solve(w * h - occupied.len())
    }

    #[test]
    fn example_part_one() {
        let input1 = read_example(12, 1);
        assert_eq!(part_one(&input1), 2);
    }

    #[test]
    fn isolated_cell_can_remain_empty() {
        let vars = vec![get_all_variations(&shape(&["##"], 0))];
        assert!(solve_with_occupied(3, 2, &[(0, 2)], &vars, &[1, 3]));
    }

    #[test]
    fn connectivity_uses_smallest_remaining_piece() {
        let vars = vec![
            get_all_variations(&shape(&["##"], 0)),
            get_all_variations(&shape(&["#"], 1)),
        ];
        assert!(solve_with_occupied(
            7,
            1,
            &[(0, 2), (1, 1), (0, 2)],
            &vars,
            &[2, 5],
        ));
    }

    #[test]
    fn placement_handles_variation_bounds_and_empty_corners() {
        let domino = vec![get_all_variations(&shape(&["##"], 0))];
        assert!(solve_with_occupied(3, 1, &[(0, 2)], &domino, &[]));

        let corner = vec![vec![shape(&[".#", "##"], 0)]];
        assert!(solve_with_occupied(2, 2, &[(0, 3)], &corner, &[0]));
        assert!(solve_with_occupied(
            4,
            2,
            &[(0, 3)],
            &corner,
            &[0, 1, 2, 4, 5],
        ));
    }

    #[test]
    fn disconnected_pieces_do_not_use_connectivity_pruning() {
        let vars = vec![vec![shape(&["#.", ".#"], 0)]];
        assert!(solve_with_occupied(2, 2, &[(0, 2)], &vars, &[1, 2]));
    }

    #[test]
    fn connectivity_generation_wrap_clears_visited() {
        let mut solver = TilingSolver::new(1, 1, &[], &[]);
        solver.visited.fill(1);
        solver.visited_gen = u32::MAX;
        assert!(solver.check_connectivity(1, 1, 0, 1));
    }

    #[test]
    fn small_regions_match_exhaustive_search() {
        let shapes = [
            shape(&["#"], 0),
            shape(&["##"], 1),
            shape(&[".#", "##"], 2),
            shape(&["##", "##"], 3),
            shape(&[".##", "##."], 4),
            shape(&["#.", ".#"], 5),
        ];
        let variations: Vec<_> =
            shapes.iter().map(get_all_variations).collect();
        for w in 1..=4 {
            for h in 1..=3 {
                for a in 0..shapes.len() {
                    for b in a + 1..shapes.len() {
                        for na in 0..=2 {
                            for nb in 0..=2 {
                                let mut counts = vec![0; shapes.len()];
                                counts[a] = na;
                                counts[b] = nb;
                                let ids: Vec<_> = (0..shapes.len())
                                    .flat_map(|id| {
                                        std::iter::repeat_n(id, counts[id])
                                    })
                                    .collect();
                                let reqs: Vec<_> = ids
                                    .iter()
                                    .map(|&id| (id, shapes[id].size()))
                                    .collect();
                                let expected =
                                    exact_search(w, h, &ids, &variations, 0);
                                assert_eq!(
                                    solve_region(w, h, &counts, &variations),
                                    expected,
                                    "{w}x{h}, counts {counts:?}"
                                );
                                assert_eq!(
                                    solve_with_occupied(
                                        w,
                                        h,
                                        &reqs,
                                        &variations,
                                        &[],
                                    ),
                                    expected,
                                    "solver: {w}x{h}, counts {counts:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn occupied_regions_with_three_pieces_match_exhaustive_search() {
        let shapes = [
            shape(&[".#", "##"], 0),
            shape(&["##"], 1),
            shape(&["##", "##"], 2),
        ];
        let variations: Vec<_> =
            shapes.iter().map(get_all_variations).collect();
        for ids in [&[0, 1, 2][..], &[0, 0, 1][..]] {
            let reqs: Vec<_> =
                ids.iter().map(|&id| (id, shapes[id].size())).collect();
            for mask in 0u64..1 << 12 {
                if mask.count_ones() > 3 {
                    continue;
                }
                let occupied: Vec<_> =
                    (0..12).filter(|&idx| mask & (1 << idx) != 0).collect();
                assert_eq!(
                    solve_with_occupied(4, 3, &reqs, &variations, &occupied),
                    exact_search(4, 3, ids, &variations, mask),
                    "pieces {ids:?}, occupied {mask:012b}"
                );
            }
        }
    }
}
