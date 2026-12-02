/// Parses IDs from input and returns the product of the three with the
/// smallest absolute frequency ranking.
///
/// `by_frequency` orders pairs for sorting; passing `Ord::then` keeps the
/// original order for ties while `Reverse` flips it to most-common-first.
fn product_of_extremes(input: &str, by_frequency: impl Fn(&(i64, usize), &(i64, usize)) -> std::cmp::Ordering) -> i64 {
    use std::collections::HashMap;

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let id: i64 = line.trim().parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, usize)> = counts.into_iter().collect();
    pairs.sort_by(by_frequency);

    pairs.iter().take(3).map(|(id, _)| *id).product()
}

/// Product of the three most common IDs in the list.
pub fn part_one(input: &str) -> i64 {
    product_of_extremes(input, |&(_, a), &(_, b)| b.cmp(&a))
}

/// Product of the three least common IDs in the list.
pub fn part_two(input: &str) -> i64 {
    product_of_extremes(input, |&(_, a), &(_, b)| a.cmp(&b))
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
