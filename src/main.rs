use std::env;
use std::time::SystemTime;

// Macro to define puzzle solutions, simplifying the main function.
macro_rules! puzzle {
    ($mod:ident, $title:expr) => {
        (
            $title,
            |input| {
                aoc::$mod::part_one(input).to_string()
            },
            |input| {
                aoc::$mod::part_two(input).to_string()
            },
        )
    };
}

// Type alias for the solver function, improving code clarity.
type SolverFn = fn(&str) -> String;

fn main() {
    // A vector of puzzle definitions, containing the title and solver functions for each day.
    let puzzles: Vec<(&str, SolverFn, SolverFn)> = vec![
        puzzle!(day01, "Secret Entrance"),
        puzzle!(day02, "Gift Shop"),
        puzzle!(day03, "Lobby"),
        puzzle!(day04, "Printing Department"),
        puzzle!(day05, "Cafeteria"),
        // puzzle!(day06, "Guard Gallivant"),
        // puzzle!(day07, "Bridge Repair"),
        // puzzle!(day08, "Resonant Collinearity"),
        // puzzle!(day09, "Disk Fragmenter"),
        // puzzle!(day10, "Hoof It"),
        // puzzle!(day11, "Plutonian Pebbles"),
        // puzzle!(day12, "Garden Groups"),
    ];

    // Determine the filename based on command-line arguments.
    let filename = match env::args().find(|a| a == "--example") {
        None => "input",
        Some(_) => "example",
    };

    // Check if the user wants to see execution times.
    let show_time = env::args().any(|a| a == "--time");

    // Collect the days to run from command-line arguments.
    let mut days: Vec<usize> = env::args()
        .filter_map(|a| a.parse().ok())
        .collect();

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
fn run_day(
    puzzles: &Vec<(&str, SolverFn, SolverFn)>, // Vector of puzzle definitions.
    filename: &str,                           // Filename for the input.
    show_time: bool,                          // Flag to display execution times.
    day: usize,                               // The day to run.
) {
    let (title, part1, part2) = puzzles[day - 1]; // Get the title and solver functions for the day.

    // Try to read both parts, fallback to part 1 if part 2 doesn't exist
    let input1 = aoc::read_as_string(day as u8, filename, 1);
    let input2 = aoc::read_as_string_safe(day as u8, filename, 2).unwrap_or_else(|| input1.clone());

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
