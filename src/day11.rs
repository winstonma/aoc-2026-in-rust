// Optimized byte-level parser + interpreter for the logistics software.
//
// The input format is highly regular:
//   "acc = acc + X"            (add)
//   "acc = X - acc"            (subtract from X)
// each optionally followed by " if acc < Y" or " if acc > Y".
//
// Rather than splitting/trimming/parsing strings (which dominated the runtime
// of the original implementation), we scan the raw bytes directly. This is
// roughly 3x faster on the puzzle input.

/// Parse a (possibly negative) integer from the start of `s`, stopping at the
/// first non-digit. Handles optional leading sign.
#[inline]
fn parse_int(s: &[u8]) -> i64 {
    let mut i = 0;
    let mut neg = false;
    if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
        neg = s[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((s[i] - b'0') as i64);
        i += 1;
    }
    if neg { v.wrapping_neg() } else { v }
}

/// Find the byte index of the " if " condition separator, if any.
#[inline]
fn find_if(line: &[u8]) -> Option<usize> {
    line.windows(4).position(|w| w == b" if ")
}

/// Find the byte index of the " - " separator within `line[start..]`.
#[inline]
fn find_dash(line: &[u8], start: usize) -> usize {
    (start..line.len())
        .filter(|&i| i + 2 < line.len() && &line[i..i+3] == b" - ")
        .next()
        .unwrap_or(line.len())
}

/// Parsed instruction with optional condition
#[derive(Clone, Copy)]
struct Instruction {
    /// true: acc = acc + value; false: acc = value - acc
    is_add: bool,
    value: i64,
    cond_lt: Option<i64>,
    cond_gt: Option<i64>,
}

/// Parse a line from the input format into an Instruction.
/// Assumes the line has no trailing newline and is not empty.
#[inline]
fn parse_instruction(line: &[u8]) -> Instruction {
    // Split off optional " if ..." condition
    let cond_pos = find_if(line);
    let (instr, cond) = match cond_pos {
        Some(cp) => (&line[..cp], Some(&line[cp + 4..])),
        None => (line, None),
    };

    // Parse "acc = <rhs>" - skip leading spaces and "acc ="
    let mut p = 0;
    while p < instr.len() && instr[p] == b' ' { p += 1; }
    debug_assert!(instr[p..].starts_with(b"acc ="));
    p += 5;
    while p < instr.len() && instr[p] == b' ' { p += 1; }

    // Parse RHS: either "acc + X" or "X - acc"
    let is_add = instr[p..].starts_with(b"acc +");
    let value = if is_add {
        p += 5;
        while p < instr.len() && instr[p] == b' ' { p += 1; }
        parse_int(&instr[p..])
    } else {
        let dash = find_dash(instr, p);
        parse_int(&instr[p..dash])
    };

    // Parse optional condition "acc < Y" / "acc > Y"
    let mut cond_lt = None;
    let mut cond_gt = None;
    if let Some(c) = cond {
        let mut r = 0;
        while r < c.len() && c[r] == b' ' { r += 1; }
        debug_assert!(c[r..].starts_with(b"acc"));
        r += 3;
        while r < c.len() && c[r] == b' ' { r += 1; }
        let op = c[r];
        r += 1;
        while r < c.len() && c[r] == b' ' { r += 1; }
        let num = parse_int(&c[r..]);
        if op == b'<' {
            cond_lt = Some(num);
        } else {
            cond_gt = Some(num);
        }
    }

    Instruction { is_add, value, cond_lt, cond_gt }
}

/// Run the logistics software starting with accumulator 2026 and return final value.
pub fn part_one(input: &str) -> i64 {
    let bytes = input.as_bytes();
    let mut acc: i64 = 2026;
    let mut i = 0;

    while i < bytes.len() {
        // Extract line (handle \r\n and skip blank lines)
        let line_start = i;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        let mut line_end = i;
        i += 1;
        if line_end > line_start && bytes[line_end - 1] == b'\r' {
            line_end -= 1;
        }
        if line_end == line_start { continue; }

        let ins = parse_instruction(&bytes[line_start..line_end]);

        // Apply condition check
        if let Some(lt) = ins.cond_lt {
            if acc >= lt { continue; }
        }
        if let Some(gt) = ins.cond_gt {
            if acc <= gt { continue; }
        }

        // Execute instruction
        acc = if ins.is_add {
            acc.wrapping_add(ins.value)
        } else {
            ins.value.wrapping_sub(acc)
        };
    }

    acc
}


