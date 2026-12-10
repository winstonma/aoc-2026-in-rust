use rustc_hash::FxHashMap;

/// An instruction describing how to locate a place.
#[derive(Debug)]
enum Instruction {
    /// X is at 123,456
    Fixed(i32, i32),
    /// Y is +dx,+dy from X
    Offset { from: String, dx: i32, dy: i32 },
    /// Z is between X and Y
    Between(String, String),
}

/// Parse all instructions. A name may have several instructions
/// (e.g. "KBH is +9,+9 from X" and "KBH is between NB and CTNSRS"),
/// so keep them all in order. Any malformed or unrecognized line is a hard
/// error: silently ignoring input is how puzzles go wrong quietly.
fn parse(input: &str) -> FxHashMap<String, Vec<Instruction>> {
    let mut map: FxHashMap<String, Vec<Instruction>> = FxHashMap::default();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("malformed instruction: {line:?}"));
        let instr = if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = try_split_coords(coords).unwrap_or_else(|| {
                panic!("malformed coordinates in: {line:?}")
            });
            Instruction::Fixed(x, y)
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap_or_else(|| {
                panic!("malformed 'between' instruction: {line:?}")
            });
            Instruction::Between(a.trim().to_string(), b.trim().to_string())
        } else if let Some((lhs, rhs)) = rest.split_once(" from ") {
            // lhs is "+dx,+dy", rhs is the source location
            let (dx, dy) = try_split_coords(lhs).unwrap_or_else(|| {
                panic!("malformed offset in instruction: {line:?}")
            });
            Instruction::Offset {
                from: rhs.trim().to_string(),
                dx,
                dy,
            }
        } else {
            panic!("unrecognized instruction: {line:?}");
        };
        map.entry(name.to_string()).or_default().push(instr);
    }
    map
}

/// Split "123,456" or "+17,-161" into two i32 values.
fn try_split_coords(s: &str) -> Option<(i32, i32)> {
    let mut parts = s.split(',');
    let x = parts.next()?.trim().parse().ok()?;
    let y = parts.next()?.trim().parse().ok()?;
    Some((x, y))
}

