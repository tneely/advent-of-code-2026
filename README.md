# Advent of Code 2026

Requires Rust 1.89 or newer, `just`, and `curl`. In your browser's developer tools, copy the value of the `session` cookie for `adventofcode.com`. Set it in your shell along with a contact for the HTTP User-Agent.

```sh
read -rs AOC_SESSION
export AOC_SESSION
export AOC_CONTACT='you@example.com'
```

Paste the cookie value when `read` waits for input and press Enter. `just sync` saves the prompt text alongside the HTML and input. Read `.aoc/2026/day-01/puzzle.txt` or print it with `just prompt 1`. Git ignores `.aoc/`, which holds account-specific puzzles, inputs, and submission results. Move that directory aside if you switch accounts.

```sh
just sync              # Cache all released puzzles and inputs
just sync 1 --refresh  # Reload day 1 HTML after solving in the browser
just prompt            # Print the latest puzzle prompt
just check --local     # Print the latest day's implemented answers using cached input
just check             # Check the latest day's implemented parts in order
just check 1 2         # Check a specific part
```

Both forms of `just check` run all registered samples for the selected solvers before loading puzzle input. A failed sample stops the check before any submission. Once the samples pass, the timer measures each solver run on the puzzle input using an optimized build.

`just check` submits new answers to Advent of Code. It verifies previously accepted answers from the cache and stops on the first failure. An accepted part one refreshes the puzzle HTML to show part two.

Implement a solver in `solutions/src/days/dayNN.rs` and set the corresponding `solve` field in `PARTS`. Each solver receives the input text and returns an `aoc_helper::Result<String>`. Day 1 already has the example with expected answer `186276` registered for part one. Add sample inputs and expected answers to each part's `samples` slice.

```rust
use aoc_helper::{Result, parse};
use super::{Parts, Sample, Solution};

pub(super) const PARTS: Parts = Parts {
    one: Solution {
        solve: Some(part_one),
        samples: &[Sample { input: "2\n3\n", expected: "5" }],
    },
    ..Parts::EMPTY
};

fn part_one(input: &str) -> Result<String> {
    let values = parse::lines::<i64>(input)?;
    Ok(values.into_iter().sum::<i64>().to_string())
}
```

`parse::tokens` parses whitespace-separated values. Both parsing helpers report the one-based position of an invalid value.
