use std::num::NonZeroU32;
use std::{collections::HashMap, hint::black_box};

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    sorted_ids: Vec<i64>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        let mut seen: HashMap<i64, i64> = HashMap::new();

        for num in input.lines().map(|x| x.parse::<i64>().unwrap()) {
            *seen.entry(num).or_insert(0) += 1;
        }

        let mut seen: Vec<(&i64, &i64)> = seen.iter().collect();
        seen.sort_unstable_by_key(|&(a, b)| (b, a));

        Self {
            _input: input,
            sorted_ids: seen.iter().map(|x| *x.0).collect(),
        }
    }

    fn part1(&self) -> Option<i64> {
        let [.., a, b, c] = self.sorted_ids.as_slice() else {
            return None;
        };
        Some(a * b * c)
    }

    fn part2(&self) -> Option<i64> {
        let [a, b, c, ..] = self.sorted_ids.as_slice() else {
            return None;
        };
        Some(a * b * c)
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
