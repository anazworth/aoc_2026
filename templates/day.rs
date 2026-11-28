use std::hint::black_box;
use std::num::NonZeroU32;

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        Self { _input: input }
    }

    fn part1(&self) -> Option<i64> {
        None
    }

    fn part2(&self) -> Option<i64> {
        None
    }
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
    const EXAMPLE: &str = "";

    #[test]
    #[ignore = "fill in the official part 1 example and answer"]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(0));
    }

    #[test]
    #[ignore = "fill in the official part 2 example and answer"]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2(), Some(0));
    }
}
