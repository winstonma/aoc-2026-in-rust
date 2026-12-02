use std::fs;

pub mod day01;
// pub mod day02;
// pub mod day03;
// pub mod day04;
// pub mod day05;
// pub mod day06;
// pub mod day07;
// pub mod day08;
// pub mod day09;
// pub mod day10;
// pub mod day11;
// pub mod day12;

pub fn read_as_string(day: u8, filename: &str, part: u8) -> String {
    let filename =
        format!("inputs/{:02}-{}-part{:01}.txt", day, filename, part);
    fs::read_to_string(filename).unwrap()
}

pub fn read_as_string_safe(
    day: u8,
    filename: &str,
    part: u8,
) -> Option<String> {
    let filename =
        format!("inputs/{:02}-{}-part{:01}.txt", day, filename, part);
    fs::read_to_string(filename).ok()
}

pub fn read_input(day: u8, part: u8) -> String {
    read_as_string(day, "input", part)
}
pub fn read_example(day: u8, part: u8) -> String {
    read_as_string(day, "example", part)
}
