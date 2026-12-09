use std::num::NonZeroU32;
use std::{hint::black_box, sync::LazyLock};

use regex::Regex;

use crate::{Part, time};

struct Day<'input> {
    seed: &'input str,
    password_start: usize,
    password_length: usize,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        static INPUT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"\ASeed: ([a-z]+)\r?\nPassword start: (\d+)\r?\nPassword length: (\d+)\s*\z",
            )
            .unwrap()
        });

        let caps = INPUT.captures(input).expect("invalid day 8 input");

        Self {
            seed: caps.get(1).unwrap().as_str(),
            password_start: caps[2].parse().unwrap(),
            password_length: caps[3].parse().unwrap(),
        }
    }

    fn part1(&self) -> Option<String> {
        Some(find_password(
            self.seed.to_string(),
            self.password_start,
            self.password_length,
        ))
    }

    fn part2(&self) -> Option<String> {
        Some(find_password(
            self.seed.to_string(),
            self.password_start + 100000000000000,
            self.password_length,
        ))
    }
}

fn find_password(seed: String, start: usize, length: usize) -> String {
    let target_size = start + length;
    let mut seed: Vec<char> = seed.chars().collect();
    seed.insert(0, '0');
    let mut current_index = 1;
    let mut current_size = 1;

    while seed.len() < target_size + 1 {
        let mut to_add = seed[current_index..current_index + current_size].to_vec();
        to_add.reverse();
        seed.append(&mut to_add);
        current_index += 1;
        current_size += 1;
    }

    seed[start..start + length].iter().collect()
}

pub fn run(input: &str, iterations: NonZeroU32) -> [Part; 2] {
    let day = Day::new(input);
    [
        time(iterations, || black_box(&day).part1()),
        time(iterations, || black_box(&day).part2()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fill these in when the puzzle unlocks, then enable each test.
    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1().as_deref(), Some("dceacbed"));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2().as_deref(), Some("edebcaac"));
    }
}