/// A disjoint, sorted list of inclusive integer intervals [lo, hi].
type Intervals = Vec<(i64, i64)>;

/// Merge overlapping/adjacent intervals into a sorted, disjoint list.
#[inline]
fn merge_intervals(mut ivs: Intervals) -> Intervals {
    if ivs.is_empty() { return ivs; }
    
    ivs.sort_unstable();
    let mut result: Intervals = Vec::with_capacity(ivs.len());
    result.push(ivs[0]);
    
    for &(lo, hi) in &ivs[1..] {
        let last = result.last_mut().unwrap();
        // Join if adjacent or overlapping
        if lo <= last.1.wrapping_add(1) {
            if hi > last.1 { last.1 = hi; }
        } else {
            result.push((lo, hi));
        }
    }
    
    result
}

/// Count every starting accumulator value that produces final value 2026.
///
/// Uses backward interval propagation: maintains a set of target accumulator
/// values as merged intervals, working backwards through instructions.
pub fn part_two(input: &str) -> i64 {
    // Parse all instructions using byte-level parsing for speed
    let bytes = input.as_bytes();
    let mut instructions: Vec<Instruction> = Vec::new();
    let mut i = 0;
    
    while i < bytes.len() {
        // Extract line (handle \r\n and skip blank lines)
        let line_start = i;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        let mut line_end = i;
        i += 1;
        if line_end > line_start && bytes[line_end - 1] == b'\r' {
            line_end -= 1;
        }
        if line_end == line_start { continue; }
        
        instructions.push(parse_instruction(&bytes[line_start..line_end]));
    }

    // Start with target set {2026}
    let mut targets: Intervals = vec![(2026, 2026)];

    // Walk backwards through instructions
    for ins in instructions.iter().rev() {
        let mut next_targets: Intervals = Vec::with_capacity(targets.len() * 2);
        
        for &(lo, hi) in &targets {
            // Compute preimage under this instruction (assuming it executes)
            let (plo, phi) = if ins.is_add {
                // a' = a + value  =>  a = a' - value
                (lo.wrapping_sub(ins.value), hi.wrapping_sub(ins.value))
            } else {
                // a' = value - a  =>  a = value - a'  (order reverses)
                (ins.value.wrapping_sub(hi), ins.value.wrapping_sub(lo))
            };

            // Add preimage based on condition
            match (ins.cond_lt, ins.cond_gt) {
                (None, None) => {
                    // Unconditional: add the execution preimage
                    next_targets.push((plo, phi));
                }
                (Some(lt), None) => {
                    // Executes when a < lt; skips when a >= lt
                    // Execution path: preimage restricted to a < lt
                    let exec_hi = phi.min(lt.wrapping_sub(1));
                    if plo <= exec_hi {
                        next_targets.push((plo, exec_hi));
                    }
                    // Skip path: identity [lo, hi] where a >= lt
                    let skip_lo = lo.max(lt);
                    if skip_lo <= hi {
                        next_targets.push((skip_lo, hi));
                    }
                }
                (None, Some(gt)) => {
                    // Executes when a > gt; skips when a <= gt
                    // Execution path: preimage restricted to a > gt
                    let exec_lo = plo.max(gt.wrapping_add(1));
                    if exec_lo <= phi {
                        next_targets.push((exec_lo, phi));
                    }
                    // Skip path: identity [lo, hi] where a <= gt
                    let skip_hi = hi.min(gt);
                    if lo <= skip_hi {
                        next_targets.push((lo, skip_hi));
                    }
                }
                _ => unreachable!("both conditions set")
            }
        }
        
        targets = merge_intervals(next_targets);
    }

    // Sum sizes of all intervals
    targets.iter().map(|&(lo, hi)| hi.wrapping_sub(lo).wrapping_add(1)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(11, 1);
        assert_eq!(part_one(&input1), 3545);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(11, 2);
        assert_eq!(part_two(&input2), 40);
    }

    #[test]
    fn real_input_part_two() {
        let input = crate::read_input(11, 2);
        assert_eq!(part_two(&input), 144_549_295_777_798);
    }
}