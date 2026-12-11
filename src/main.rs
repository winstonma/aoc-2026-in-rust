use std::env;
use std::time::SystemTime;

// Trait for puzzle results that can be converted to string
trait PuzzleResult {
    fn to_puzzle_string(&self) -> String;
}

impl PuzzleResult for i32 {
    fn to_puzzle_string(&self) -> String {
        self.to_string()
    }
}

impl PuzzleResult for i64 {
    fn to_puzzle_string(&self) -> String {
        self.to_string()
    }
}

impl PuzzleResult for String {
    fn to_puzzle_string(&self) -> String {
        self.clone()
    }
}

impl PuzzleResult for (i32, i32) {
    fn to_puzzle_string(&self) -> String {
        format!("({}, {})", self.0, self.1)
    }
}

// Macro to define puzzle solutions, simplifying the main function.
macro_rules! puzzle {
    ($mod:ident, $title:expr) => {
        (
            $title,
            |input| aoc::$mod::part_one(input).to_puzzle_string(),
            |input| aoc::$mod::part_two(input).to_puzzle_string(),
        )
    };
}

// Type alias for the solver function, improving code clarity.
type SolverFn = fn(&str) -> String;

fn main() {
    // A vector of puzzle definitions, containing the title and solver functions for each day.
    let puzzles: Vec<(&str, SolverFn, SolverFn)> = vec![
        puzzle!(day01, "Dusty Shed"),
        puzzle!(day02, "Fulminating Farmland"),
        puzzle!(day03, "Foggy Forest"),
        puzzle!(day04, "Perilous Pier"),
        puzzle!(day05, "Rhythmic Factory"),
        puzzle!(day06, "Obscured Airfield"),
        puzzle!(day07, "Lava Flows"),
        puzzle!(day08, "Word Pass"),
        puzzle!(day09, "Peaceful Parlor"),
        puzzle!(day10, "Icy Expanse"),
        puzzle!(day11, "Sprawling Warehouse"),
        // puzzle!(day12, "Christmas Tree Farm"),
    ];

    // Determine the filename based on command-line arguments.
    let filename = match env::args().find(|a| a == "--example") {
        None => "input",
        Some(_) => "example",
    };

    // Check if the user wants to see execution times.
    let show_time = env::args().any(|a| a == "--time");

    // Collect the days to run from command-line arguments.
    let mut days: Vec<usize> =
        env::args().filter_map(|a| a.parse().ok()).collect();

    // If no days are provided, run all puzzles.
    if days.is_empty() {
        days = (1..=puzzles.len()).collect();
    }

    // Iterate over the specified days and run the corresponding puzzle.
    for day in days {
        run_day(&puzzles, filename, show_time, day);
    }
}

// Function to run a specific day's puzzle.
// Changed &Vec to &[] to follow Clippy's recommendation (clippy::ptr_arg).
fn run_day(
    puzzles: &[(&str, SolverFn, SolverFn)], // Slice of puzzle definitions.
    filename: &str,                         // Filename for the input.
    show_time: bool, // Flag to display execution times.
    day: usize,      // The day to run.
) {
    let (title, part1, part2) = puzzles[day - 1]; // Get the title and solver functions for the day.

    // Try to read both parts, fallback to part 1 if part 2 doesn't exist
    let input1 = aoc::read_as_string(day as u8, filename, 1);
    let input2 = aoc::read_as_string_safe(day as u8, filename, 2)
        .unwrap_or_else(|| input1.clone());

    println!("--- Day {}: {} ---", day, title); // Print the day and title.

    // Run and print Part One.
    let t0 = SystemTime::now();
    println!("Part One: {}", part1(&input1));
    let t1 = SystemTime::now();

    // Run and print Part Two.
    println!("Part Two: {}", part2(&input2));
    let t2 = SystemTime::now();

    // Print execution times if requested.
    if show_time {
        let d1 = t1.duration_since(t0).unwrap_or_default();
        let d2 = t2.duration_since(t1).unwrap_or_default();
        println!("Duration: {:?}", (d1, d2));
    }

    println!();
}
