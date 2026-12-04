// Updated by `just new`.
mod day01;
mod day02;
mod day03;
mod day04;

#[rustfmt::skip]
pub const DAYS: &[u8] = &[1, 2, 3, 4, ];

pub fn run(day: u8, input: &str, iterations: std::num::NonZeroU32) -> [crate::Part; 2] {
    match day {
        1 => day01::run(input, iterations),
        2 => day02::run(input, iterations),
        3 => day03::run(input, iterations),
        4 => day04::run(input, iterations),
        _ => panic!("Day {day:02} is not registered"),
    }
}
