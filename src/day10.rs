use std::collections::{HashMap, HashSet, VecDeque};

/// Type aliases for better readability
type TargetVector = Vec<f64>;
type ButtonEffects = Vec<Vec<usize>>;

/// Unified machine configuration
#[derive(Debug, Clone)]
pub struct MachineConfig {
    pub target: TargetVector,
    pub button_effects: ButtonEffects,
}

/// Parser module for input processing
mod parser {
    use super::*;

    /// Parses button effects from parentheses in the input line
    pub fn parse_button_effects(line: &str) -> Option<ButtonEffects> {
        let mut buttons = Vec::new();
        let mut search_start = 0;

        while let Some(start) = line[search_start..].find('(') {
            let actual_start = search_start + start;
            let end = line[actual_start..].find(')')? + actual_start;
            let button_str = &line[actual_start + 1..end];
            let indices = parse_button_indices(button_str)?;
            buttons.push(indices);
            search_start = end + 1;
        }

        Some(buttons)
    }

    /// Parses comma-separated button indices
    fn parse_button_indices(button_str: &str) -> Option<Vec<usize>> {
        if button_str.is_empty() {
            return Some(Vec::new());
        }

        button_str
            .split(',')
            .map(|s| s.trim().parse::<usize>().ok())
            .collect()
    }

    /// Parses joltage requirements from braces in the input line
    pub fn parse_joltage_requirements(line: &str) -> Option<Vec<i64>> {
        let start_brace = line.find('{')?;
        let end_brace = line.find('}')?;

        let joltage_str = &line[start_brace + 1..end_brace];
        joltage_str
            .split(',')
            .map(|s| s.trim().parse::<i64>().ok())
            .collect()
    }
}

/// Parses a machine configuration string for part one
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

/// Solves the machine configuration for part one using Gaussian elimination over GF(2)
fn solve_machine_part_one(machine: &MachineConfig) -> i64 {
    let num_lights = machine.target.len();
    let num_buttons = machine.button_effects.len();

    // Build the augmented matrix [A|b] directly for GF(2)
    let mut equations_matrix = vec![vec![0; num_buttons + 1]; num_lights];

    for i in 0..num_lights {
        // Target light state (RHS) - target is assumed to be 0.0 or 1.0
        equations_matrix[i][num_buttons] = machine.target[i].round() as i32;

        // Button effects (LHS coefficients)
        for (j, affected_indices) in machine.button_effects.iter().enumerate()
        {
            // Check if light i is affected by button j
            if affected_indices.contains(&i) {
                equations_matrix[i][j] = 1;
            }
        }
    }

    gaussian_elimination_gf2(&mut equations_matrix);
    count_min_presses(&equations_matrix)
}

/// Performs Gaussian elimination over GF(2) (binary field)
fn gaussian_elimination_gf2(matrix: &mut Vec<Vec<i32>>) {
    let rows = matrix.len();
    let cols = if !matrix.is_empty() {
        matrix[0].len()
    } else {
        0
    };
    let mut pivot_row = 0;

    for col in 0..cols - 1 {
        // Find pivot
        if let Some(pivot_idx) = find_pivot_row(matrix, pivot_row, rows, col)
        {
            if pivot_idx != pivot_row {
                matrix.swap(pivot_idx, pivot_row);
            }

            // Eliminate column
            eliminate_column_gf2(matrix, pivot_row, rows, cols, col);
            pivot_row += 1;
        }
    }
}

/// Finds a row with a 1 in the specified column starting from pivot_row
fn find_pivot_row(
    matrix: &[Vec<i32>],
    start_row: usize,
    rows: usize,
    col: usize,
) -> Option<usize> {
    (start_row..rows).find(|&row| matrix[row][col] == 1)
}

/// Eliminates all other 1s in the column using XOR operations
fn eliminate_column_gf2(
    matrix: &mut [Vec<i32>],
    pivot_row: usize,
    rows: usize,
    cols: usize,
    col: usize,
) {
    for row in 0..rows {
        if row != pivot_row && matrix[row][col] == 1 {
            for c in 0..cols {
                matrix[row][c] ^= matrix[pivot_row][c];
            }
        }
    }
}

/// Checks if the system has no solution (inconsistent)
fn is_inconsistent_system(equations_matrix: &[Vec<i32>]) -> bool {
    let num_vars = equations_matrix.first().map_or(0, |row| row.len() - 1);

    equations_matrix.iter().any(|row| {
        let all_zero_coeffs = (0..num_vars).all(|col| row[col] == 0);
        all_zero_coeffs && row[num_vars] == 1
    })
}

