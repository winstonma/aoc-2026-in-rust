// Function to calculate the number of times the dial points at 0 after rotations
pub fn part_one(input: &str) -> i32 {
    1
}

// Function to calculate the number of times the dial points at 0 during or after any rotation
pub fn part_two(input: &str) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_example;

    #[test]
    fn example_part_one() {
        let input1 = read_example(11, 1);
        assert_eq!(part_one(&input1), 1);
    }

    #[test]
    fn example_part_two() {
        let input2 = read_example(11, 2);
        assert_eq!(part_two(&input2), 1);
    }
}
