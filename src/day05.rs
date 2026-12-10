use rustc_hash::FxHashSet;

// Parse one button like `[9]`, `[*9]`, `[/2]`, `[1->9]`, `[oct]`, `[bksp]`.
#[derive(Clone, Copy, Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    // `from`/`to` as decimal digit bytes (most significant first), e.g. Replace(1,9):
    // from = [b'1'], to = [b'9']. Precomputed at parse time.
    Replace([u8; 9], usize, [u8; 9], usize),
    Oct,
    Bksp,
}

/// Build a most-significant-first decimal byte array from a parsed integer.
#[inline]
fn int_to_digits_bytes(v: i64, buf: &mut [u8; 9]) -> usize {
    let s = v.to_string();
    let bytes = s.as_bytes();
    let n = bytes.len();
    buf[..n].copy_from_slice(&bytes[..n]);
    buf[n..].fill(0);
    n
}

fn parse_button(token: &str) -> Button {
    let token = token.trim();
    let inner = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .expect("}");
    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ => {
            if let Some((a, b)) = inner.split_once("->") {
                let mut fab = [0u8; 9];
                let mut dbb = [0u8; 9];
                let fa = int_to_digits_bytes(a.trim().parse().unwrap(), &mut fab);
                let fb = int_to_digits_bytes(b.trim().parse().unwrap(), &mut dbb);
                Button::Replace(fab, fa, dbb, fb)
            } else if let Some(rest) = inner.strip_prefix('*') {
                Button::Multiply(rest.trim().parse().unwrap())
            } else if let Some(rest) = inner.strip_prefix('/') {
                Button::Divide(rest.trim().parse().unwrap())
            } else {
                Button::Append(inner.parse().unwrap())
            }
        }
    }
}

/// Extract the decimal digits of a non-negative value, most significant first,
/// into a stack-allocated buffer. Returns the number of filled entries.
#[inline]
fn digits_msf(v: i64, buf: &mut [u8]) -> usize {
    if v == 0 {
        buf[0] = b'0';
        return 1;
    }
    let mut tmp = v;
    let mut n = 0;
    while tmp > 0 {
        buf[n] = ((tmp % 10) as u8) + b'0';
        tmp /= 10;
        n += 1;
    }
    // `buf[0..n]` is least-significant-first; reverse in place.
    buf[..n].reverse();
    n
}

/// Reconstruct a value from decimal digit chars stored most-significant-first in
/// `digits[..n]` (which must be non-empty). Returns `None` if it overflows i64.
#[inline]
fn from_digits(digits: &[u8]) -> i64 {
    let mut v: i64 = 0;
    for &d in digits {
        v = v * 10 + (d - b'0') as i64;
    }
    v
}

/// Apply a button to `value` (allocation-free).
#[inline]
fn apply(button: Button, value: i64) -> i64 {
    match button {
        Button::Append(a) => {
            if value == 0 {
                a
            } else {
                value * 10 + a
            }
        }
        Button::Multiply(a) => value * a,
        Button::Divide(a) => value / a,
        Button::Bksp => {
            if value == 0 {
                0
            } else {
                value / 10
            }
        }
        Button::Replace(fa, na, fb, nb) => {
            // Work on the decimal digits of `value` directly (no heap strings).
            let mut buf = [0u8; 19];
            let n = digits_msf(value, &mut buf);
            // Token-replace occurrences of `fa[..na]` with `fb[..nb]`.
            let mut out = [0u8; 19];
            let mut m = 0;
            let mut i = 0;
            while i < n {
                if i + na <= n && buf[i..i + na] == fa[..na] {
                    for &c in &fb[..nb] {
                        out[m] = c;
                        m += 1;
                    }
                    i += na;
                } else {
                    out[m] = buf[i];
                    m += 1;
                    i += 1;
                }
            }
            from_digits(&out[..m])
        }
        Button::Oct => {
            // Octal digits, most significant first, into a stack buffer.
            let mut buf = [0u8; 22]; // 64-bit values need at most 21 octal digits
            if value == 0 {
                return 0;
            }
            let mut tmp = value;
            let mut n = 0;
            while tmp > 0 {
                buf[n] = ((tmp % 8) as u8) + b'0';
                tmp /= 8;
                n += 1;
            }
            buf[..n].reverse();
            // The octal representation is read back as a decimal number.
            from_digits(&buf[..n])
        }
    }
}

fn reachable(buttons: &[Button]) -> i64 {
    // BFS/DFS over states with at most 3 presses.
    let mut reached = FxHashSet::default();
    reached.insert(0i64);
    // frontier: (value, presses_used)
    let mut frontier: Vec<i64> = vec![0];
    for _press in 0..3 {
        let mut next = Vec::new();
        for &value in &frontier {
            for &button in buttons {
                let v = apply(button, value);
                if reached.insert(v) {
                    next.push(v);
                }
            }
        }
        frontier = next;
    }
    reached.iter().copied().sum()
}

// Function to calculate the sum of all numbers reachable with at most three button presses.
pub fn part_one(input: &str) -> i64 {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let buttons: Vec<Button> = tokens.iter().map(|t| parse_button(t)).collect();
    reachable(&buttons)
}

fn reachable_any(buttons: &[Button]) -> i64 {
    // Unlimited presses, but the screen holds at most four digits (0..=9999).
    // Any button that would produce a value > 9999 does nothing.
    let mut reached = vec![false; 10000];
    reached[0] = true;
    // Worklist of values whose successors still need to be explored.
    let mut stack = vec![0i64];
    while let Some(value) = stack.pop() {
        for &button in buttons {
            let v = apply(button, value);
            // Safety feature: a button that would exceed four digits does nothing.
            if v > 9999 {
                continue;
            }
            if !reached[v as usize] {
                reached[v as usize] = true;
                stack.push(v);
            }
        }
    }
    reached.iter().enumerate().map(|(v, &r)| if r { v as i64 } else { 0 }).sum()
}

// Function to calculate the sum of every number reachable in any number of button presses
// (with the four-digit display limit enforced).
pub fn part_two(input: &str) -> i64 {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    let buttons: Vec<Button> = tokens.iter().map(|t| parse_button(t)).collect();
    reachable_any(&buttons)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(5, 1);
        assert_eq!(part_one(&input1), 4268);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(5, 2);
        assert_eq!(part_two(&input2), 35332647);
    }
}
