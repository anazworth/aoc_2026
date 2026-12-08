# Advent of Code 2026

Doing Advent of Code in Rust this year 🎄

| Day | Stars |
| --- | --- |
| [01](src/days/day01.rs) | ⭐⭐ |
| [02](src/days/day02.rs) | ⭐⭐ |
| [03](src/days/day03.rs) | ⭐⭐ |
| [04](src/days/day04.rs) | ⭐⭐ |
| [05](src/days/day05.rs) | ⭐⭐ |
| [06](src/days/day06.rs) | ⭐⭐ |
| [07](src/days/day07.rs) | ⭐⭐ |

Day 7 uses regex parsing and Z3 for exact coordinate equations. Install the
native Z3 library (`brew install z3` on macOS). Uniquely determined locations
are distinguished from unrelated, underconstrained ones.
Day 7 solves once during construction and checks uniqueness only for `SHOVEL`
and `X`. Its part timings measure coordinate formatting; total runtime includes
the shared solve.
