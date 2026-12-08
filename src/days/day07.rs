use std::collections::HashMap;
use std::hint::black_box;
use std::num::NonZeroU32;
use std::sync::LazyLock;

use regex::Regex;
use z3::ast::{Bool, Real};
use z3::{SatResult, Solver};

use crate::{Part, time};

type Position = (Real, Real);

struct Day {
    shovel: Option<Position>,
    x: Option<Position>,
}

impl Day {
    fn new(input: &str) -> Self {
        static AT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^([A-Z]+) is at ([+-]?\d+),([+-]?\d+)$").unwrap());
        static FROM: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$").unwrap()
        });
        static BETWEEN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());
        let solver = Solver::new();
        let mut locations = HashMap::new();
        let mut location = |name| {
            locations
                .entry(name)
                .or_insert_with(|| {
                    (
                        Real::new_const(format!("{name}_x")),
                        Real::new_const(format!("{name}_y")),
                    )
                })
                .clone()
        };
        let number =
            |value: &str| Real::from_rational_str(value.trim_start_matches('+'), "1").unwrap();
        for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
            if let Some(caps) = AT.captures(line) {
                let (x, y) = location(caps.get(1).unwrap().as_str());
                solver.assert(x.eq(number(&caps[2])));
                solver.assert(y.eq(number(&caps[3])));
            } else if let Some(caps) = FROM.captures(line) {
                let (x, y) = location(caps.get(1).unwrap().as_str());
                let (from_x, from_y) = location(caps.get(4).unwrap().as_str());
                solver.assert(x.eq(&from_x + number(&caps[2])));
                solver.assert(y.eq(&from_y + number(&caps[3])));
            } else if let Some(caps) = BETWEEN.captures(line) {
                let (x, y) = location(caps.get(1).unwrap().as_str());
                let (left_x, left_y) = location(caps.get(2).unwrap().as_str());
                let (right_x, right_y) = location(caps.get(3).unwrap().as_str());
                let two = Real::from_rational(2, 1);
                solver.assert((&x * &two).eq(&left_x + &right_x));
                solver.assert((&y * &two).eq(&left_y + &right_y));
            } else {
                panic!("unrecognized location instruction: {line}");
            }
        }
        let [shovel, x] = Self::solve(&solver, &locations).expect("location solving failed");
        Self { shovel, x }
    }

    fn solve(
        solver: &Solver,
        locations: &HashMap<&str, Position>,
    ) -> Result<[Option<Position>; 2], String> {
        match solver.check() {
            SatResult::Unsat => return Err("location instructions contradict each other".into()),
            SatResult::Unknown => return Err("Z3 could not solve the location instructions".into()),
            SatResult::Sat => {}
        }
        let model = solver.get_model().unwrap();
        let mut solved = [None, None];
        for (index, name) in ["SHOVEL", "X"].into_iter().enumerate() {
            let Some((x, y)) = locations.get(name) else {
                continue;
            };
            let value_x = model.eval(x, true).unwrap();
            let value_y = model.eval(y, true).unwrap();
            let different = Bool::or(&[x.ne(&value_x), y.ne(&value_y)]);
            let coordinates = match solver.check_assumptions(&[different]) {
                SatResult::Unsat => Some((value_x, value_y)),
                SatResult::Sat => None,
                SatResult::Unknown => {
                    return Err(format!("Z3 could not determine {name} uniquely"));
                }
            };
            solved[index] = coordinates;
        }
        Ok(solved)
    }

    fn format_coordinates(coordinates: &Option<Position>) -> Option<String> {
        let (x, y) = coordinates.as_ref()?;
        let format = |value: &Real| match value.as_rational() {
            Some((numerator, 1)) => numerator.to_string(),
            Some((numerator, denominator)) => format!("{numerator}/{denominator}"),
            None => value.to_string(),
        };
        Some(format!("{},{}", format(x), format(y)))
    }

    fn part1(&self) -> Option<String> {
        Self::format_coordinates(&self.shovel)
    }

    fn part2(&self) -> Option<String> {
        Self::format_coordinates(&self.x)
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
    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1().as_deref(), Some("10185,13797"));
    }

    #[test]
    fn unanchored_locations_are_not_reported_as_solved() {
        let day = Day::new("SHOVEL is +0,-0 from G");
        assert!(day.shovel.is_none());
        assert_eq!(day.part1(), None);
    }

    #[test]
    fn midpoint_preserves_fractional_coordinates() {
        let day = Day::new("A is at 0,0\nB is at 1,-1\nSHOVEL is between A and B");
        assert_eq!(day.part1().as_deref(), Some("1/2,-1/2"));
    }

    #[test]
    #[should_panic(expected = "location instructions contradict each other")]
    fn contradictory_instructions_are_rejected() {
        Day::new("A is at 0,0\nA is at 1,0");
    }
}
