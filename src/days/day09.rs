use std::hint::black_box;
use std::num::NonZeroU32;

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    mainboard: Vec<Vec<Tile>>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        let mainboard = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '|' => Tile::Trace(Trace::Vertical),
                        '-' => Tile::Trace(Trace::Horizontal),
                        'F' => Tile::Trace(Trace::DownRight),
                        '7' => Tile::Trace(Trace::DownLeft),
                        'L' => Tile::Trace(Trace::UpRight),
                        'J' => Tile::Trace(Trace::UpLeft),
                        '#' => Tile::Obstruction,
                        '.' => Tile::DamagedTrace,
                        _ => panic!("unknown mainboard tile: {c}"),
                    })
                    .collect()
            })
            .collect();
        Self {
            _input: input,
            mainboard,
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut mainboard = self.mainboard.clone();

        loop {
            let mut changed = false;

            for y in 0..mainboard.len() {
                for x in 0..mainboard[y].len() {
                    if matches!(&mainboard[y][x], Tile::DamagedTrace)
                        && let Some(trace) = deduce_tile(&mainboard, x, y)
                    {
                        mainboard[y][x] = Tile::Trace(trace);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut sum: i64 = 0;

        for (y, row) in mainboard.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if let Tile::Trace(trace) = tile {
                    sum += calculate_position_factor(trace, x as i64, y as i64);
                }
            }
        }
        Some(sum)
    }

    fn part2(&self) -> Option<i64> {
        let total = self
            .mainboard
            .iter()
            .flatten()
            .filter(|tile| !matches!(tile, Tile::Obstruction))
            .count();
        let mainboard = repair_board(self.mainboard.clone(), total)?;
        let mut sum = 0;
        for (y, row) in mainboard.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if let Tile::Trace(trace) = tile {
                    sum += calculate_position_factor(trace, x as i64, y as i64);
                }
            }
        }
        Some(sum)
    }
}

fn calculate_position_factor(tile: &Trace, x: i64, y: i64) -> i64 {
    tile.base_print_time() * (y + 1 + x * 1000)
}

fn repair_board(mut board: Vec<Vec<Tile>>, total: usize) -> Option<Vec<Vec<Tile>>> {
    loop {
        let mut changed = false;
        let mut branch: Option<(usize, usize, Vec<Trace>)> = None;
        for y in 0..board.len() {
            for x in 0..board[y].len() {
                if !matches!(&board[y][x], Tile::DamagedTrace) {
                    continue;
                }
                let mut choices: Vec<_> = possible_traces(&board, x, y)
                    .filter(|trace| {
                        loop_length(&board, x, y, trace).is_none_or(|length| length == total)
                    })
                    .collect();
                match choices.len() {
                    0 => return None,
                    1 => {
                        board[y][x] = Tile::Trace(choices.pop().unwrap());
                        changed = true;
                    }
                    _ => {
                        if branch
                            .as_ref()
                            .is_none_or(|(_, _, best)| choices.len() < best.len())
                        {
                            branch = Some((x, y, choices));
                        }
                    }
                }
            }
        }
        if changed {
            continue;
        }
        let Some((x, y, choices)) = branch else {
            // No damaged tiles remain: verify that all traces belong to one loop.
            for (y, row) in board.iter().enumerate() {
                for (x, tile) in row.iter().enumerate() {
                    if let Tile::Trace(trace) = tile {
                        let complete = loop_length(&board, x, y, trace) == Some(total);
                        return complete.then_some(board);
                    }
                }
            }
            return None;
        };
        for trace in choices {
            let mut candidate = board.clone();
            candidate[y][x] = Tile::Trace(trace);
            if let Some(repaired) = repair_board(candidate, total) {
                return Some(repaired);
            }
        }
        return None;
    }
}

