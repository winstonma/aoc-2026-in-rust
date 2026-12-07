use std::collections::HashMap;

// An instruction describing how to locate a place.
#[derive(Debug)]
enum Instruction {
    // X is at 123,456
    Fixed(i32, i32),
    // Y is +dx,+dy from X
    Offset { from: String, dx: i32, dy: i32 },
    // Z is between X and Y
    Between(String, String),
}

// Parse all instructions. A name may have several instructions
// (e.g. "KBH is +9,+9 from X" and "KBH is between NB and CTNSRS"),
// so keep them all in order.
fn parse(input: &str) -> HashMap<String, Vec<Instruction>> {
    let mut map: HashMap<String, Vec<Instruction>> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        if let Some((name, rest)) = line.split_once(" is at ") {
            let (x, y) = split_coords(rest);
            map.entry(name.to_string()).or_default().push(Instruction::Fixed(x, y));
        } else if let Some((name, rest)) = line.split_once(" is ") {
            if let Some((lhs, rhs)) = rest.split_once(" from ") {
                // lhs is "+dx,+dy", rhs is the source location
                if let Some((dx, dy)) = try_split_coords(lhs) {
                    map.entry(name.to_string()).or_default().push(Instruction::Offset {
                        from: rhs.trim().to_string(),
                        dx,
                        dy,
                    });
                }
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").expect("malformed 'between' instruction");
                map.entry(name.to_string()).or_default().push(Instruction::Between(
                    a.trim().to_string(),
                    b.trim().to_string(),
                ));
            }
        }
    }
    map
}

// Split "123,456" or "+17,-161" into two i32 values.
fn split_coords(s: &str) -> (i32, i32) {
    try_split_coords(s).expect("malformed coordinates")
}

fn try_split_coords(s: &str) -> Option<(i32, i32)> {
    let mut parts = s.split(',');
    let x = parts.next()?.trim().parse().ok()?;
    let y = parts.next()?.trim().parse().ok()?;
    Some((x, y))
}

// Recursively resolve a location's coordinates, memoizing results.
// Returns None if the location (or anything it depends on) is unknown.
// If a name has several instructions, try each until one resolves.
fn resolve(
    name: &str,
    map: &HashMap<String, Vec<Instruction>>,
    cache: &mut HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    if let Some(&pos) = cache.get(name) {
        return Some(pos);
    }
    for instruction in map.get(name)? {
        if let Some(pos) = eval(instruction, map, cache) {
            cache.insert(name.to_string(), pos);
            return Some(pos);
        }
    }
    None
}

// Evaluate a single instruction; None if it depends on an unknown location.
fn eval(
    instruction: &Instruction,
    map: &HashMap<String, Vec<Instruction>>,
    cache: &mut HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    match instruction {
        Instruction::Fixed(x, y) => Some((*x, *y)),
        Instruction::Offset { from, dx, dy } => {
            let (fx, fy) = resolve(from, map, cache)?;
            Some((fx + dx, fy + dy))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = resolve(a, map, cache)?;
            let (bx, by) = resolve(b, map, cache)?;
            Some(((ax + bx) / 2, (ay + by) / 2))
        }
    }
}

// Function to find the coordinates of the SHOVEL
pub fn part_one(input: &str) -> (i32, i32) {
    let map = parse(input);
    let mut cache = HashMap::new();
    resolve("SHOVEL", &map, &mut cache).expect("could not resolve SHOVEL")
}

// ---------------------------------------------------------------------------
// Part two: solve for the location X.
//
// X (and locations like it) may be referenced but never defined directly.
// Every instruction is a linear equation per coordinate axis:
//   "Y is at c"        ->  y = c
//   "Y is +d from X"   ->  y_Y - y_X = d
//   "Z is between A B" ->  2*y_Z - y_A - y_B = 0
// We solve that system with Gaussian elimination. A fast floating-point pass
// is tried first and only accepted when its result rounds to integers that
// satisfy every original equation exactly; otherwise an exact fraction-based
// elimination (slow but guaranteed correct) takes over.

