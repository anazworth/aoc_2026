use std::fmt::Display;
use std::hint::black_box;
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

pub mod days;

pub struct Part {
    pub answer: String,
    pub time: Duration,
}

/// Run once normally, or return the average time over repeated calls.
pub fn time<T: Display>(iterations: NonZeroU32, solve: impl Fn() -> Option<T>) -> Part {
    let start = Instant::now();
    let answer = black_box(solve());
    let mut elapsed = start.elapsed();
    for _ in 1..iterations.get() {
        let start = Instant::now();
        let result = black_box(solve());
        elapsed += start.elapsed();
        drop(result);
    }
    Part {
        answer: answer.map_or_else(|| "unsolved".into(), |answer| answer.to_string()),
        time: elapsed / iterations.get(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn repeats_computation_but_formats_answer_once() {
        struct Answer<'a>(&'a Cell<usize>);
        impl Display for Answer<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.set(self.0.get() + 1);
                write!(f, "42")
            }
        }
        let calls = Cell::new(0);
        let formats = Cell::new(0);
        let part = time(NonZeroU32::new(3).unwrap(), || {
            calls.set(calls.get() + 1);
            Some(Answer(&formats))
        });
        assert_eq!(calls.get(), 3);
        assert_eq!(formats.get(), 1);
        assert_eq!(part.answer, "42");
    }
}
