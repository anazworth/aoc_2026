use std::collections::HashSet;
use std::num::NonZeroU32;
use std::{hint::black_box, sync::LazyLock};

use itertools::Itertools;
use regex::Regex;

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    buttons: Vec<Button>,
}

impl<'input> Day<'input> {
    fn new(input: &'input str) -> Self {
        let mut buttons: Vec<Button> = Vec::new();
        for button_str in input.split(" ") {
            buttons.push(Button::parse(button_str).unwrap())
        }
        Self {
            _input: input,
            buttons,
        }
    }

    fn part1(&self) -> Option<i64> {
        let mut seen: HashSet<i64> = HashSet::new();
        for buttons in (1..=3).flat_map(|n| {
            (0..n)
                .map(|_| self.buttons.iter())
                .multi_cartesian_product()
        }) {
            if !matches!(
                buttons.first(),
                Some(Button::Append { .. } | Button::Replace { .. })
            ) {
                continue;
            }
            let mut displayed_value = None;
            for button in buttons {
                button.execute(&mut displayed_value);
            }
            if let Some(value) = displayed_value {
                seen.insert(value);
            }
        }
        Some(seen.iter().sum())
    }

    fn part2(&self) -> Option<i64> {
        let mut seen = [false; 10_000];
        seen[0] = true;
        let mut pending = vec![0];
        let mut sum = 0;

        while let Some(value) = pending.pop() {
            for button in &self.buttons {
                let mut next = Some(value);
                button.execute(&mut next);
                let next = next.unwrap();
                // An oversized result leaves the screen unchanged, so it adds no state.
                if (0..=9999).contains(&next) && !seen[next as usize] {
                    seen[next as usize] = true;
                    pending.push(next);
                    sum += next;
                }
            }
        }
        Some(sum)
    }
}

pub fn run(input: &str, iterations: NonZeroU32) -> [Part; 2] {
    let day = Day::new(input);
    [
        time(iterations, || black_box(&day).part1()),
        time(iterations, || black_box(&day).part2()),
    ]
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    Append { value: i64 },
    Multiply { value: i64 },
    Divide { value: i64 },
    Replace { value_from: i64, value_to: i64 },
    Octal,
    Backspace,
}

impl Button {
    fn parse(input: &str) -> Option<Self> {
        static APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d+)\]").unwrap());
        static MULTIPLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*(\d+)\]").unwrap());
        static DIVIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[/(\d+)\]").unwrap());
        static REPLACE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"\[(\d+)->(\d+)\]").unwrap());
        static OCTAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[oct\]").unwrap());
        static BACKSPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[bksp\]").unwrap());

        let input = input.trim();

        if let Some(caps) = APPEND.captures(input) {
            Some(Self::Append {
                value: caps[1].parse().ok()?,
            })
        } else if let Some(caps) = MULTIPLY.captures(input) {
            Some(Self::Multiply {
                value: caps[1].parse().ok()?,
            })
        } else if let Some(caps) = DIVIDE.captures(input) {
            Some(Self::Divide {
                value: caps[1].parse().ok()?,
            })
        } else if let Some(caps) = REPLACE.captures(input) {
            Some(Self::Replace {
                value_from: caps[1].parse().ok()?,
                value_to: caps[2].parse().ok()?,
            })
        } else if OCTAL.is_match(input) {
            Some(Self::Octal)
        } else if BACKSPACE.is_match(input) {
            Some(Self::Backspace)
        } else {
            None
        }
    }

    /// Apply this button to a shared screen; only Append can start an empty screen.
    fn execute(&self, displayed_value: &mut Option<i64>) {
        match self {
            Self::Append { value } => {
                if let Some(displayed) = displayed_value {
                    *displayed = *displayed * 10 + *value
                } else {
                    *displayed_value = Some(*value)
                }
            }
            Self::Multiply { value } => {
                *displayed_value = Some(displayed_value.unwrap() * *value);
            }
            Self::Divide { value } => {
                *displayed_value = Some(displayed_value.unwrap() / *value);
            }
            Self::Replace {
                value_from,
                value_to,
            } => {
                if let Some(displayed) = displayed_value {
                    let replaced = displayed
                        .to_string()
                        .replace(&value_from.to_string(), &value_to.to_string());
                    *displayed_value = Some(replaced.parse().expect("replacement exceeds i64"));
                } else {
                    *displayed_value = Some(*value_to)
                }
            }
            Self::Octal => {
                let mut value = i128::from(displayed_value.unwrap());
                let mut octal = 0;
                let mut place = 1;
                while value != 0 {
                    octal += (value % 8) * place;
                    value /= 8;
                    place *= 10;
                }
                *displayed_value = Some(i64::try_from(octal).expect("octal digits exceed i64"));
            }
            Self::Backspace => {
                *displayed_value = Some(displayed_value.unwrap() / 10);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_all_decimal_occurrences() {
        for (input, value_from, value_to, expected) in [
            (999, 9, 1, 111),
            (12121, 12, 3, 331),
            (1010, 1, 0, 0),
            (123, 9, 7, 123),
            (11, 1, 23, 2323),
        ] {
            let button = Button::Replace {
                value_from,
                value_to,
            };
            let mut displayed_value = Some(input);
            button.execute(&mut displayed_value);
            assert_eq!(displayed_value, Some(expected));
        }
    }

    #[test]
    fn octal_converts_the_current_value_each_time() {
        let button = Button::Octal;
        let mut displayed_value = Some(123);
        for expected in [173, 255] {
            button.execute(&mut displayed_value);
            assert_eq!(displayed_value, Some(expected));
        }
        let mut zero = Some(0);
        button.execute(&mut zero);
        assert_eq!(zero, Some(0));
    }

    #[test]
    fn backspace_removes_digits_and_stops_at_zero() {
        let button = Button::Backspace;
        let mut displayed_value = Some(26);
        for expected in [2, 0, 0] {
            button.execute(&mut displayed_value);
            assert_eq!(displayed_value, Some(expected));
        }
    }

    #[test]
    fn buttons_share_a_screen_and_can_be_reused_with_a_fresh_screen() {
        let buttons: Vec<_> = EXAMPLE
            .split_whitespace()
            .map(|token| Button::parse(token).unwrap())
            .collect();
        for _ in 0..2 {
            let mut displayed_value = None;
            for (button, expected) in buttons.iter().zip([9, 81, 40, 40, 50, 5]) {
                button.execute(&mut displayed_value);
                assert_eq!(displayed_value, Some(expected));
            }
        }
    }

    // Fill these in when the puzzle unlocks, then enable each test.
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(4268));
    }

    #[test]
    fn part1_allows_repeated_presses() {
        assert_eq!(Day::new("[9]").part1(), Some(9 + 99 + 999));
    }

    #[test]
    fn part2_example() {
        assert_eq!(Day::new(EXAMPLE).part2(), Some(35332647));
    }

    #[test]
    fn part2_stops_at_the_four_digit_limit() {
        assert_eq!(Day::new("[9]").part2(), Some(9 + 99 + 999 + 9999));
    }

    #[test]
    fn part2_starts_at_zero_and_handles_cycles_without_append() {
        assert_eq!(Day::new("[/2] [oct] [bksp]").part2(), Some(0));
    }
}