/// Evaluate a single instruction against the currently known coordinates;
/// None if it depends on an unknown location.
fn eval(
    instruction: &Instruction,
    known: &FxHashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    match instruction {
        Instruction::Fixed(x, y) => Some((*x, *y)),
        Instruction::Offset { from, dx, dy } => {
            let (fx, fy) = known.get(from.as_str())?;
            Some((fx + dx, fy + dy))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = known.get(a.as_str())?;
            let (bx, by) = known.get(b.as_str())?;
            // Midpoints truncate toward zero (Rust's integer division). The
            // puzzle promises "exactly halfway" on every path that matters;
            // part two never rounds at all, since it solves 2z = a + b.
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
    }
}

/// Resolve as many locations as possible by repeatedly applying instructions
/// until no new coordinates can be derived. A fixed-point loop instead of
/// recursion: cycles terminate, deep chains don't blow the stack, and each
/// name tries all of its instructions (falling through unresolvable ones).
fn solve_known(
    map: &FxHashMap<String, Vec<Instruction>>,
) -> FxHashMap<String, (i32, i32)> {
    let mut known: FxHashMap<String, (i32, i32)> = FxHashMap::default();
    loop {
        // Evaluate against a snapshot so the result can't depend on hash map
        // iteration order: each name's outcome depends only on the previous
        // pass, making repeated runs reproducible.
        let found: Vec<(String, (i32, i32))> = map
            .iter()
            .filter(|(name, _)| !known.contains_key(*name))
            .filter_map(|(name, instrs)| {
                instrs
                    .iter()
                    .find_map(|i| eval(i, &known))
                    .map(|pos| (name.clone(), pos))
            })
            .collect();
        if found.is_empty() {
            return known;
        }
        known.extend(found);
    }
}

/// Find the coordinates of the SHOVEL.
pub fn part_one(input: &str) -> (i32, i32) {
    let map = parse(input);
    let known = solve_known(&map);
    *known.get("SHOVEL").expect("could not resolve SHOVEL")
}

// ---------------------------------------------------------------------------
// Part two: solve for the location X.
//
// X (and locations like it) may be referenced but never defined directly.
// Every instruction is a linear equation per coordinate axis:
//   "Y is at c"        ->  y = c
//   "Y is +d from X"   ->  y_Y - y_X = d
//   "Z is between A B" ->  2*y_Z - y_A - y_B = 0
// We solve the system with exact Gaussian elimination. Both axes share the
// same coefficient structure, so one elimination pass carries two rhs
// columns.

/// One linear equation: sparse coefficients plus per-axis rhs (x, y).
struct Equation {
    coeffs: Vec<(usize, i64)>,
    rhs: [i64; 2],
}

/// A pruned linear system ready for elimination.
struct System {
    n: usize,  // number of variables (compact range 0..n)
    xc: usize, // column of X
    rows: Vec<Equation>,
}

/// Parse instructions into indexed equations. Coefficients may repeat a
/// variable (e.g. "Z is between A and A"); merging happens in `build_system`.
fn collect_equations(input: &str) -> (FxHashMap<String, usize>, Vec<Equation>) {
    let map = parse(input);
    let mut index: FxHashMap<String, usize> = FxHashMap::default();
    let mut rows: Vec<Equation> = Vec::new();

    // Deterministic variable numbering: sorted names, not hash map order.
    let mut names: Vec<&String> = map.keys().collect();
    names.sort();

    let var = |name: &str, index: &mut FxHashMap<String, usize>| -> usize {
        let next = index.len();
        *index.entry(name.to_string()).or_insert(next)
    };

    for name in names {
        for instr in &map[name] {
            match instr {
                Instruction::Fixed(x, y) => rows.push(Equation {
                    coeffs: vec![(var(name, &mut index), 1)],
                    rhs: [*x as i64, *y as i64],
                }),
                Instruction::Offset { from, dx, dy } => rows.push(Equation {
                    coeffs: vec![
                        (var(name, &mut index), 1),
                        (var(from, &mut index), -1),
                    ],
                    rhs: [*dx as i64, *dy as i64],
                }),
                Instruction::Between(a, b) => rows.push(Equation {
                    coeffs: vec![
                        (var(name, &mut index), 2),
                        (var(a, &mut index), -1),
                        (var(b, &mut index), -1),
                    ],
                    rhs: [0, 0],
                }),
            }
        }
    }

    (index, rows)
}

/// Mark every variable reachable from `start` by sharing an equation.
fn component(rows: &[Equation], n_vars: usize, start: usize) -> Vec<bool> {
    let mut adj = vec![Vec::<usize>::new(); n_vars];
    for eq in rows {
        for (v, _) in &eq.coeffs {
            for (w, _) in &eq.coeffs {
                if v != w {
                    // Duplicates are harmless for the DFS below.
                    adj[*v].push(*w);
                }
            }
        }
    }

    let mut seen = vec![false; n_vars];
    seen[start] = true;
    let mut stack = vec![start];
    while let Some(v) = stack.pop() {
        for &w in &adj[v] {
            if !seen[w] {
                seen[w] = true;
                stack.push(w);
            }
        }
    }
    seen
}

/// Build the equation system, pruned to the connected component containing X
/// (other components can't affect X's value).
fn build_system(input: &str) -> System {
    let (index, raw) = collect_equations(input);
    let xi = *index
        .get("X")
        .expect("no location named X in the instructions");

    let in_component = component(&raw, index.len(), xi);

    // Remap component variables to a compact range.
    let mut remap: FxHashMap<usize, usize> = FxHashMap::default();
    for (v, &inc) in in_component.iter().enumerate() {
        if inc {
            remap.insert(v, remap.len());
        }
    }

    let rows: Vec<Equation> = raw
        .iter()
        .filter(|eq| eq.coeffs.iter().any(|(v, _)| in_component[*v]))
        .map(|eq| {
            // Merge coefficients so a variable appearing twice in one
            // equation (e.g. "Z is between A and A") sums correctly.
            let mut merged: Vec<(usize, i64)> =
                Vec::with_capacity(eq.coeffs.len());
            for (v, c) in &eq.coeffs {
                let j = remap[v];
                match merged.iter_mut().find(|(w, _)| *w == j) {
                    Some((_, sum)) => *sum += c,
                    None => merged.push((j, *c)),
                }
            }
            Equation {
                coeffs: merged,
                rhs: eq.rhs,
            }
        })
        .collect();

    System {
        n: remap.len(),
        xc: remap[&xi],
        rows,
    }
}

/// Exact fraction; all arithmetic is checked, so intermediate overflow fails
/// loudly instead of silently wrapping.
#[derive(Clone, Copy)]
struct Frac {
    num: i128,
    den: i128, // always positive and reduced
}

impl Frac {
    const ZERO: Frac = Frac { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert_ne!(den, 0, "zero denominator");
        let (mut num, mut den) = (num, den);
        if den < 0 {
            num = -num;
            den = -den;
        }
        if den != 1 {
            // Most entries already have denominator 1; skip the gcd then.
            let g = gcd(num.abs(), den);
            if g > 1 {
                num /= g;
                den /= g;
            }
        }
        Frac { num, den }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }
}

impl std::ops::Sub for Frac {
    type Output = Frac;

    fn sub(self, o: Frac) -> Frac {
        let a = self.num.checked_mul(o.den).expect("fraction overflow");
        let b = o.num.checked_mul(self.den).expect("fraction overflow");
        let num = a.checked_sub(b).expect("fraction overflow");
        let den = self.den.checked_mul(o.den).expect("fraction overflow");
        Frac::new(num, den)
    }
}

impl std::ops::Mul for Frac {
    type Output = Frac;

    fn mul(self, o: Frac) -> Frac {
        let num = self.num.checked_mul(o.num).expect("fraction overflow");
        let den = self.den.checked_mul(o.den).expect("fraction overflow");
        Frac::new(num, den)
    }
}

impl std::ops::Div for Frac {
    type Output = Frac;

    fn div(self, o: Frac) -> Frac {
        let num = self.num.checked_mul(o.den).expect("fraction overflow");
        let den = self.den.checked_mul(o.num).expect("fraction overflow");
        Frac::new(num, den)
    }
}

/// Greatest common divisor of two non-negative values (callers pass abs).
/// The u64 fast path matters because 128-bit division is software-emulated.
fn gcd(a: i128, b: i128) -> i128 {
    if let (Ok(mut x), Ok(mut y)) = (u64::try_from(a), u64::try_from(b)) {
        while y != 0 {
            (x, y) = (y, x % y);
        }
        return x as i128;
    }
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Reduce the matrix to row echelon form; returns the pivot row of each
/// coefficient column. The pivot heuristic that keeps fractions small is the
/// *simplest* nonzero entry (smallest reduced fraction, e.g. ±1); ranking by
/// |num| + den avoids any float conversion. The choice never affects
/// correctness, only how big the intermediates get.
fn eliminate(m: &mut [Vec<Frac>], n: usize) -> Vec<Option<usize>> {
    let width = m[0].len(); // coefficient columns plus rhs columns
    let mut pivot_of_col = vec![None; n];
    let mut r = 0;
    for c in 0..n {
        let Some(p) = (r..m.len())
            .filter(|&i| !m[i][c].is_zero())
            .min_by_key(|&i| m[i][c].num.abs().saturating_add(m[i][c].den))
        else {
            continue; // no pivot for this column
        };
        m.swap(r, p);
        let pv = m[r][c];
        // Only the pivot row's nonzero columns can change; zeros stay zero,
        // so skip them (including the division by the pivot).
        let nz: Vec<usize> =
            (c..width).filter(|&j| !m[r][j].is_zero()).collect();
        for &j in &nz {
            m[r][j] = m[r][j] / pv;
        }
        for i in 0..m.len() {
            if i == r || m[i][c].is_zero() {
                continue;
            }
            let f = m[i][c];
            for &j in &nz {
                m[i][j] = m[i][j] - f * m[r][j];
            }
        }
        pivot_of_col[c] = Some(r);
        r += 1;
    }
    pivot_of_col
}

/// Check that the reduced system is consistent, then read X's coordinates
/// out of its pivot row.
fn extract_x(
    m: &[Vec<Frac>],
    pivot_of_col: &[Option<usize>],
    n: usize,
    xc: usize,
) -> (i32, i32) {
    // The system must be consistent.
    for row in m {
        if (0..n).all(|j| row[j].is_zero())
            && (!row[n].is_zero() || !row[n + 1].is_zero())
        {
            panic!("inconsistent instruction system");
        }
    }

    let pr = pivot_of_col[xc]
        .expect("X is not uniquely determined by the instructions");
    // Uniqueness: X's pivot row must contain nothing but X itself.
    assert!(
        (0..n).all(|j| j == xc || m[pr][j].is_zero()),
        "X is not uniquely determined by the instructions"
    );

    let vx = m[pr][n];
    let vy = m[pr][n + 1];
    assert_eq!(
        (vx.den, vy.den),
        (1, 1),
        "X's coordinates are not integers: {}/{} and {}/{}",
        vx.num,
        vx.den,
        vy.num,
        vy.den
    );
    let x = i32::try_from(vx.num).expect("X's x coordinate overflows i32");
    let y = i32::try_from(vy.num).expect("X's y coordinate overflows i32");
    (x, y)
}

/// Exact Gaussian elimination over both axes at once. Panics if the system
/// is inconsistent, if X is not uniquely determined, if X's coordinates are
/// not integers, or if intermediates overflow i128 (checked arithmetic).
fn solve_exact(sys: &System) -> (i32, i32) {
    let n = sys.n;
    // Coefficient columns 0..n, then the x and y right-hand sides.
    let mut m: Vec<Vec<Frac>> = sys
        .rows
        .iter()
        .map(|eq| {
            let mut row = vec![Frac::ZERO; n + 2];
            for (v, c) in &eq.coeffs {
                row[*v] = Frac::new(*c as i128, 1);
            }
            row[n] = Frac::new(eq.rhs[0] as i128, 1);
            row[n + 1] = Frac::new(eq.rhs[1] as i128, 1);
            row
        })
        .collect();

    let pivot_of_col = eliminate(&mut m, n);
    extract_x(&m, &pivot_of_col, n, sys.xc)
}

/// Find the coordinates of the X where the barrel is buried.
pub fn part_two(input: &str) -> (i32, i32) {
    solve_exact(&build_system(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(7, 1);
        assert_eq!(part_one(&input1), (10185, 13797));
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(7, 2);
        assert_eq!(part_two(&input2), (9965, 13822));
    }
}
