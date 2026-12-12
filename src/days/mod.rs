// Updated by `just new`.
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;

#[rustfmt::skip]
pub const DAYS: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, ];

pub fn run(day: u8, input: &str, iterations: std::num::NonZeroU32) -> [crate::Part; 2] {
    match day {
        1 => day01::run(input, iterations),
        2 => day02::run(input, iterations),
        3 => day03::run(input, iterations),
        4 => day04::run(input, iterations),
        5 => day05::run(input, iterations),
        6 => day06::run(input, iterations),
        7 => day07::run(input, iterations),
        8 => day08::run(input, iterations),
        9 => day09::run(input, iterations),
        10 => day10::run(input, iterations),
        _ => panic!("Day {day:02} is not registered"),
    }
}
