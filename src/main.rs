use std::fs;
use std::num::NonZeroU32;
use std::path::Path;
use std::process::ExitCode;
use std::str::FromStr;
use std::time::Instant;

use aoc_2026::days;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "aoc_2026",
    version,
    about = "Run Advent of Code 2026 solutions",
    after_help = "Without a subcommand, runs all days sequentially. Use just for release builds."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run all days sequentially, or one day.
    Run {
        #[arg(default_value = "all")]
        day: Selection,
    },
    /// Report average part timings over repeated runs.
    Bench {
        #[arg(default_value = "all")]
        day: Selection,
        #[arg(default_value = "100")]
        iterations: NonZeroU32,
    },
}

#[derive(Clone, Copy)]
enum Selection {
    All,
    Day(u8),
}

impl FromStr for Selection {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "all" {
            return Ok(Self::All);
        }
        value
            .parse::<u8>()
            .ok()
            .filter(|day| (1..=25).contains(day))
            .map(Self::Day)
            .ok_or_else(|| "DAY must be all or a number from 1 to 25".into())
    }
}

fn run(day: Selection, iterations: NonZeroU32) -> Result<(), String> {
    if let Selection::Day(day) = day
        && !days::DAYS.contains(&day)
    {
        return Err(format!(
            "Day {day:02} does not exist. Use `just new {day}`."
        ));
    }
    if days::DAYS.is_empty() {
        println!("No days yet. Create one with `just new 1`.");
        return Ok(());
    }
    let start = Instant::now();
    let mut results = Vec::new();
    for &number in days::DAYS {
        if matches!(day, Selection::Day(day) if day != number) {
            continue;
        }
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("inputs/day{number:02}.txt"));
        let input =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        results.push((number, days::run(number, &input, iterations)));
    }
    let total = start.elapsed();
    let width = results
        .iter()
        .flat_map(|(_, parts)| parts)
        .map(|part| part.answer.chars().count())
        .max()
        .unwrap_or(0);
    for (day, parts) in results {
        println!("Day {day:02}");
        for (index, part) in parts.iter().enumerate() {
            println!(
                "\tPart {}: {:<width$}\t{:>12.3} µs",
                index + 1,
                part.answer,
                part.time.as_secs_f64() * 1_000_000.0
            );
        }
    }
    println!("Total (including input I/O): {total:.3?}");
    Ok(())
}

fn main() -> ExitCode {
    let command = Cli::parse().command.unwrap_or(Command::Run {
        day: Selection::All,
    });
    let result = match command {
        Command::Run { day } => run(day, NonZeroU32::MIN),
        Command::Bench { day, iterations } => {
            println!("Average over {iterations} runs per part:");
            run(day, iterations)
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("aoc_2026").chain(values.iter().copied()))
    }

    #[test]
    fn selects_all_or_one_day_and_benchmark_iterations() {
        assert!(args(&[]).unwrap().command.is_none());
        assert!(matches!(
            args(&["run"]).unwrap().command,
            Some(Command::Run {
                day: Selection::All
            })
        ));
        assert!(matches!(
            args(&["run", "09"]).unwrap().command,
            Some(Command::Run {
                day: Selection::Day(9)
            })
        ));
        assert!(matches!(
            args(&["bench", "2", "7"]).unwrap().command,
            Some(Command::Bench { day: Selection::Day(2), iterations }) if iterations.get() == 7
        ));
        assert!(matches!(
            args(&["bench"]).unwrap().command,
            Some(Command::Bench { day: Selection::All, iterations }) if iterations.get() == 100
        ));
    }

    #[test]
    fn rejects_invalid_days_iterations_and_extra_arguments() {
        for values in [
            vec!["run", "0"],
            vec!["run", "26"],
            vec!["run", "nope"],
            vec!["bench", "all", "0"],
            vec!["bench", "all", "-1"],
            vec!["bench", "all", "many"],
            vec!["run", "1", "2"],
            vec!["bench", "all", "1", "extra"],
            vec!["unknown"],
        ] {
            assert!(args(&values).is_err(), "accepted {values:?}");
        }
    }
}
