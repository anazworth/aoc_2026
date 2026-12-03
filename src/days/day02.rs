use std::hint::black_box;
use std::num::NonZeroU32;

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    program: &'input str,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        Self {
            _input: input,
            program: input.trim(),
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut sum = 0;
        let mut current = 'r';

        let program = self.program.chars();
        for next in program {
            sum += calc_distance(current, next);
            current = next;
        }
        Some(sum)
    }

    fn part2(&self) -> Option<i64> {
        let mut sum = 0;
        let mut colors: Vec<char> = self.program.chars().collect();

        colors.sort_unstable_by_key(|&color| match color {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("unexpected color: {color}"),
        });

        let mut current = 'r';
        for next in colors {
            sum += calc_distance(current, next);
            current = next;
        }
        Some(sum)
    }
}

fn color_to_num(color: char) -> i64 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected color: {color}"),
    }
}

fn calc_distance(start: char, end: char) -> i64 {
    let x = color_to_num(end) - color_to_num(start);
    if x > 0 { x } else { x + 6 }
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

    #[test]
    fn part1_example() {
        assert_eq!(Day::new("obbvb").part1(), Some(16));
        assert_eq!(Day::new("roygbv").part1(), Some(11));
        assert_eq!(Day::new("vbgyor").part1(), Some(30));
        assert_eq!(Day::new("vvvvvv").part1(), Some(35));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new("rybryb").part2(), Some(32));
        assert_eq!(Day::new("vrvbvg").part2(), Some(33));
        assert_eq!(Day::new("groovyyoyo").part2(), Some(55));
        assert_eq!(Day::new("roygbvroygbvroygbv").part2(), Some(103));
    }
}
