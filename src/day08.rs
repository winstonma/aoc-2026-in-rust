/// Parameters for the string extension algorithm.
struct Params {
    seed: String,
    password_start: u64, // 1-indexed position of the first password letter
    password_length: usize,
}

fn parse(input: &str) -> Params {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for line in input.lines() {
        if let Some(value) = line.strip_prefix("Seed:") {
            seed = Some(value.trim().to_string());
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

/// Length of the extended string after step N (0-indexed seed included).
fn length_after(seed_len: usize, n: u64) -> u64 {
    seed_len as u64 + n * (n + 1) / 2
}



/// Smallest N such that the extended string contains 0-indexed position
/// `target`. Solves seed_len + N*(N+1)/2 > target in closed form so huge
/// targets stay cheap; the final loop corrects any floating-point rounding.
fn step_reaching(seed_len: usize, target: u64) -> u64 {
    let need = (target + 1 - seed_len as u64) as f64;
    if need <= 0.0 {
        return 0;
    }
    // N >= (-1 + sqrt(1 + 8*need)) / 2, rounded up.
    let mut n = ((1.0 + (1.0 + 8.0 * need).sqrt()) / 2.0).ceil() as u64;
    while length_after(seed_len, n) <= target {
        n += 1;
    }
    n
}

/// Character at 0-indexed position `pos` in the final extended string,
/// computed by walking the position backwards through every step.
///
/// At step N the appended block is the reverse of s[N-1..2N-1], so the last
/// N characters of the step-N string are that reversal. A position p inside
/// that tail therefore originated at old position N + L - 2 - p one step
/// earlier (L = length after step N); all other positions are unchanged.
///
/// Optimization: when p is NOT in the tail of step N, it also won't be in
/// the tail of any earlier step k < N (since tails grow). So we can skip
/// directly to the largest k where p first enters a tail, rather than
/// iterating one step at a time.
fn char_at(seed: &str, pos: u64) -> char {
    let seed_len = seed.len();
    let mut pos = pos;
    let mut n = step_reaching(seed_len, pos);

    while n >= 1 {
        let len_n = length_after(seed_len, n);

        if pos >= len_n - n {
            // Position lies in the block appended at step N; map it back.
            pos = n + len_n - 2 - pos;
            n -= 1;
        } else {
            // Position is in the old part. Find the largest k < n where
            // length_after(k) - k <= pos (i.e., step k's tail starts at or
            // before pos). Steps k+1..n-1 don't affect pos, so skip them.
            // Solve: seed_len + k*(k+1)/2 - k <= pos  =>  k*(k-1)/2 <= pos - seed_len
            let diff = pos.saturating_sub(seed_len as u64);
            // k*(k-1)/2 <= diff  =>  k <= (1 + sqrt(1 + 8*diff)) / 2
            let mut k = ((1.0 + (1.0 + 8.0 * diff as f64).sqrt()) / 2.0).floor() as u64;
            // Correct for floating-point rounding.
            while length_after(seed_len, k + 1) - (k + 1) <= pos {
                k += 1;
            }
            while k >= 1 && length_after(seed_len, k) - k > pos {
                k -= 1;
            }
            n = k;
        }
    }

    seed.chars()
        .nth(pos as usize)
        .expect("position must be within the seed")
}

/// Extract the password starting at `start` (1-indexed).
fn password(params: &Params, start: u64) -> String {
    (0..params.password_length as u64)
        .map(|i| char_at(&params.seed, start - 1 + i))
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