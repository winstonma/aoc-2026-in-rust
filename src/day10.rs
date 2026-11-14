use bitvec::prelude::*;
use std::ops::BitXorAssign;

/// Unified machine configuration
#[derive(Debug, Clone)]
pub struct MachineConfig {
    pub target: Vec<f64>,
    pub button_effects: Vec<Vec<usize>>,
}

/// A cache-friendly flattened matrix structure (Used for float-based Part Two)
#[derive(Debug, Clone)]
struct Matrix<T> {
    data: Vec<T>,
    cols: usize,
}

impl<T: Copy + Default> Matrix<T> {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![T::default(); rows * cols],
            cols,
        }
    }

    #[inline(always)]
    fn get(&self, row: usize, col: usize) -> T {
        self.data[row * self.cols + col]
    }

    #[inline(always)]
    fn get_mut(&mut self, row: usize, col: usize) -> &mut T {
        &mut self.data[row * self.cols + col]
    }

    fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 {
            return;
        }
        let start1 = r1 * self.cols;
        let start2 = r2 * self.cols;
        if start1 < start2 {
            let (first, second) = self.data.split_at_mut(start2);
            first[start1..start1 + self.cols]
                .swap_with_slice(&mut second[0..self.cols]);
        } else {
            let (first, second) = self.data.split_at_mut(start1);
            first[0..self.cols]
                .swap_with_slice(&mut second[start2..start2 + self.cols]);
        }
    }
}

/// Specialized matrix for Part One using bitvec for memory efficiency and fast XOR operations.
struct BitMatrix {
    data: BitVec,
    cols: usize,
}

impl BitMatrix {
    fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: bitvec![0; rows * cols],
            cols,
        }
    }

    #[inline(always)]
    fn get(&self, row: usize, col: usize) -> bool {
        self.data[row * self.cols + col]
    }

    #[inline(always)]
    fn set(&mut self, row: usize, col: usize, val: bool) {
        self.data.set(row * self.cols + col, val);
    }

    fn row_slice_mut(&mut self, row: usize) -> &mut BitSlice {
        let start = row * self.cols;
        &mut self.data[start..start + self.cols]
    }

    fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 {
            return;
        }
        let start1 = r1 * self.cols;
        let start2 = r2 * self.cols;
        let slice = self.data.as_mut_bitslice();
        for c in 0..self.cols {
            let idx1 = start1 + c;
            let idx2 = start2 + c;
            let val1 = slice[idx1];
            let val2 = slice[idx2];
            slice.set(idx1, val2);
            slice.set(idx2, val1);
        }
    }
}

mod parser {
    pub fn parse_button_effects(line: &str) -> Option<Vec<Vec<usize>>> {
        let mut buttons = Vec::with_capacity(8);
        let mut search_start = 0;
        while let Some(start) = line[search_start..].find('(') {
            let actual_start = search_start + start;
            let end = line[actual_start..].find(')')? + actual_start;
            let button_str = &line[actual_start + 1..end];
            let indices = if button_str.is_empty() {
                Vec::new()
            } else {
                button_str
                    .split(',')
                    .map(|s| s.trim().parse::<usize>().unwrap_or(0))
                    .collect()
            };
            buttons.push(indices);
            search_start = end + 1;
        }
        Some(buttons)
    }

    pub fn parse_joltage_requirements(line: &str) -> Option<Vec<i64>> {
        let start_brace = line.find('{')?;
        let end_brace = line.find('}')?;
        let joltage_str = &line[start_brace + 1..end_brace];
        Some(
            joltage_str
                .split(',')
                .map(|s| s.trim().parse::<i64>().unwrap_or(0))
                .collect(),
        )
    }
}

fn parse_machine_part_one(line: &str) -> Option<MachineConfig> {
    let target_lights = line
        .find('[')
        .and_then(|start| line.find(']').map(|end| (start, end)))
        .map(|(start, end)| {
            line[start + 1..end]
                .chars()
                .map(|c| if c == '#' { 1.0 } else { 0.0 })
                .collect::<Vec<f64>>()
        })?;
    Some(MachineConfig {
        target: target_lights,
        button_effects: parser::parse_button_effects(line)?,
    })
}

