use rustc_hash::{FxBuildHasher, FxHashMap};

/// Product of the three IDs ranked first by frequency (descending if
/// `most_common`, ascending otherwise), with ties broken by ascending ID.
fn product_of_top3(input: &str, most_common: bool) -> i64 {
    let mut counts: FxHashMap<i64, u32> =
        FxHashMap::with_capacity_and_hasher(input.len() / 8, FxBuildHasher);
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: i64 = line.parse().expect("invalid ID");
        *counts.entry(id).or_default() += 1;
    }

    let mut pairs: Vec<(i64, u32)> = counts.into_iter().collect();
    assert!(pairs.len() >= 3, "need at least three distinct IDs");

    // Smaller key = ranked earlier. IDs are unique, so keys never tie.
    let key = |&(id, c): &(i64, u32)| {
        let freq = if most_common { -(c as i64) } else { c as i64 };
        (freq, id)
    };
    pairs.select_nth_unstable_by_key(2, key);

    pairs[..3].iter().map(|&(id, _)| id).product()
}

/// Product of the three most common IDs in the list.
pub fn part_one(input: &str) -> i64 {
    product_of_top3(input, true)
}

/// Product of the three least common IDs in the list.
pub fn part_two(input: &str) -> i64 {
    product_of_top3(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(1, 1);
        assert_eq!(part_one(&input1), 186276);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(1, 2);
        assert_eq!(part_two(&input2), 193050);
    }
}
