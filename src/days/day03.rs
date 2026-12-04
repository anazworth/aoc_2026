use std::num::NonZeroU32;
use std::{collections::HashSet, hint::black_box};

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    forest: Forest,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        Self {
            _input: input,
            forest: Forest::new(input),
        }
    }

    fn part1(&self) -> Option<i64> {
        let forest = &self.forest;
        let mut squares = 0;

        for (x, y) in forest.trees() {
            for (tx, _) in forest.trees_on_same_row(x, y) {
                let dx = tx - x;

                if forest.is_tree(tx, y + dx) && forest.is_tree(x, y + dx) {
                    squares += 1;
                }
            }
        }
        Some(squares)
    }

    fn part2(&self) -> Option<i64> {
        let forest = &self.forest;
        let mut squares = 0;

        for (x, y) in forest.trees() {
            for (tx, ty) in forest.trees_after(x, y) {
                let dx = tx - x;
                let dy = ty - y;

                if dy > x || ty + dx >= forest.height as i64 {
                    continue;
                }

                if forest.is_tree(x - dy, y + dx) && forest.is_tree(tx - dy, ty + dx) {
                    squares += 1;
                }
            }
        }
        Some(squares)
    }
}

#[derive(Debug)]
struct Forest {
    trees: HashSet<(i64, i64)>,
    // Faster to iterate over the Vec, keeping the set for membership checks.
    positions: Vec<(i64, i64)>,
    height: usize,
}

impl Forest {
    fn new(input: &str) -> Self {
        let mut trees: HashSet<(i64, i64)> = HashSet::new();
        let mut positions = Vec::new();

        for (y, line) in input.lines().enumerate() {
            for (x, c) in line.bytes().enumerate() {
                if c == b'#' {
                    let position = (x as i64, y as i64);
                    trees.insert(position);
                    positions.push(position);
                }
            }
        }
        Self {
            trees,
            positions,
            height: input.lines().count(),
        }
    }
    fn is_tree(&self, x: i64, y: i64) -> bool {
        self.trees.contains(&(x, y))
    }

    fn trees(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.positions.iter().copied()
    }

    fn trees_on_same_row(&self, x: i64, y: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.trees().filter(move |&(tx, ty)| ty == y && tx > x)
    }

    fn trees_after(&self, x: i64, y: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.trees().filter(move |&(tx, ty)| tx > x && ty >= y)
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

    #[test]
    fn part1_example() {
        assert_eq!(
            Day::new(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )
            .part1(),
            Some(5)
        );
        assert_eq!(
            Day::new(
                "#####
#####
#####
#####
#####"
            )
            .part1(),
            Some(30)
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            Day::new(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .part2(),
            Some(5)
        );
        assert_eq!(
            Day::new(
                "#######
#######
#######
#######
#######
#######
#######
"
            )
            .part2(),
            Some(196)
        );
    }
}
