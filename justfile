set positional-arguments

default:
    @just --list

# Download released puzzles and inputs.
sync *args:
    @cargo run --quiet -p aoc-helper -- sync "$@"

# Print the puzzle prompt in the terminal. Defaults to the latest released day.
prompt *args:
    @cargo run --quiet -p aoc-helper -- prompt "$@"

# Test examples, time solvers, and submit answers. Use --local to print answers offline.
check *args:
    @cargo run --quiet --release -p solutions -- check "$@"
