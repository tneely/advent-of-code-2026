use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::time::SystemTime;

use aoc_helper::{Day, Result, Site};

const USAGE: &str = "\
Usage:
  just sync [day] [--refresh]
  just prompt [day]";

enum Action {
    Sync { refresh: bool },
    Prompt,
}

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
    let command = args.next();
    let mut args: Vec<String> = args.collect();
    let action = match command.as_deref() {
        Some("sync") => {
            let count = args.len();
            args.retain(|arg| arg != "--refresh");
            Action::Sync {
                refresh: args.len() < count,
            }
        }
        Some("prompt") => Action::Prompt,
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(());
        }
        _ => return Err(USAGE.into()),
    };
    let requested = match args.as_slice() {
        [] => None,
        [day] => Some(day.parse::<Day>()?),
        _ => return Err(USAGE.into()),
    };

    let now = SystemTime::now();
    let selected = Day::select_released(now, requested)?;
    let site = Site::open(Path::new(".aoc"))?;
    match action {
        Action::Sync { refresh } => {
            let days = Day::released(now).filter(|&day| requested.is_none() || day == selected);
            for day in days {
                site.sync(day, refresh)?;
                println!("Day {day} puzzle and input cached");
            }
        }
        Action::Prompt => {
            let prompt = site.prompt(selected)?;
            print!("{prompt}");
        }
    }
    Ok(())
}