fn solve_machine_part_one_optimized(machine: &MachineConfig) -> i64 {
    let num_rows = machine.target.len();
    let num_vars = machine.button_effects.len();
    let cols = num_vars + 1;
    let mut mat = BitMatrix::new(num_rows, cols);
    for r in 0..num_rows {
        mat.set(r, num_vars, machine.target[r].round() as u8 != 0);
        for (c, affected_indices) in machine.button_effects.iter().enumerate()
        {
            if affected_indices.contains(&r) {
                mat.set(r, c, true);
            }
        }
    }
    let mut pivot_row = 0;
    let mut pivot_cols = vec![false; num_vars];
    let mut pivot_map = vec![usize::MAX; num_vars];
    for c in 0..num_vars {
        if pivot_row >= num_rows {
            break;
        }
        let mut pivot_found = None;
        for r in pivot_row..num_rows {
            if mat.get(r, c) {
                pivot_found = Some(r);
                break;
            }
        }
        if let Some(r) = pivot_found {
            mat.swap_rows(pivot_row, r);
            for i in 0..num_rows {
                if i != pivot_row && mat.get(i, c) {
                    let mut pivot_data = Vec::with_capacity(cols - c);
                    for col in c..cols {
                        pivot_data.push(mat.get(pivot_row, col));
                    }
                    let i_row_mut = mat.row_slice_mut(i);
                    for (idx, &pivot_val) in pivot_data.iter().enumerate() {
                        if pivot_val {
                            let col_idx = c + idx;
                            let current_val = i_row_mut[col_idx];
                            i_row_mut.set(col_idx, current_val ^ true);
                        }
                    }
                }
            }
            pivot_cols[c] = true;
            pivot_map[c] = pivot_row;
            pivot_row += 1;
        }
    }
    for r in pivot_row..num_rows {
        if mat.get(r, num_vars) {
            return 0;
        }
    }
    let free_vars: Vec<usize> =
        (0..num_vars).filter(|&c| !pivot_cols[c]).collect();
    let mut particular_sol = bitvec![0; num_vars];
    for c in 0..num_vars {
        if pivot_cols[c] {
            let r = pivot_map[c];
            particular_sol.set(c, mat.get(r, num_vars));
        }
    }
    let mut null_basis = Vec::with_capacity(free_vars.len());
    for &f in &free_vars {
        let mut v = bitvec![0; num_vars];
        v.set(f, true);
        for p_col in 0..num_vars {
            if pivot_cols[p_col] {
                let r = pivot_map[p_col];
                if mat.get(r, f) {
                    v.set(p_col, true);
                }
            }
        }
        null_basis.push(v);
    }
    let num_free = free_vars.len();
    let mut min_presses = i64::MAX;
    let limit = 1u64.checked_shl(num_free as u32).unwrap_or(0) as usize;
    let mut candidate = particular_sol.clone();
    for i in 0..limit {
        candidate.copy_from_bitslice(&particular_sol);
        for (j, basis) in null_basis.iter().enumerate() {
            if (i >> j) & 1 == 1 {
                candidate.bitxor_assign(basis);
            }
        }
        let weight = candidate.count_ones() as i64;
        if weight < min_presses {
            min_presses = weight;
        }
    }
    if min_presses == i64::MAX {
        0
    } else {
        min_presses
    }
}

pub fn part_one(input: &str) -> i64 {
    input
        .lines()
        .filter_map(parse_machine_part_one)
        .map(|machine| solve_machine_part_one_optimized(&machine))
        .sum()
}

// -----------------------------------------------------------------------------
// PART TWO: Optimized with grouped search state
// -----------------------------------------------------------------------------

fn parse_machine_part_two(line: &str) -> Option<MachineConfig> {
    let target_requirements = parser::parse_joltage_requirements(line)?
        .iter()
        .map(|&x| x as f64)
        .collect();
    let button_effects = parser::parse_button_effects(line)?;
    Some(MachineConfig {
        target: target_requirements,
        button_effects,
    })
}

struct SolutionPart2 {
    matrix: Matrix<f64>,
    free_cols: Vec<usize>,
}

/// State container to reduce function argument count
struct SearchState<'a> {
    costs: &'a [f64],
    min_remaining_costs: &'a [f64],
    deps: &'a [Vec<(usize, f64)>],
    max_recovery: &'a Matrix<f64>,
    min_total: &'a mut Option<i64>,
    base_cost: f64,
    limits: &'a [i64],
}