fn loop_length(board: &[Vec<Tile>], x: usize, y: usize, trace: &Trace) -> Option<usize> {
    let directions: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let mut previous = None;
    let mut current = (x, y);
    let mut length = 0;
    loop {
        let shape = if current == (x, y) {
            if length > 0 {
                return Some(length);
            }
            trace
        } else {
            match board.get(current.1)?.get(current.0)? {
                Tile::Trace(shape) => shape,
                _ => return None,
            }
        };
        let mut next = None;
        for (direction, connected) in shape.connections().into_iter().enumerate() {
            if connected {
                let (dx, dy) = directions[direction];
                let position = (
                    current.0.checked_add_signed(dx)?,
                    current.1.checked_add_signed(dy)?,
                );
                if Some(position) != previous {
                    next = Some(position);
                    break;
                }
            }
        }
        previous = Some(current);
        current = next?;
        length += 1;
    }
}

fn deduce_tile(board: &[Vec<Tile>], x: usize, y: usize) -> Option<Trace> {
    let mut candidates = possible_traces(board, x, y);
    let first = candidates.next()?;
    if candidates.next().is_none() {
        Some(first)
    } else {
        None
    }
}

fn possible_traces(board: &[Vec<Tile>], x: usize, y: usize) -> impl Iterator<Item = Trace> {
    // Up, Right, Down, Left
    let directions: [(isize, isize); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

    // None = unknown; Some(true) = required; Some(false) = blocked.
    let mut required = [None; 4];

    for (direction, (dx, dy)) in directions.into_iter().enumerate() {
        let neighbor_x = x.checked_add_signed(dx);
        let neighbor_y = y.checked_add_signed(dy);

        let neighbor = match (neighbor_x, neighbor_y) {
            (Some(nx), Some(ny)) => board.get(ny).and_then(|row| row.get(nx)),
            _ => None,
        };

        required[direction] = match neighbor {
            None | Some(Tile::Obstruction) => Some(false),
            Some(Tile::DamagedTrace) => None,
            Some(Tile::Trace(trace)) => {
                // Up's opposite is Down, Right's opposite is Left, etc.
                let opposite = (direction + 2) % 4;
                Some(trace.connections()[opposite])
            }
        };
    }

    let shapes = [
        Trace::Vertical,
        Trace::Horizontal,
        Trace::DownRight,
        Trace::DownLeft,
        Trace::UpRight,
        Trace::UpLeft,
    ];

    shapes.into_iter().filter(move |shape| {
        shape
            .connections()
            .iter()
            .zip(required)
            .all(|(&connected, rule)| match rule {
                Some(expected) => connected == expected,
                None => true, // Unknown neighbors don't eliminate a shape.
            })
    })
}

#[derive(Debug, Clone)]
enum Tile {
    Trace(Trace),
    Obstruction,
    DamagedTrace,
}

#[derive(Debug, Clone)]
enum Trace {
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl Trace {
    fn connections(&self) -> [bool; 4] {
        match self {
            Self::Vertical => [true, false, true, false],
            Self::Horizontal => [false, true, false, true],
            Self::DownRight => [false, true, true, false],
            Self::DownLeft => [false, false, true, true],
            Self::UpRight => [true, true, false, false],
            Self::UpLeft => [true, false, false, true],
        }
    }

    fn base_print_time(&self) -> i64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::DownRight => 5,
            Trace::DownLeft => 7,
            Trace::UpRight => 11,
            Trace::UpLeft => 13,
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
    fn parses_all_tile_shapes() {
        let day = Day::new("|-F7LJ#.");
        assert!(matches!(
            day.mainboard[0].as_slice(),
            [
                Tile::Trace(Trace::Vertical),
                Tile::Trace(Trace::Horizontal),
                Tile::Trace(Trace::DownRight),
                Tile::Trace(Trace::DownLeft),
                Tile::Trace(Trace::UpRight),
                Tile::Trace(Trace::UpLeft),
                Tile::Obstruction,
                Tile::DamagedTrace,
            ]
        ));
    }

    // Fill these in when the puzzle unlocks, then enable each test.
    const EXAMPLE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(1853455));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2(), Some(2663193));
    }

    #[test]
    fn part2_small_example() {
        let day = Day::new("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        assert_eq!(day.part2(), Some(662985));
    }

    #[test]
    fn part2_rejects_separate_closed_loops() {
        assert_eq!(Day::new("F7#F7\nLJ#LJ").part2(), None);
    }
}