/// Checks if the zero solution satisfies all equations
fn has_zero_solution(equations_matrix: &[Vec<i32>]) -> bool {
    let num_vars = equations_matrix.first().map_or(0, |row| row.len() - 1);
    equations_matrix.iter().all(|row| row[num_vars] == 0)
}

/// Verifies if an assignment satisfies all equations
fn is_valid_solution(
    equations_matrix: &[Vec<i32>],
    assignment: &[i32],
) -> bool {
    let num_vars = assignment.len();

    equations_matrix.iter().all(|row| {
        let result =
            (0..num_vars).fold(0, |acc, j| acc ^ (assignment[j] * row[j]));
        result == row[num_vars]
    })
}

/// Counts minimum button presses using BFS to find optimal solution
fn count_min_presses(equations_matrix: &[Vec<i32>]) -> i64 {
    let num_vars = equations_matrix.first().map_or(0, |row| row.len() - 1);

    if is_inconsistent_system(equations_matrix) {
        return -1;
    }

    if has_zero_solution(equations_matrix) {
        return 0;
    }

    let mut search_queue = VecDeque::new();
    let mut visited_assignments = HashSet::new();

    let initial_assignment = vec![0; num_vars];
    search_queue.push_back((initial_assignment.clone(), 0));
    visited_assignments.insert(initial_assignment);

    while let Some((current_assignment, weight)) = search_queue.pop_front() {
        if is_valid_solution(equations_matrix, &current_assignment) {
            return weight as i64;
        }

        // Try flipping each unset bit
        for i in 0..num_vars {
            if current_assignment[i] == 0 {
                let mut new_assignment = current_assignment.clone();
                new_assignment[i] = 1;

                if !visited_assignments.contains(&new_assignment) {
                    visited_assignments.insert(new_assignment.clone());
                    search_queue.push_back((new_assignment, weight + 1));
                }
            }
        }
    }

    -1
}

/// Parses a machine configuration string for part two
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

/// Structure to hold the result of Gaussian elimination for part two
#[derive(Debug)]
struct LinearSystemSolution {
    matrix: Vec<Vec<f64>>,
    free_cols: Vec<usize>,
    pivot_map: HashMap<usize, usize>,
}

/// Solves the machine configuration for part two using custom RREF and Optimized Branch and Bound
fn solve_machine_part_two(machine: &MachineConfig) -> i64 {
    let num_buttons = machine.button_effects.len();
    let num_equations = machine.target.len();

    // Build the augmented matrix [A|b] directly for real number elimination
    let mut matrix = vec![vec![0.0f64; num_buttons + 1]; num_equations];

    for i in 0..num_equations {
        // Target requirements (RHS)
        matrix[i][num_buttons] = machine.target[i];

        // Button effects (LHS coefficients)
        for (j, affected_indices) in machine.button_effects.iter().enumerate()
        {
            if affected_indices.contains(&i) {
                matrix[i][j] = 1.0;
            }
        }
    }

    if !is_system_consistent(&matrix, num_buttons) {
        return 0;
    }

    let mut matrix_clone = matrix;
    let solution = gaussian_elimination_rref(&mut matrix_clone);

    // Optimized Search Setup
    let mut min_total_presses: Option<i64> = None;

    // 1. Pre-calculate "Cost Coefficients" for each free variable.
    // Total Cost = Sum(Pivots) + Sum(FreeVars)
    // Pivot_i = RHS_i - Sum(Coeff_ij * Free_j)
    // Total Cost = Sum(RHS) + Sum(Free_j * (1 - Sum_i(Coeff_ij)))
    let mut free_var_costs = Vec::new();
    let mut free_var_dependencies = Vec::new(); // Stores (pivot_row_index, coefficient) for each free var

    let mut base_cost = 0.0;
    for &row in solution.pivot_map.values() {
        base_cost += solution.matrix[row][num_buttons];
    }

    for &f_col in &solution.free_cols {
        let mut cost_impact = 1.0;
        let mut deps = Vec::new();

        for (&_p_col, &row) in &solution.pivot_map {
            let coeff = solution.matrix[row][f_col];
            if coeff.abs() > 1e-9 {
                cost_impact -= coeff;
                deps.push((row, coeff));
            }
        }
        free_var_costs.push(cost_impact);
        free_var_dependencies.push(deps);
    }

    // 2. Pre-calculate "Max Recovery" for feasibility pruning.
    // For each pivot row, what is the maximum positive value all *subsequent* free variables
    // can add to it? This lets us prune if a pivot drops so low it can never recover to >= 0.
    // We assume a search limit for this heuristic.
    const SEARCH_LIMIT: i64 = 200;
    let num_free = solution.free_cols.len();
    let num_pivots = num_equations; // Max rows

    // max_recovery[free_idx][row_idx] = max value subsequent free vars (from free_idx onwards) can add to row_idx
    let mut max_recovery = vec![vec![0.0; num_pivots]; num_free + 1];

    for i in (0..num_free).rev() {
        for row in 0..num_pivots {
            let mut gain = max_recovery[i + 1][row];
            // Check dependency of free var i on this row
            // We look up deps manually or iterating dependencies is faster?
            // Using the pre-built deps:
            for &(dep_row, coeff) in &free_var_dependencies[i] {
                if dep_row == row {
                    // If coeff is negative, we add (-coeff * limit) to pivot.
                    // Pivot = ... - (coeff * f_val).
                    // If coeff is -2.0, adding f_val=200 adds +400 to pivot.
                    if coeff < -1e-9 {
                        gain += -coeff * (SEARCH_LIMIT as f64);
                    }
                }
            }
            max_recovery[i][row] = gain;
        }
    }

    // 3. Initial Pivot Values (RHS)
    let initial_pivots: Vec<f64> = (0..num_equations)
        .map(|r| solution.matrix[r][num_buttons])
        .collect();

    search_min_presses_optimized(
        0,
        0.0, // current cost added by free vars
        &mut initial_pivots.clone(),
        &solution,
        &free_var_costs,
        &free_var_dependencies,
        &max_recovery,
        &mut min_total_presses,
        base_cost,
    );

    min_total_presses.unwrap_or(0)
}