fn solve_machine_part_two_optimized(machine: &MachineConfig) -> i64 {
    let num_eq = machine.target.len();
    let num_vars = machine.button_effects.len();
    let mut mat = Matrix::new(num_eq, num_vars + 1);
    for i in 0..num_eq {
        *mat.get_mut(i, num_vars) = machine.target[i];
        for (j, affected) in machine.button_effects.iter().enumerate() {
            if affected.contains(&i) {
                *mat.get_mut(i, j) = 1.0;
            }
        }
    }
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();
    let mut free_cols = Vec::new();
    for col in 0..num_vars {
        if pivot_row >= num_eq {
            free_cols.push(col);
            continue;
        }
        let mut max_val = 0.0f64;
        let mut max_idx = pivot_row;
        for r in pivot_row..num_eq {
            let val = mat.get(r, col).abs();
            if val > max_val {
                max_val = val;
                max_idx = r;
            }
        }
        if max_val < 1e-9 {
            free_cols.push(col);
            continue;
        }
        mat.swap_rows(pivot_row, max_idx);
        pivot_cols.push(col);
        let pivot_val = mat.get(pivot_row, col);
        let row_start = pivot_row * mat.cols;
        for c in col..mat.cols {
            mat.data[row_start + c] /= pivot_val;
        }
        for r in 0..num_eq {
            if r != pivot_row {
                let factor = mat.get(r, col);
                if factor.abs() > 1e-9 {
                    let r_start = r * mat.cols;
                    for c in col..mat.cols {
                        mat.data[r_start + c] -=
                            factor * mat.data[row_start + c];
                    }
                }
            }
        }
        pivot_row += 1;
    }
    for r in 0..num_eq {
        let mut all_zero = true;
        let r_start = r * mat.cols;
        for c in 0..num_vars {
            if mat.data[r_start + c].abs() > 1e-9 {
                all_zero = false;
                break;
            }
        }
        if all_zero && mat.data[r_start + num_vars].abs() > 1e-4 {
            return 0;
        }
    }
    let sol = SolutionPart2 {
        matrix: mat,
        free_cols,
    };
    let mut free_var_costs = Vec::with_capacity(sol.free_cols.len());
    let mut free_var_deps = Vec::with_capacity(sol.free_cols.len());
    let mut base_cost = 0.0;

    // Compute base cost from pivot rows
    // After Gaussian elimination, pivot at index i is in row i
    for row in 0..pivot_cols.len() {
        base_cost += sol.matrix.get(row, num_vars);
    }

    // Compute upper bounds for each free variable
    // A button can't be pressed more times than the smallest target among the counters it touches
    let upper_bounds: Vec<i64> = sol
        .free_cols
        .iter()
        .map(|&f_col| {
            machine.button_effects[f_col]
                .iter()
                .map(|&counter_idx| machine.target[counter_idx] as i64)
                .min()
                .unwrap_or(0)
                .max(0)
        })
        .collect();

    for &f_col in &sol.free_cols {
        let mut cost_impact = 1.0;
        let mut deps = Vec::new();
        for row in 0..pivot_cols.len() {
            let coeff = sol.matrix.get(row, f_col);
            if coeff.abs() > 1e-9 {
                cost_impact -= coeff;
                deps.push((row, coeff));
            }
        }
        free_var_costs.push(cost_impact);
        free_var_deps.push(deps);
    }
    let mut min_remaining_costs = vec![0.0; free_var_costs.len() + 1];
    for i in (0..free_var_costs.len()).rev() {
        let limit = upper_bounds[i] as f64;
        min_remaining_costs[i] =
            min_remaining_costs[i + 1] + free_var_costs[i].min(0.0) * limit;
    }

    let num_free = sol.free_cols.len();
    let num_pivots = pivot_cols.len();
    let mut max_recovery = Matrix::new(num_free + 1, num_pivots);
    for i in (0..num_free).rev() {
        let limit = upper_bounds[i] as f64;
        for row in 0..num_pivots {
            let mut gain = max_recovery.get(i + 1, row);
            for &(dep_row, coeff) in &free_var_deps[i] {
                if dep_row == row && coeff < -1e-9 {
                    gain += -coeff * limit;
                }
            }
            *max_recovery.get_mut(i, row) = gain;
        }
    }
    let mut current_pivots: Vec<f64> = (0..pivot_cols.len())
        .map(|idx| sol.matrix.get(idx, num_vars))
        .collect();
    let mut min_total = None;

    let mut state = SearchState {
        costs: &free_var_costs,
        min_remaining_costs: &min_remaining_costs,
        deps: &free_var_deps,
        max_recovery: &max_recovery,
        min_total: &mut min_total,
        base_cost,
        limits: &upper_bounds,
    };

    search_recursive_opt(0, 0.0, &mut current_pivots, &mut state);
    min_total.unwrap_or(0)
}