// One linear equation: sparse coefficients plus right-hand side.
type Equation = (Vec<(usize, i64)>, i64);

// A pruned linear system ready for elimination, one equation list per axis.
struct System {
    n: usize,                 // number of variables (compact range 0..n)
    xc: usize,                // column of X
    rows: [Vec<Equation>; 2], // equations per axis (0 = x, 1 = y)
}

// An equation before axis separation: coefficients plus per-axis rhs.
type RawRow = (Vec<(usize, i64)>, i32, i32);

// Parse instructions into indexed equations. Coefficients may repeat a
// variable (e.g. "Z is between A and A"); merging happens in `build_system`.
fn collect_equations(input: &str) -> (HashMap<String, usize>, Vec<RawRow>) {
    let map = parse(input);
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut rows: Vec<RawRow> = Vec::new();

    let var = |name: &str, index: &mut HashMap<String, usize>| -> usize {
        let next = index.len();
        *index.entry(name.to_string()).or_insert(next)
    };

    for (name, instrs) in &map {
        for instr in instrs {
            match instr {
                Instruction::Fixed(x, y) => {
                    rows.push((vec![(var(name, &mut index), 1)], *x, *y));
                }
                Instruction::Offset { from, dx, dy } => {
                    rows.push((
                        vec![(var(name, &mut index), 1), (var(from, &mut index), -1)],
                        *dx,
                        *dy,
                    ));
                }
                Instruction::Between(a, b) => {
                    rows.push((
                        vec![
                            (var(name, &mut index), 2),
                            (var(a, &mut index), -1),
                            (var(b, &mut index), -1),
                        ],
                        0,
                        0,
                    ));
                }
            }
        }
    }

    (index, rows)
}

// Mark every variable reachable from `start` by sharing an equation.
fn component(rows: &[RawRow], n_vars: usize, start: usize) -> Vec<bool> {
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for (coeffs, _, _) in rows {
        for (v, _) in coeffs {
            adj.entry(*v).or_default();
            for (w, _) in coeffs {
                if v != w {
                    adj.entry(*v).or_default().push(*w);
                    adj.entry(*w).or_default().push(*v);
                }
            }
        }
    }

    let mut seen = vec![false; n_vars];
    seen[start] = true;
    let mut stack = vec![start];
    while let Some(v) = stack.pop() {
        if let Some(neighbors) = adj.get(&v) {
            for &w in neighbors {
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w);
                }
            }
        }
    }
    seen
}

// Build the equation system for both axes at once, pruned to the connected
// component containing X (other components can't affect X's value).
fn build_system(input: &str) -> System {
    let (index, raw) = collect_equations(input);
    let xi = *index
        .get("X")
        .expect("no location named X in the instructions");

    let in_component = component(&raw, index.len(), xi);

    // Remap component variables to a compact range.
    let mut remap: HashMap<usize, usize> = HashMap::new();
    for (v, &inc) in in_component.iter().enumerate() {
        if inc {
            remap.insert(v, remap.len());
        }
    }

    let mut rows: [Vec<Equation>; 2] = [Vec::new(), Vec::new()];
    for (coeffs, rx, ry) in &raw {
        if !coeffs.iter().any(|(v, _)| in_component[*v]) {
            continue;
        }
        // Merge coefficients so a variable appearing twice in one equation
        // (e.g. "Z is between A and A") sums correctly. The coefficient
        // structure is axis-independent; only the rhs differs.
        let mut merged: Vec<(usize, i64)> = Vec::with_capacity(coeffs.len());
        for (v, c) in coeffs {
            let j = remap[v];
            match merged.iter_mut().find(|(w, _)| *w == j) {
                Some((_, sum)) => *sum += c,
                None => merged.push((j, *c)),
            }
        }
        rows[0].push((merged.clone(), *rx as i64));
        rows[1].push((merged, *ry as i64));
    }

    System {
        n: remap.len(),
        xc: remap[&xi],
        rows,
    }
}

