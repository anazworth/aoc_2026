use std::hint::black_box;
use std::num::NonZeroU32;

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    barcodes: Vec<Vec<char>>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        let mut barcodes: Vec<Vec<char>> = Vec::new();
        for bc in input.lines() {
            barcodes.push(bc.chars().collect());
        }
        Self {
            _input: input,
            barcodes,
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut sum = 0;
        for barcode in self.barcodes.clone() {
            sum += find_min_instructions(barcode);
        }
        Some(sum)
    }

    fn part2(&self) -> Option<i64> {
        let barcode = self.barcodes.concat();
        Some(find_min_instructions(barcode))
    }
}

fn find_min_instructions(barcode: Vec<char>) -> i64 {
    for i in 1..=barcode.len() {
        let mut chunks = barcode.chunks(i);
        let mut pattern = chunks.next().unwrap().to_vec();

        let matches = chunks.all(|chunk| {
            pattern.iter_mut().zip(chunk).all(|(expected, &actual)| {
                if actual == '?' {
                    true
                } else if *expected == '?' {
                    *expected = actual;
                    true
                } else {
                    *expected == actual
                }
            })
        });

        if matches {
            return i as i64;
        }
    }
    panic!("should not have found a completely invalid barcode");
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

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(16));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE_2).part2(), Some(16));
    }
}
