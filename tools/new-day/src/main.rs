use std::{
    fmt::Write as _,
    fs,
    fs::OpenOptions,
    io::{self, Write},
    path::Path,
};

use clap::Parser;

const TEMPLATE: &str = include_str!("../../../templates/day.rs");

#[derive(Parser)]
#[command(name = "new-day", version, about = "Scaffold an Advent of Code day")]
struct Cli {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
}

fn main() {
    let args = Cli::parse();
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let result = scaffold(root, args.day);
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn scaffold(root: &Path, day: u8) -> Result<(), String> {
    let source_path = root.join(format!("src/days/day{day:02}.rs"));
    let input_path = root.join(format!("inputs/day{day:02}.txt"));
    for path in [&source_path, &input_path] {
        match fs::symlink_metadata(path) {
            Ok(_) => return Err(format!("refusing to overwrite {}", path.display())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    for directory in [root.join("src/days"), root.join("inputs")] {
        fs::create_dir_all(&directory)
            .map_err(|error| format!("{}: {error}", directory.display()))?;
    }

    let source = TEMPLATE;
    let mut source_file = create_new(&source_path)?;
    let input_file = match create_new(&input_path) {
        Ok(file) => file,
        Err(error) => {
            drop(source_file);
            return Err(remove_created(&source_path, error));
        }
    };
    if let Err(error) = source_file.write_all(source.as_bytes()) {
        drop(source_file);
        drop(input_file);
        let error = format!("{}: {error}", source_path.display());
        return Err(remove_created(
            &source_path,
            remove_created(&input_path, error),
        ));
    }
    write_registry(root)?;
    println!("Created {}", source_path.display());
    println!("Created {}", input_path.display());
    Ok(())
}

fn create_new(path: &Path) -> Result<fs::File, String> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn remove_created(path: &Path, error: String) -> String {
    match fs::remove_file(path) {
        Ok(()) => error,
        Err(cleanup) => format!("{error}; could not remove {}: {cleanup}", path.display()),
    }
}

fn write_registry(root: &Path) -> Result<(), String> {
    let directory = root.join("src/days");
    let mut days = Vec::new();
    for entry in fs::read_dir(&directory).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let Some(digits) = name.strip_prefix("day").and_then(|s| s.strip_suffix(".rs")) else {
            continue;
        };
        if digits.len() != 2 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        if let Ok(day @ 1..=25) = digits.parse::<u8>()
            && entry.path().is_file()
        {
            days.push(day);
        }
    }
    days.sort_unstable();
    let mut source = String::from("// Updated by `just new`.\n");
    for day in &days {
        writeln!(source, "mod day{day:02};").unwrap();
    }
    source.push_str("\n#[rustfmt::skip]\npub const DAYS: &[u8] = &[");
    for day in &days {
        write!(source, "{day}, ").unwrap();
    }
    source.push_str("];\n\n");
    source.push_str("pub fn run(day: u8, input: &str, iterations: std::num::NonZeroU32) -> [crate::Part; 2] {\n");
    source.push_str("    match day {\n");
    for day in days {
        writeln!(
            source,
            "        {day} => day{day:02}::run(input, iterations),"
        )
        .unwrap();
    }
    source.push_str("        _ => panic!(\"Day {day:02} is not registered\"),\n    }\n}\n");
    fs::write(directory.join("mod.rs"), source).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    struct TempDirectory(PathBuf);

    impl TempDirectory {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "aoc-2026-new-day-{}-{timestamp}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn existing_source_is_preserved_without_creating_input() {
        let root = TempDirectory::new();
        let source = root.0.join("src/days/day03.rs");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, "existing solution").unwrap();
        assert!(scaffold(&root.0, 3).is_err());
        assert_eq!(fs::read_to_string(source).unwrap(), "existing solution");
        assert!(!root.0.join("inputs/day03.txt").exists());
    }

    #[test]
    fn existing_input_is_preserved_without_creating_source() {
        let root = TempDirectory::new();
        let input = root.0.join("inputs/day03.txt");
        fs::create_dir_all(input.parent().unwrap()).unwrap();
        fs::write(&input, "existing input").unwrap();
        assert!(scaffold(&root.0, 3).is_err());
        assert_eq!(fs::read_to_string(input).unwrap(), "existing input");
        assert!(!root.0.join("src/days/day03.rs").exists());
    }

    #[test]
    fn requires_exactly_one_day_in_range() {
        for arguments in [
            vec![],
            vec!["0"],
            vec!["26"],
            vec!["-1"],
            vec!["x"],
            vec!["1", "2"],
        ] {
            assert!(Cli::try_parse_from(std::iter::once("new-day").chain(arguments)).is_err());
        }
        for day in 1..=25 {
            let args = Cli::try_parse_from(["new-day", &day.to_string()]).unwrap();
            assert_eq!(args.day, day);
        }
    }
}
