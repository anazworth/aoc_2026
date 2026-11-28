set positional-arguments

# List available commands.
default:
    @just --list

# Scaffold a day and its private input file without overwriting either.
new day:
    @cargo run --quiet --package new-day -- "$1"

# Run all days sequentially, or one day, with optimized code.
run day="all":
    @cargo run --quiet --release --bin aoc_2026 -- run "$1"

# Benchmark all days or one day: just bench 3 1000.
bench day="all" iterations="100":
    @cargo run --quiet --release --bin aoc_2026 -- bench "$1" "$2"

# Run all tests, or just the example tests for a numbered day.
test day="all":
    #!/usr/bin/env sh
    set -eu
    day="$1"
    if [ "$day" = all ]; then
        cargo test --workspace
    else
        day="${day#0}"
        case "$day" in
            [1-9]|1[0-9]|2[0-5]) cargo test --lib "$(printf 'day%02d::tests' "$day")" ;;
            *) echo 'DAY must be all or a number from 1 to 25' >&2; exit 1 ;;
        esac
    fi

# Check formatting and lint all targets.
check:
    @cargo fmt --all --check
    @cargo clippy --workspace --all-targets -- -D warnings
