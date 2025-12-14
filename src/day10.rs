use bitvec::prelude::*;
use std::collections::HashMap;
use std::ops::BitXorAssign; // New dependency for GF(2) optimization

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
        // Split slice safely to swap regions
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

    // Fixed: Cannot borrow individual bits mutably; instead, provide index access.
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

        let slice = self.data.as_mut_bitslice(); // Use correct method

        // This manual swap is complex but necessary with the flattened BitVec slice
        for c in 0..self.cols {
            let idx1 = start1 + c;
            let idx2 = start2 + c;
            // Use get/set methods on BitSlice for safety and correctness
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

// -----------------------------------------------------------------------------
// PART ONE: GF(2) Optimization using Null Space Search (Optimized with bitvec)
// -----------------------------------------------------------------------------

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
    let num_rows = machine.target.len(); // Equations (lights)
    let num_vars = machine.button_effects.len(); // Variables (buttons)
    let cols = num_vars + 1;

    // Build BitMatrix
    let mut mat = BitMatrix::new(num_rows, cols);

    for r in 0..num_rows {
        // RHS
        mat.set(r, num_vars, machine.target[r].round() as u8 != 0);
        // LHS
        for (c, affected_indices) in machine.button_effects.iter().enumerate()
        {
            if affected_indices.contains(&r) {
                mat.set(r, c, true);
            }
        }
    }

    // Gaussian Elimination GF(2)
    let mut pivot_row = 0;
    let mut pivot_cols = vec![false; num_vars];
    let mut pivot_map = vec![usize::MAX; num_vars]; // col -> row

    for c in 0..num_vars {
        if pivot_row >= num_rows {
            break;
        }

        // Find pivot
        let mut pivot_found = None;
        for r in pivot_row..num_rows {
            if mat.get(r, c) {
                pivot_found = Some(r);
                break;
            }
        }

        if let Some(r) = pivot_found {
            mat.swap_rows(pivot_row, r);

            // Eliminate other rows using bitwise XOR assignment
            for i in 0..num_rows {
                if i != pivot_row && mat.get(i, c) {
                    // Copy the pivot row data to avoid borrowing conflicts
                    let mut pivot_data = Vec::with_capacity(cols - c);
                    for col in c..cols {
                        pivot_data.push(mat.get(pivot_row, col));
                    }

                    // Now modify the current row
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

    // Check Consistency
    for r in pivot_row..num_rows {
        if mat.get(r, num_vars) {
            // if RHS is 1
            return 0; // Inconsistent
        }
    }

    // -------------------------------------------------------------------------
    // Optimized Solution Construction: Null Space Iteration
    // -------------------------------------------------------------------------

    let free_vars: Vec<usize> =
        (0..num_vars).filter(|&c| !pivot_cols[c]).collect();

    // 1. Construct Particular Solution (BitVec)
    let mut particular_sol = bitvec![0; num_vars];
    for c in 0..num_vars {
        if pivot_cols[c] {
            let r = pivot_map[c];
            particular_sol.set(c, mat.get(r, num_vars));
        }
    }

    // 2. Construct Null Space Basis Vectors (BitVecs)
    let mut null_basis = Vec::with_capacity(free_vars.len());
    for &f in &free_vars {
        let mut v = bitvec![0; num_vars];
        v.set(f, true); // Set this free var to 1

        // Scan all pivot rows
        for p_col in 0..num_vars {
            if pivot_cols[p_col] {
                let r = pivot_map[p_col];
                // In RREF, pivot `p` row has 1 at `p` and maybe 1 at `f`.
                // If A[r][f] is 1, then v[p_col] must be 1 to make the row sum to 0.
                if mat.get(r, f) {
                    v.set(p_col, true);
                }
            }
        }
        null_basis.push(v);
    }

    // 3. Iterate all combinations of free variables
    let num_free = free_vars.len();

    let mut min_presses = i64::MAX;
    // Calculate 2^num_free safely
    let limit = 1u64.checked_shl(num_free as u32).unwrap_or(0) as usize;

    let mut candidate = particular_sol.clone(); // Clone outside the loop

    for i in 0..limit {
        candidate.copy_from_bitslice(&particular_sol); // Reset candidate to particular solution

        // XOR with basis vectors corresponding to set bits in i
        for (j, basis) in null_basis.iter().enumerate() {
            if (i >> j) & 1 == 1 {
                // Fixed: Use bitxor_assign
                candidate.bitxor_assign(basis);
            }
        }

        // Calculate weight using optimized bitvec function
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
// PART TWO: Float Optimization and Alloc Removal (No change, uses Matrix<f64>)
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
    pivot_map: HashMap<usize, usize>, // col -> row
}

fn solve_machine_part_two_optimized(machine: &MachineConfig) -> i64 {
    let num_eq = machine.target.len();
    let num_vars = machine.button_effects.len();

    // Build Matrix [A|b]
    let mut mat = Matrix::new(num_eq, num_vars + 1);

    for i in 0..num_eq {
        *mat.get_mut(i, num_vars) = machine.target[i];
        for (j, affected) in machine.button_effects.iter().enumerate() {
            if affected.contains(&i) {
                *mat.get_mut(i, j) = 1.0;
            }
        }
    }

    // 1. Gaussian Elimination RREF (Optimized)
    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();
    let mut free_cols = Vec::new();

    for col in 0..num_vars {
        if pivot_row >= num_eq {
            free_cols.push(col);
            continue;
        }

        // Find max pivot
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

        // Normalize
        let pivot_val = mat.get(pivot_row, col);
        let row_start = pivot_row * mat.cols;
        for c in col..mat.cols {
            mat.data[row_start + c] /= pivot_val;
        }

        // Eliminate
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

    // Consistency Check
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

    let pivot_map: HashMap<usize, usize> = pivot_cols
        .iter()
        .enumerate()
        .map(|(i, &c)| (c, i))
        .collect();
    let sol = SolutionPart2 {
        matrix: mat,
        free_cols,
        pivot_map,
    };

    // 2. Optimized Branch and Bound Setup
    // Flatten dependencies for cache locality
    let mut free_var_costs = Vec::with_capacity(sol.free_cols.len());
    let mut free_var_deps = Vec::with_capacity(sol.free_cols.len());

    let mut base_cost = 0.0;
    // Sum RHS of pivot rows
    for &row in sol.pivot_map.values() {
        base_cost += sol.matrix.get(row, num_vars);
    }

    for &f_col in &sol.free_cols {
        let mut cost_impact = 1.0;
        let mut deps = Vec::new();
        for (&_p_col, &row) in &sol.pivot_map {
            let coeff = sol.matrix.get(row, f_col);
            if coeff.abs() > 1e-9 {
                cost_impact -= coeff;
                deps.push((row, coeff));
            }
        }
        free_var_costs.push(cost_impact);
        free_var_deps.push(deps);
    }

    // Max Recovery Precalc
    const SEARCH_LIMIT: i64 = 200;
    let num_free = sol.free_cols.len();
    let num_pivots = num_eq;
    let mut max_recovery = Matrix::new(num_free + 1, num_pivots); // Using matrix struct for 2D array

    for i in (0..num_free).rev() {
        for row in 0..num_pivots {
            let mut gain = max_recovery.get(i + 1, row);
            for &(dep_row, coeff) in &free_var_deps[i] {
                if dep_row == row && coeff < -1e-9 {
                    gain += -coeff * (SEARCH_LIMIT as f64);
                }
            }
            *max_recovery.get_mut(i, row) = gain;
        }
    }

    let mut current_pivots: Vec<f64> =
        (0..num_eq).map(|r| sol.matrix.get(r, num_vars)).collect();
    let mut min_total = None;

    search_recursive_opt(
        0,
        0.0,
        &mut current_pivots,
        &free_var_costs,
        &free_var_deps,
        &max_recovery,
        &mut min_total,
        base_cost,
    );

    min_total.unwrap_or(0)
}

// Optimized recursive function: No Box iterator, minimized checks
fn search_recursive_opt(
    free_idx: usize,
    current_free_cost: f64,
    current_pivots: &mut Vec<f64>,
    costs: &[f64],
    deps: &[Vec<(usize, f64)>],
    max_recovery: &Matrix<f64>, // Passed as ref
    min_total: &mut Option<i64>,
    base_cost: f64,
) {
    let num_free = costs.len();

    // Base Case
    if free_idx == num_free {
        // Validate pivots are non-negative integers
        for &val in current_pivots.iter() {
            if val < -1e-4 || (val - val.round()).abs() > 1e-4 {
                return;
            }
        }
        let total = (base_cost + current_free_cost).round() as i64;
        if min_total.is_none() || total < min_total.unwrap() {
            *min_total = Some(total);
        }
        return;
    }

    // Pruning: Cost Bound
    let mut min_remaining_cost = 0.0;
    for k in free_idx..num_free {
        if costs[k] < 0.0 {
            min_remaining_cost += costs[k] * 200.0;
        }
    }

    if let Some(best) = *min_total {
        if base_cost + current_free_cost + min_remaining_cost
            >= (best as f64) - 1e-4
        {
            return;
        }
    }

    const LIMIT: i64 = 200;
    let cost_is_neg = costs[free_idx] < 0.0;

    // Manual Loop to avoid Box<dyn Iterator>
    // If cost is negative, we want to try HIGH values first (limit..=0).
    // If cost is positive, we want to try LOW values first (0..=limit).

    if cost_is_neg {
        for val in (0..=LIMIT).rev() {
            if !process_step(
                val,
                free_idx,
                current_free_cost,
                current_pivots,
                costs,
                deps,
                max_recovery,
                min_total,
                base_cost,
            ) {
                // Since we are iterating downwards in value, if cost is negative, cost increases.
                // It's still complex to break early safely due to pivot constraints.
            }
        }
    } else {
        for val in 0..=LIMIT {
            let should_continue = process_step(
                val,
                free_idx,
                current_free_cost,
                current_pivots,
                costs,
                deps,
                max_recovery,
                min_total,
                base_cost,
            );
            // Optimization: If cost is positive, and we found a solution, and we are increasing cost...
            if costs[free_idx] > 1e-9 {
                let val_f = val as f64;
                let added_cost = costs[free_idx] * val_f;
                if let Some(best) = *min_total {
                    if base_cost + current_free_cost + added_cost
                        >= (best as f64)
                    {
                        break;
                    }
                }
            }
            if !should_continue {}
        }
    }
}

#[inline(always)]
fn process_step(
    val: i64,
    free_idx: usize,
    current_free_cost: f64,
    current_pivots: &mut Vec<f64>,
    costs: &[f64],
    deps: &[Vec<(usize, f64)>],
    max_recovery: &Matrix<f64>,
    min_total: &mut Option<i64>,
    base_cost: f64,
) -> bool {
    let val_f = val as f64;
    let cost_delta = costs[free_idx] * val_f;

    // Apply
    for &(row, coeff) in &deps[free_idx] {
        current_pivots[row] -= coeff * val_f;
    }

    // Feasibility Pruning
    let mut feasible = true;
    for (r, &p_val) in current_pivots.iter().enumerate() {
        if p_val < -1e-4 {
            // max_recovery is precalculated max possible addition to this row
            if p_val + max_recovery.get(free_idx + 1, r) < -1e-4 {
                feasible = false;
                break;
            }
        }
    }

    if feasible {
        search_recursive_opt(
            free_idx + 1,
            current_free_cost + cost_delta,
            current_pivots,
            costs,
            deps,
            max_recovery,
            min_total,
            base_cost,
        );
    }

    // Backtrack
    for &(row, coeff) in &deps[free_idx] {
        current_pivots[row] += coeff * val_f;
    }

    true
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
}