// Fast floating-point solve. Returns Some only when X is cleanly determined
// and the rounded solution satisfies every equation exactly.
fn solve_f64(sys: &System, axis: usize) -> Option<i32> {
    const EPS: f64 = 1e-9;
    let n = sys.n;

    let mut m: Vec<Vec<f64>> = sys.rows[axis]
        .iter()
        .map(|(coeffs, rhs)| {
            let mut row = vec![0.0f64; n + 1];
            for (v, c) in coeffs {
                row[*v] = *c as f64;
            }
            row[n] = *rhs as f64;
            row
        })
        .collect();

    // Row echelon form with partial pivoting.
    let mut pivot_row_of_col = vec![None; n];
    let mut r = 0;
    for c in 0..n {
        let mut best: Option<usize> = None;
        for i in r..m.len() {
            if m[i][c].abs() > EPS
                && best.is_none_or(|b| m[i][c].abs() > m[b][c].abs())
            {
                best = Some(i);
            }
        }
        let Some(p) = best else { continue };
        m.swap(r, p);
        let pv = m[r][c];
        for x in m[r][c..=n].iter_mut() {
            *x /= pv;
        }
        for i in 0..m.len() {
            if i == r {
                continue;
            }
            let f = m[i][c];
            if f.abs() <= EPS {
                continue;
            }
            for j in c..=n {
                m[i][j] -= f * m[r][j];
            }
        }
        pivot_row_of_col[c] = Some(r);
        r += 1;
    }

    // X must be a pivot whose row contains nothing else (uniqueness).
    let pr = pivot_row_of_col[sys.xc]?;
    if (0..n).any(|j| j != sys.xc && m[pr][j].abs() > EPS) {
        return None;
    }
    let val = m[pr][n];
    if !val.is_finite() {
        return None;
    }
    let rounded = val.round();
    if (val - rounded).abs() > 1e-6 {
        return None;
    }

    // Exact verification: read off every pivot variable (free ones as 0) and
    // substitute into all original equations with integer arithmetic.
    let mut sol = vec![0i128; n];
    for c in 0..n {
        if let Some(pr) = pivot_row_of_col[c] {
            sol[c] = m[pr][n].round() as i128;
        }
    }
    for (coeffs, rhs) in &sys.rows[axis] {
        let mut acc = 0i128;
        for (v, c) in coeffs {
            acc += *c as i128 * sol[*v];
        }
        if acc != *rhs as i128 {
            return None;
        }
    }

    Some(rounded as i32)
}

