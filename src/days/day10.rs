use std::collections::HashSet;
use std::num::NonZeroU32;
use std::{collections::VecDeque, hint::black_box};

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    regions: Vec<Vec<Vec<Tile>>>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        let mut regions = Vec::new();
        let mut region = Vec::new();
        for line in input.lines() {
            if line.trim().is_empty() {
                if !region.is_empty() {
                    regions.push(std::mem::take(&mut region));
                }
            } else {
                region.push(line.chars().map(Tile::new).collect());
            }
        }
        if !region.is_empty() {
            regions.push(region);
        }
        Self {
            _input: input,
            regions,
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut region_minimums: Vec<i64> = Vec::new();

        for region in &self.regions {
            let mut region_sum: i64 = 0;
            for (y, row) in region.iter().enumerate() {
                for (x, tile) in row.iter().enumerate() {
                    if !matches!(tile, Tile::Robot) {
                        continue;
                    }

                    region_sum += find_shelter(x as i64, y as i64, region);
                }
            }
            region_minimums.push(region_sum);
        }
        Some(region_minimums.iter().product())
    }

    fn part2(&self) -> Option<i64> {
        None
    }
}

fn find_shelter(x: i64, y: i64, region: &[Vec<Tile>]) -> i64 {
    let directions: [(i64, i64); 4] = [(0, 1), (1, 0), (-1, 0), (0, -1)];
    let mut queue: VecDeque<(i64, i64, usize)> = VecDeque::new();
    let mut seen: HashSet<(i64, i64)> = HashSet::new();
    queue.push_front((x, y, 0));
    seen.insert((x, y));

    while !queue.is_empty() {
        let (cx, cy, distance) = queue.pop_back().unwrap();
        if matches!(region[cy as usize][cx as usize], Tile::Shelter) {
            return distance as i64;
        }
        if matches!(region[cy as usize][cx as usize], Tile::Obstruction) {
            continue;
        }

        for (dx, dy) in directions.iter() {
            let nx = cx + dx;
            let ny = cy + dy;
            if seen.insert((nx, ny)) {
                queue.push_front((nx, ny, distance + 1));
            }
        }
    }
    0
}

#[derive(Debug)]
enum Tile {
    Robot,
    Obstruction,
    Path,
    Shelter,
}

impl Tile {
    fn new(c: char) -> Tile {
        match c {
            '@' => Tile::Robot,
            '#' => Tile::Obstruction,
            '.' => Tile::Path,
            'S' => Tile::Shelter,
            _ => panic!("Found an unknown tile"),
        }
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
    fn parses_regions_and_tile_types() {
        let day = Day::new("\r\n@#.S\r\n\r\n\r\nS.@#\r\n");
        assert_eq!(day.regions.len(), 2);
        assert!(matches!(
            day.regions[0][0].as_slice(),
            [Tile::Robot, Tile::Obstruction, Tile::Path, Tile::Shelter]
        ));
        assert!(matches!(
            day.regions[1][0].as_slice(),
            [Tile::Shelter, Tile::Path, Tile::Robot, Tile::Obstruction]
        ));
    }

    // Fill these in when the puzzle unlocks, then enable each test.
    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(48384));
    }

    #[test]
    #[ignore = "fill in the official part 2 example and answer"]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2(), Some(0));
    }
}