fn search_min_presses_optimized(
    free_idx: usize,
    current_free_cost: f64,
    current_pivots: &mut Vec<f64>,
    solution: &LinearSystemSolution,
    free_var_costs: &[f64],
    free_var_dependencies: &[Vec<(usize, f64)>],
    max_recovery: &[Vec<f64>],
    min_total: &mut Option<i64>,
    base_cost: f64,
) {
    let num_free = solution.free_cols.len();

    // Base case: All free variables assigned
    if free_idx == num_free {
        // Verify pivots are non-negative integers
        let mut valid = true;
        for &val in current_pivots.iter() {
            // Must be effectively non-negative and integer
            if val < -1e-4 || (val - val.round()).abs() > 1e-4 {
                valid = false;
                break;
            }
        }

        if valid {
            let total = (base_cost + current_free_cost).round() as i64;
            if min_total.is_none() || total < min_total.unwrap() {
                *min_total = Some(total);
            }
        }
        return;
    }

    // --- Optimization: Cost Pruning ---
    // Lower bound of remaining cost.
    // If free_var_costs[k] is negative, we could theoretically reduce cost infinitely,
    // but we are bounded by 0..200. Min contribution is when we pick max val (200).
    // If positive, min contribution is 0.
    let mut min_remaining_cost = 0.0;
    for k in free_idx..num_free {
        if free_var_costs[k] < 0.0 {
            min_remaining_cost += free_var_costs[k] * 200.0;
        }
    }

    if let Some(best) = *min_total {
        if base_cost + current_free_cost + min_remaining_cost
            >= (best as f64) - 1e-4
        {
            return;
        }
    }

    // --- Iterate Free Variable Values ---
    const SEARCH_LIMIT: i64 = 200;

    // Heuristic: If cost impact is positive, try small values first (0..200).
    // If cost impact is negative (reduces total), try large values first (200..0).
    let range: Box<dyn Iterator<Item = i64>> =
        if free_var_costs[free_idx] < 0.0 {
            Box::new((0..=SEARCH_LIMIT).rev())
        } else {
            Box::new(0..=SEARCH_LIMIT)
        };

    for val in range {
        let val_f = val as f64;
        let cost_delta = free_var_costs[free_idx] * val_f;

        // Apply effects to pivots
        for &(row, coeff) in &free_var_dependencies[free_idx] {
            current_pivots[row] -= coeff * val_f;
        }

        // --- Optimization: Feasibility Pruning ---
        let mut feasible = true;
        for (r, &p_val) in current_pivots.iter().enumerate() {
            // If pivot is negative...
            if p_val < -1e-4 {
                // ...and even the best efforts of future variables can't fix it
                if p_val + max_recovery[free_idx + 1][r] < -1e-4 {
                    feasible = false;
                    break;
                }
            }
        }

        if feasible {
            search_min_presses_optimized(
                free_idx + 1,
                current_free_cost + cost_delta,
                current_pivots,
                solution,
                free_var_costs,
                free_var_dependencies,
                max_recovery,
                min_total,
                base_cost,
            );
        }

        // Backtrack (Undo effects)
        for &(row, coeff) in &free_var_dependencies[free_idx] {
            current_pivots[row] += coeff * val_f;
        }

        // Minor optimization: If we found a solution and we are strictly increasing cost, stop?
        // Only works if cost_coeff is positive.
        if free_var_costs[free_idx] > 1e-9 {
            if let Some(best) = *min_total {
                if base_cost + current_free_cost + cost_delta >= (best as f64)
                {
                    // Since we are iterating upwards and cost is positive,
                    // future values will only be worse.
                    break;
                }
            }
        }
    }
}

