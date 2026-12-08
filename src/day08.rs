/// Parameters for the string extension algorithm.
struct Params {
    seed: Vec<char>,
    password_start: u64, // 1-indexed position of the first password letter
    password_length: usize,
}

fn parse(input: &str) -> Params {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for line in input.lines() {
        if let Some(value) = line.strip_prefix("Seed:") {
            seed = Some(value.trim().chars().collect());
        } else if let Some(value) = line.strip_prefix("Password start:") {
            password_start = Some(value.trim().parse().unwrap());
        } else if let Some(value) = line.strip_prefix("Password length:") {
            password_length = Some(value.trim().parse().unwrap());
        }
    }

    Params {
        seed: seed.expect("missing Seed"),
        password_start: password_start.expect("missing Password start"),
        password_length: password_length.expect("missing Password length"),
    }
}

/// Length of the extended string after step N (seed plus steps 1..=N).
fn length_after(seed_len: usize, n: u64) -> u64 {
    seed_len as u64 + n * (n + 1) / 2
}

/// Smallest N with `length_after(seed_len, N) > target`, i.e. the first step
/// whose string contains 0-indexed position `target`.
fn step_reaching(seed_len: usize, target: u64) -> u64 {
    // Solve seed_len + N*(N+1)/2 > target for N via the quadratic formula,
    // then correct for floating-point rounding.
    if target < seed_len as u64 {
        return 0; // position is already within the seed
    }
    let need = (target + 1 - seed_len as u64) as f64;
    let mut n = ((1.0 + (1.0 + 8.0 * need).sqrt()) / 2.0).ceil() as u64;
    while length_after(seed_len, n) <= target {
        n += 1;
    }
    n
}

/// Largest K such that position `pos` lies in the part of the step-K string
/// that step K did NOT append (i.e. pos < length_after(K) - K), or 0 if no
/// such step exists. Assumes pos >= seed_len.
///
/// Step K's appended tail starts at length_after(K) - K = seed_len +
/// K*(K-1)/2, so we need the largest K with K*(K-1)/2 <= pos - seed_len.
fn last_unaffected_step(seed_len: usize, pos: u64) -> u64 {
    let diff = pos.saturating_sub(seed_len as u64);
    // Solve K*(K-1)/2 <= diff via the quadratic formula, then correct for
    // floating-point rounding.
    let mut k = ((1.0 + (1.0 + 8.0 * diff as f64).sqrt()) / 2.0).floor() as u64;
    while length_after(seed_len, k + 1).saturating_sub(k + 1) <= pos {
        k += 1;
    }
    while k > 0 && length_after(seed_len, k).saturating_sub(k) > pos {
        k -= 1;
    }
    k
}

/// Character at 0-indexed position `pos` in the final extended string.
///
/// At step N the appended block is the reverse of s[N-1..2N-1], so the last
/// N characters of the step-N string are that reversal: a position p inside
/// that tail originated at old position N + L - 2 - p one step earlier (L =
/// length after step N). All other positions are unchanged.
///
/// Invariant: `n` is the largest step whose appended block could still
/// contain `pos`. If `pos` is outside that block, every step below n leaves
/// it untouched too (tails only grow), so we skip directly to the last step
/// that could affect it instead of iterating one step at a time.
fn char_at(params: &Params, pos: u64) -> char {
    let seed_len = params.seed.len();
    let mut pos = pos;
    let mut n = step_reaching(seed_len, pos);

    while n >= 1 {
        if pos >= length_after(seed_len, n) - n {
            // `pos` lies in the block appended at step N; map it back.
            pos = n + length_after(seed_len, n) - 2 - pos;
            n -= 1;
        } else {
            // `pos` is in the untouched part: jump to the last step that
            // could still move it.
            n = last_unaffected_step(seed_len, pos);
        }
    }

    params.seed[pos as usize]
}

/// Extract the password starting at 1-indexed position `start`.
fn password(params: &Params, start: u64) -> String {
    (0..params.password_length)
        .map(|i| char_at(params, start - 1 + i as u64))
        .collect()
}

// Function to extract the password from the extended string
pub fn part_one(input: &str) -> String {
    let params = parse(input);
    password(&params, params.password_start)
}

// Function to extract the password with an extra 10^14 added to the start
pub fn part_two(input: &str) -> String {
    const EXTRA: u64 = 100_000_000_000_000;

    let params = parse(input);
    password(&params, params.password_start + EXTRA)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(8, 1);
        assert_eq!(part_one(&input1), "dceacbed");
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(8, 2);
        assert_eq!(part_two(&input2), "edebcaac");
    }
}
