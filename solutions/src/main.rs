mod days;

use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::slice::from_ref;
use std::time::{Instant, SystemTime};

use aoc_helper::{Confirmation, Day, Part, Result, Site};
use days::solutions;

const CACHE_DIR: &str = ".aoc";
const USAGE: &str = "\
Usage:
  just sync [day] [--refresh]
  just prompt [day]
  just check [day] [part] [--local]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let mut args: Vec<String> = args.collect();
    let local = match command.as_str() {
        "check" => {
            let count = args.len();
            args.retain(|arg| arg != "--local");
            args.len() < count
        }
        "--help" | "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        _ => return Err(USAGE.into()),
    };
    let (day, part) = match args.as_slice() {
        [] => (None, None),
        [day] => (Some(day.parse::<Day>()?), None),
        [day, part] => (Some(day.parse()?), Some(part.parse()?)),
        _ => return Err(USAGE.into()),
    };

    let day = Day::select_released(SystemTime::now(), day)?;
    check(day, part, local)
}

fn check(day: Day, part: Option<Part>, local: bool) -> Result<()> {
    let parts = part.as_ref().map_or(Part::ALL.as_slice(), from_ref);
    let solutions = solutions(day);
    let implemented = |&part| {
        let solution = solutions.get(part);
        solution.solve.map(|solve| (part, solve, solution.samples))
    };
    let mut requested = parts.iter().filter_map(implemented).peekable();
    if requested.peek().is_none() {
        let target = match part {
            Some(part) => format!("day {day} part {part}"),
            None => format!("day {day}"),
        };
        return Err(format!("implement a solver for {target} first").into());
    }

    for (part, solve, samples) in requested.clone() {
        for (index, sample) in samples.iter().enumerate() {
            let label = format!("Day {day} part {part} sample {}", index + 1);
            let actual = solve(sample.input).map_err(|error| format!("{label}: {error}"))?;
            if actual.trim() != sample.expected {
                let expected = sample.expected;
                return Err(format!("{label}: expected {expected:?}, got {actual:?}").into());
            }
            println!("{label}: passed");
        }
    }

    let site = Site::open(Path::new(CACHE_DIR))?;
    let input = if local {
        site.cached_input(day)?
    } else {
        site.input(day)?
    };
    for (part, solve, _) in requested {
        let label = format!("Day {day} part {part}");
        let started = Instant::now();
        let answer = solve(&input);
        let timing = format!("({:.3?})", started.elapsed());
        let answer = answer.map_err(|error| format!("{label}: {error} {timing}"))?;
        if local {
            println!("{label}: {answer} {timing}");
            continue;
        }

        let confirmation = site.submit(day, part, &answer);
        match confirmation.map_err(|error| format!("{label}: {error} {timing}"))? {
            Confirmation::Submitted => {
                println!("{label}: AoC accepted {answer} {timing}");
                if part == Part::One {
                    site.sync(day, true)?;
                }
            }
            Confirmation::Verified => {
                println!("{label}: {answer} matches the accepted answer {timing}");
            }
        }
    }
    Ok(())
}