fn search_recursive_opt(
    free_idx: usize,
    current_free_cost: f64,
    current_pivots: &mut Vec<f64>,
    state: &mut SearchState,
) {
    let num_free = state.costs.len();
    if free_idx == num_free {
        for &val in current_pivots.iter() {
            if val < -1e-4 || (val - val.round()).abs() > 1e-4 {
                return;
            }
        }
        let total = (state.base_cost + current_free_cost).round() as i64;
        if state.min_total.is_none() || total < state.min_total.unwrap() {
            *state.min_total = Some(total);
        }
        return;
    }

    if let Some(best) = *state.min_total {
        if state.base_cost
            + current_free_cost
            + state.min_remaining_costs[free_idx]
            >= (best as f64) - 1e-4
        {
            return;
        }
    }

    let cost_at_idx = state.costs[free_idx];
    let cost_is_neg = cost_at_idx < 0.0;
    let limit = state.limits[free_idx];

    if cost_is_neg {
        for val in (0..=limit).rev() {
            process_step(
                val,
                free_idx,
                current_free_cost,
                current_pivots,
                state,
            );
        }
    } else {
        for val in 0..=limit {
            process_step(
                val,
                free_idx,
                current_free_cost,
                current_pivots,
                state,
            );
            if cost_at_idx > 1e-9 {
                if let Some(best) = *state.min_total {
                    // Later free variables may still reduce the total, so the
                    // bound must include their best case
                    if state.base_cost
                        + current_free_cost
                        + (cost_at_idx * val as f64)
                        + state.min_remaining_costs[free_idx + 1]
                        >= (best as f64)
                    {
                        break;
                    }
                }
            }
        }
    }
}

#[inline(always)]
fn process_step(
    val: i64,
    free_idx: usize,
    current_free_cost: f64,
    current_pivots: &mut Vec<f64>,
    state: &mut SearchState,
) {
    let val_f = val as f64;
    let cost_delta = state.costs[free_idx] * val_f;

    for &(row, coeff) in &state.deps[free_idx] {
        current_pivots[row] -= coeff * val_f;
    }

    let mut feasible = true;
    for (r, &p_val) in current_pivots.iter().enumerate() {
        if p_val < -1e-4
            && p_val + state.max_recovery.get(free_idx + 1, r) < -1e-4
        {
            feasible = false;
            break;
        }
    }

    if feasible {
        search_recursive_opt(
            free_idx + 1,
            current_free_cost + cost_delta,
            current_pivots,
            state,
        );
    }

    for &(row, coeff) in &state.deps[free_idx] {
        current_pivots[row] += coeff * val_f;
    }
}

pub fn part_two(input: &str) -> i64 {
    input
        .lines()
        .filter_map(parse_machine_part_two)
        .map(|machine| solve_machine_part_two_optimized(&machine))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(10, 1);
        assert_eq!(part_one(&input1), 7);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(10, 2);
        assert_eq!(part_two(&input2), 33);
    }

    #[test]
    fn free_button_exceeds_old_limit() {
        // x0 + x2 = 300, x1 + x2 = 250 with x2 free; optimum is x2 = 250 (300 presses).
        // The old cap of 200 gives x2 = 200, which costs 350.
        assert_eq!(part_two("Button A: (0) Button B: (1) Button C: (0,1) Target: {300,250}"), 300);
    }

    fn brute_force(m: &MachineConfig) -> i64 {
        let n = m.button_effects.len();
        let bounds: Vec<i64> = m
            .button_effects
            .iter()
            .map(|e| e.iter().map(|&r| m.target[r] as i64).min().unwrap_or(0))
            .collect();
        let mut presses = vec![0i64; n];
        let mut best: Option<i64> = None;
        loop {
            let mut counters = vec![0i64; m.target.len()];
            for (b, &p) in presses.iter().enumerate() {
                for &r in &m.button_effects[b] {
                    counters[r] += p;
                }
            }
            if counters.iter().zip(&m.target).all(|(&c, &t)| c == t as i64) {
                let cost: i64 = presses.iter().sum();
                best = Some(best.map_or(cost, |b| b.min(cost)));
            }
            let mut i = 0;
            while i < n {
                if presses[i] < bounds[i] {
                    presses[i] += 1;
                    break;
                }
                presses[i] = 0;
                i += 1;
            }
            if i == n {
                break;
            }
        }
        best.unwrap_or(0)
    }

    #[test]
    fn matches_brute_force_on_random_machines() {
        let mut seed = 12345u64;
        let mut next = |m: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % m
        };
        for _ in 0..300 {
            let counters = 2 + next(3) as usize;
            let buttons = 2 + next(4) as usize;
            let mut effects = Vec::new();
            for _ in 0..buttons {
                let mut e = Vec::new();
                for c in 0..counters {
                    if next(2) == 1 {
                        e.push(c);
                    }
                }
                effects.push(e);
            }
            let target = (0..counters).map(|_| next(7) as f64).collect();
            let m = MachineConfig {
                target,
                button_effects: effects,
            };
            assert_eq!(
                solve_machine_part_two_optimized(&m),
                brute_force(&m),
                "{m:?}"
            );
        }
    }
}
