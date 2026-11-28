// Updated by `just new`.
mod day01;

#[rustfmt::skip]
pub const DAYS: &[u8] = &[1, ];

pub fn run(day: u8, input: &str, iterations: std::num::NonZeroU32) -> [crate::Part; 2] {
    match day {
        1 => day01::run(input, iterations),
        _ => panic!("Day {day:02} is not registered"),
    }
}
