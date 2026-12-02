use std::num::NonZeroU32;
use std::{collections::HashMap, hint::black_box};

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    input: Vec<i32>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        Self {
            _input: input,
            input: input.lines().map(|x| x.parse::<i32>().unwrap()).collect(),
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut seen: HashMap<i32, i32> = HashMap::new();

        for &num in &self.input {
            *seen.entry(num).or_insert(0) += 1;
        }
        let mut seen: Vec<(&i32, &i32)> = seen.iter().collect();
        seen.sort_by(|a, b| b.1.cmp(a.1));
        let result = seen.first()?.0 * seen.get(1)?.0 * seen.get(2)?.0;
        Some(result as i64)
    }

    fn part2(&self) -> Option<i64> {
        let mut seen: HashMap<i32, i32> = HashMap::new();

        for &num in &self.input {
            *seen.entry(num).or_insert(0) += 1;
        }
        let mut seen: Vec<(&i32, &i32)> = seen.iter().collect();
        seen.sort_by(|a, b| b.1.cmp(a.1));
        let result = seen.pop()?.0 * seen.pop()?.0 * seen.pop()?.0;
        Some(result as i64)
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
    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(186276));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2(), Some(193050));
    }
}