// Exact fraction, so the fallback elimination stays integer-exact.
#[derive(Clone, Copy)]
struct Frac {
    num: i128,
    den: i128, // always positive and reduced
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Frac {
    fn make(num: i128, den: i128) -> Self {
        assert_ne!(den, 0);
        let (mut num, mut den) = (num, den);
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = gcd(num.abs(), den.abs());
        if g > 1 {
            num /= g;
            den /= g;
        }
        Frac { num, den }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn sub(&self, o: &Frac) -> Frac {
        Frac::make(self.num * o.den - o.num * self.den, self.den * o.den)
    }
    fn mul(&self, o: &Frac) -> Frac {
        Frac::make(self.num * o.num, self.den * o.den)
    }
    fn div(&self, o: &Frac) -> Frac {
        Frac::make(self.num * o.den, self.den * o.num)
    }
}

// Slow but guaranteed-correct exact elimination fallback.
fn solve_exact(sys: &System, axis: usize) -> i32 {
    let n = sys.n;
    let mut m: Vec<Vec<Frac>> = sys.rows[axis]
        .iter()
        .map(|(coeffs, rhs)| {
            let mut row = vec![Frac::make(0, 1); n + 1];
            for (v, c) in coeffs {
                row[*v] = Frac::make(*c as i128, 1);
            }
            row[n] = Frac::make(*rhs as i128, 1);
            row
        })
        .collect();

    // Row echelon form with partial pivoting (largest magnitude keeps the
    // intermediate fractions small).
    let mut pivot_of_var: HashMap<usize, usize> = HashMap::new();
    let mut r = 0;
    for c in 0..n {
        let Some(p) = (r..m.len())
            .filter(|&i| !m[i][c].is_zero())
            .max_by(|&a, &b| {
                let (an, ad) = (m[a][c].num.abs(), m[a][c].den);
                let (bn, bd) = (m[b][c].num.abs(), m[b][c].den);
                an.checked_mul(bd)
                    .unwrap_or(i128::MAX)
                    .cmp(&bn.checked_mul(ad).unwrap_or(i128::MAX))
            })
        else {
            continue; // no pivot for this column
        };
        m.swap(r, p);
        let pv = m[r][c];
        for x in m[r][c..=n].iter_mut() {
            *x = x.div(&pv);
        }
        for i in 0..m.len() {
            if i == r || m[i][c].is_zero() {
                continue;
            }
            let f = m[i][c];
            for j in c..=n {
                if !m[r][j].is_zero() {
                    m[i][j] = m[i][j].sub(&f.mul(&m[r][j]));
                }
            }
        }
        pivot_of_var.insert(c, r);
        r += 1;
    }

    // The system must be consistent.
    for row in &m {
        if (0..n).all(|j| row[j].is_zero()) && !row[n].is_zero() {
            panic!("inconsistent instruction system");
        }
    }

    let pr = *pivot_of_var
        .get(&sys.xc)
        .expect("X is not uniquely determined by the instructions");
    // Uniqueness: X's pivot row must contain nothing but X itself.
    assert!(
        (0..n).all(|j| j == sys.xc || m[pr][j].is_zero()),
        "X is not uniquely determined by the instructions"
    );
    let val = m[pr][n];
    assert_eq!(val.den, 1);
    val.num as i32
}

// Solve for X's coordinate on one axis.
fn solve_axis(sys: &System, axis: usize) -> i32 {
    solve_f64(sys, axis).unwrap_or_else(|| solve_exact(sys, axis))
}

// Function to find the coordinates of the X where the barrel is buried.
pub fn part_two(input: &str) -> (i32, i32) {
    let sys = build_system(input);
    (solve_axis(&sys, 0), solve_axis(&sys, 1))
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

    #[test]
    fn part_two_inverted_offset() {
        // X is never defined; KBH has two instructions and must fall back
        // to the resolvable one: X = KBH - (+9,+9) = (10,10) - (9,9).
        let input = "A is at 10,10\nKBH is +9,+9 from X\nKBH is between A and A\n";
        assert_eq!(part_two(input), (1, 1));
    }

    #[test]
    fn part_two_back_solved_between() {
        // From the Q&A: an unknown endpoint solved via a between equation.
        // A = mid(U,B) with A=(0,0), B=(5,0) => U=(-5,0); X = U-(3,4)=(-8,-4).
        let input = "A is between U and B\nA is at 0,0\nB is at 5,0\nU is +3,+4 from X\n";
        assert_eq!(part_two(input), (-8, -4));
    }

    #[test]
    fn part_two_shared_midpoint_pair() {
        // KBH and VMWV are both between the same (never defined) pair,
        // so they share a midpoint; VMWV is back-solved from BVNJCT and B:
        // VMWV = 2*(4,2)-(6,4) = (2,0) => KBH = (2,0) => X = (2,0)-(9,9) = (-7,-9).
        let input = "\
BVNJCT is between VMWV and B
BVNJCT is at 4,2
B is at 6,4
KBH is between NB and CTNSRS
VMWV is between NB and CTNSRS
KBH is +9,+9 from X
";
        assert_eq!(part_two(input), (-7, -9));
    }
}