/// Performs Gaussian elimination to reduced row echelon form
fn gaussian_elimination_rref(
    matrix: &mut Vec<Vec<f64>>,
) -> LinearSystemSolution {
    let num_equations = matrix.len();
    let num_buttons = if !matrix.is_empty() {
        matrix[0].len() - 1
    } else {
        0
    };
    let mut pivot_cols = Vec::new();
    let mut free_cols = Vec::new();
    let mut pivot_row = 0;

    for col in 0..num_buttons {
        if pivot_row >= num_equations {
            free_cols.push(col);
            continue;
        }

        // Find pivot with largest absolute value
        let max_row =
            find_max_pivot_row(matrix, pivot_row, num_equations, col);

        if matrix[max_row][col].abs() < 1e-9 {
            free_cols.push(col);
            continue;
        }

        matrix.swap(pivot_row, max_row);
        pivot_cols.push(col);

        // Normalize and eliminate
        normalize_pivot_row(matrix, pivot_row, col, num_buttons);
        eliminate_column_rref(
            matrix,
            pivot_row,
            num_equations,
            col,
            num_buttons,
        );

        pivot_row += 1;
    }

    // Map pivot columns to their rows
    let pivot_map = pivot_cols
        .iter()
        .enumerate()
        .map(|(i, &col)| (col, i))
        .collect();

    LinearSystemSolution {
        matrix: matrix.clone(),
        free_cols,
        pivot_map,
    }
}

/// Finds the row with the largest absolute value in the specified column
fn find_max_pivot_row(
    matrix: &[Vec<f64>],
    start_row: usize,
    num_equations: usize,
    col: usize,
) -> usize {
    (start_row..num_equations)
        .max_by(|&a, &b| {
            matrix[a][col]
                .abs()
                .partial_cmp(&matrix[b][col].abs())
                .unwrap()
        })
        .unwrap_or(start_row)
}

/// Normalizes the pivot row by dividing by the pivot element
fn normalize_pivot_row(
    matrix: &mut [Vec<f64>],
    pivot_row: usize,
    col: usize,
    num_buttons: usize,
) {
    let pivot_val = matrix[pivot_row][col];
    for c in col..=num_buttons {
        matrix[pivot_row][c] /= pivot_val;
    }
}

/// Eliminates the column using the pivot row
fn eliminate_column_rref(
    matrix: &mut [Vec<f64>],
    pivot_row: usize,
    num_equations: usize,
    col: usize,
    num_buttons: usize,
) {
    for r in 0..num_equations {
        if r != pivot_row {
            let factor = matrix[r][col];
            if factor.abs() > 1e-9 {
                for c in col..=num_buttons {
                    matrix[r][c] -= factor * matrix[pivot_row][c];
                }
            }
        }
    }
}

/// Checks if the linear system is consistent
fn is_system_consistent(matrix: &[Vec<f64>], num_buttons: usize) -> bool {
    // Check for rows like [0, 0, ..., 0 | non-zero]
    matrix.iter().all(|row| {
        let all_zero_coeffs = (0..num_buttons).all(|c| row[c].abs() < 1e-9);
        // If coefficients are all zero, the RHS must also be zero (within tolerance)
        !all_zero_coeffs || row[num_buttons].abs() < 1e-4
    })
}

pub fn part_one(input: &str) -> i64 {
    input
        .lines()
        .filter_map(parse_machine_part_one)
        .map(|machine| solve_machine_part_one(&machine))
        .sum()
}

pub fn part_two(input: &str) -> i64 {
    input
        .lines()
        .filter_map(parse_machine_part_two)
        .map(|machine| solve_machine_part_two(&machine))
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
