# Advent of Code 2026

Requires Rust 1.89 or newer, `just`, and `curl`. In your browser's developer tools, copy the value of the `session` cookie for `adventofcode.com`. Set it in your shell along with a contact for the HTTP User-Agent.

```sh
read -rs AOC_SESSION
export AOC_SESSION
export AOC_CONTACT='you@example.com'
```

Paste the cookie value when `read` waits for input and press Enter. `just sync` caches the prompt text and puzzle input. Read `.aoc/2026/day-01/puzzle.txt` or print it with `just prompt 1`. Git ignores `.aoc/`, which holds account-specific puzzles, inputs, and submission results. Move that directory aside if you switch accounts.

```sh
just sync              # Cache all released puzzles and inputs
just sync 1 --refresh  # Reload the day 1 prompt after solving in the browser
just prompt            # Print the latest puzzle prompt
just check --local     # Print the latest day's implemented answers using cached input
just check             # Check the latest day's implemented parts in order
just check 1 2         # Check a specific part
```

Both forms of `just check` run all registered samples for the selected solvers before loading puzzle input. A failed sample stops the check before any submission. Once the samples pass, the timer measures each solver run on the puzzle input using an optimized build.

`just check` submits new answers to Advent of Code. It verifies previously accepted answers from the cache and stops on the first failure. An accepted part one refreshes the cached prompt to show part two.

Register each solver in `solutions/src/days/dayNN.rs` with `solution!`. A solver receives the input text and returns an `aoc_helper::Result<T>` where `T` implements `Display`. After the solver name, list any samples as `input => expected` pairs. Each expected value can be any type that implements `Display`.

```rust
use aoc_helper::{Result, parse};
use super::Parts;

pub(super) const PARTS: Parts = Parts {
    one: solution!(part_one, "2\n3\n" => 5),
    ..Parts::EMPTY
};

fn part_one(input: &str) -> Result<i64> {
    let values = parse::lines::<i64>(input)?;
    Ok(values.into_iter().sum())
}
```

`parse::tokens` parses whitespace-separated values. Both parsing helpers report the one-based position of an invalid value.
