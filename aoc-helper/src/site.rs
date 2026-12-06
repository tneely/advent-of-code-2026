use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::html::{decode_entities, prompt};
use crate::http::{Client, Request};
use crate::{Day, Part, Result, YEAR};

const REQUEST_INTERVAL: Duration = Duration::from_secs(3);
const DEFAULT_WAIT: u64 = 60;

pub struct Site {
    root: PathBuf,
    _lock: File,
}

pub enum Confirmation {
    Submitted,
    Verified,
}

impl Site {
    pub fn open(cache: &Path) -> Result<Self> {
        let root = cache.join(YEAR.to_string());
        fs::create_dir_all(&root)?;
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(false);
        let lock = options.open(root.join(".lock"))?;
        lock.lock()?;
        Ok(Self { root, _lock: lock })
    }

    pub fn sync(&self, day: Day, refresh: bool) -> Result<()> {
        self.puzzle(day, refresh)?;
        self.input(day)?;
        Ok(())
    }

    pub fn prompt(&self, day: Day) -> Result<String> {
        self.puzzle(day, false)
    }

    pub fn input(&self, day: Day) -> Result<String> {
        let directory = self.day_dir(day);
        let path = directory.join("input.txt");
        if let Some(input) = read(&path)? {
            return Ok(input);
        }
        let client = Client::from_env()?;
        let input = self.request(&client, day, Request::Input)?;
        fs::create_dir_all(directory)?;
        write(&path, &input)?;
        Ok(input)
    }

    pub fn cached_input(&self, day: Day) -> Result<String> {
        let path = self.day_dir(day).join("input.txt");
        read(&path)?
            .ok_or_else(|| format!("missing input for day {day}. Run `just sync {day}`.").into())
    }

    pub fn submit(&self, day: Day, part: Part, answer: &str) -> Result<Confirmation> {
        let answer = answer.trim();
        if answer.is_empty() || answer.chars().any(char::is_control) {
            return Err("answer must be nonempty and fit on one line".into());
        }

        let directory = self.day_dir(day);
        let accepted = self.accepted_path(day, part);
        if let Some(previous) = read(&accepted)? {
            return verify_answer(&previous, answer);
        }
        if let Some(html) = read(&directory.join("puzzle.html"))?
            && let Some(previous) = saved_answer(&html, part)
        {
            write(&accepted, &previous)?;
            return verify_answer(&previous, answer);
        }

        let rejected = directory.join(format!("rejected-{part}.txt"));
        let mut wrong = read(&rejected)?.unwrap_or_default();
        if wrong.lines().any(|previous| previous == answer) {
            return Err("AoC previously rejected this answer".into());
        }

        let cooldown = self.root.join(".submit-after");
        let now = unix_seconds()?;
        if let Some(until) = read(&cooldown)? {
            let remaining = until.parse::<u64>()?.saturating_sub(now);
            if remaining > 0 {
                return Err(format!("wait {remaining}s before submitting again").into());
            }
        }

        let client = Client::from_env()?;
        fs::create_dir_all(directory)?;
        write(&cooldown, &(now + DEFAULT_WAIT).to_string())?;
        let html = self.request(&client, day, Request::Answer(part, answer))?;
        match Reply::parse(&html)? {
            Reply::Correct => {
                write(&accepted, answer)?;
                write(&cooldown, "0")?;
                Ok(Confirmation::Submitted)
            }
            Reply::Incorrect { wait, hint } => {
                wrong.push_str(answer);
                wrong.push('\n');
                write(&rejected, &wrong)?;
                write(&cooldown, &(unix_seconds()? + wait).to_string())?;
                Err(
                    format!("AoC rejected the answer{hint}. Wait {wait}s before submitting again.")
                        .into(),
                )
            }
            Reply::Wait(wait) => {
                write(&cooldown, &(unix_seconds()? + wait).to_string())?;
                Err(format!("AoC asks you to wait {wait}s before submitting again").into())
            }
            Reply::WrongLevel => {
                write(&cooldown, "0")?;
                self.fetch_puzzle(&client, day)?;
                let previous = read(&accepted)?;
                let previous = previous.ok_or("AoC says this part is locked or already solved")?;
                verify_answer(&previous, answer)
            }
        }
    }

    fn day_dir(&self, day: Day) -> PathBuf {
        self.root.join(format!("day-{:02}", day.index() + 1))
    }

    fn accepted_path(&self, day: Day, part: Part) -> PathBuf {
        self.day_dir(day).join(format!("accepted-{part}.txt"))
    }

    fn puzzle(&self, day: Day, refresh: bool) -> Result<String> {
        if !refresh {
            let directory = self.day_dir(day);
            let solved = self.accepted_path(day, Part::One).try_exists()?;
            let current = |text: &str| !solved || text.contains("\n--- Part Two ---\n");
            if let Some(text) = read(&directory.join("puzzle.txt"))? {
                if current(&text) {
                    return Ok(text);
                }
            } else if let Some(html) = read(&directory.join("puzzle.html"))?
                && (!solved || saved_answer(&html, Part::One).is_some())
            {
                return self.cache_puzzle(day, &html);
            }
        }
        let client = Client::from_env()?;
        self.fetch_puzzle(&client, day)
    }

    fn fetch_puzzle(&self, client: &Client, day: Day) -> Result<String> {
        let html = self.request(client, day, Request::Puzzle)?;
        self.cache_puzzle(day, &html)
    }

    fn cache_puzzle(&self, day: Day, html: &str) -> Result<String> {
        let text = prompt(html).map_err(|error| format!("day {day}: {error}"))?;
        let directory = self.day_dir(day);
        fs::create_dir_all(&directory)?;
        for part in Part::ALL {
            if let Some(answer) = saved_answer(html, part) {
                write(&self.accepted_path(day, part), &answer)?;
            }
        }
        write(&directory.join("puzzle.txt"), &text)?;
        Ok(text)
    }

    fn request(&self, client: &Client, day: Day, request: Request<'_>) -> Result<String> {
        let marker = self.root.join(".last-request");
        match fs::metadata(&marker) {
            Ok(metadata) => {
                let elapsed = metadata.modified()?.elapsed().unwrap_or_default();
                thread::sleep(REQUEST_INTERVAL.saturating_sub(elapsed));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        fs::write(marker, "")?;
        client.send(day, request)
    }
}

fn saved_answer(html: &str, part: Part) -> Option<String> {
    let code = html
        .split("<p>Your puzzle answer was <code>")
        .nth(part as usize)?;
    let (answer, _) = code.split_once("</code>")?;
    Some(decode_entities(answer).into_owned())
}

fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn write(path: &Path, text: &str) -> io::Result<()> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, text)?;
    fs::rename(temp, path)
}

fn unix_seconds() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn verify_answer(previous: &str, answer: &str) -> Result<Confirmation> {
    if previous == answer {
        Ok(Confirmation::Verified)
    } else {
        Err("answer differs from the answer AoC accepted".into())
    }
}

enum Reply {
    Correct,
    Incorrect { wait: u64, hint: &'static str },
    Wait(u64),
    WrongLevel,
}

impl Reply {
    fn parse(html: &str) -> Result<Self> {
        let article = html.split_once("<article>").map(|(_, rest)| rest);
        let article = article.and_then(|rest| rest.split_once("</article>"));
        let (message, _) = article.ok_or("AoC returned an unrecognized submission page")?;
        if message.contains("That's the right answer") {
            return Ok(Self::Correct);
        }
        if message.contains("That's not the right answer") {
            let hint = if message.contains("too high") {
                " (too high)"
            } else if message.contains("too low") {
                " (too low)"
            } else {
                ""
            };
            return Ok(Self::Incorrect {
                wait: wait_seconds(message),
                hint,
            });
        }
        if message.contains("You gave an answer too recently") {
            return Ok(Self::Wait(wait_seconds(message)));
        }
        if message.contains("You don't seem to be solving the right level") {
            return Ok(Self::WrongLevel);
        }
        Err("AoC returned an unrecognized submission response".into())
    }
}

fn wait_seconds(message: &str) -> u64 {
    let countdown = message.split_once("You have ").map(|(_, rest)| rest);
    let countdown = countdown.and_then(|rest| rest.split_once(" left to wait"));
    if let Some((duration, _)) = countdown {
        let seconds = duration.split_whitespace().filter_map(duration_token).sum();
        if seconds > 0 {
            return seconds;
        }
    }
    let minutes = message.split_once("Please wait ").map(|(_, rest)| rest);
    let minutes = minutes.and_then(|rest| rest.split_once(" minute"));
    match minutes {
        Some(("five", _)) => 300,
        Some(("one", _)) | None => DEFAULT_WAIT,
        Some((count, _)) => count.parse::<u64>().unwrap_or(1).saturating_mul(60),
    }
}

fn duration_token(token: &str) -> Option<u64> {
    if let Some(minutes) = token.strip_suffix('m') {
        return minutes.parse::<u64>().ok()?.checked_mul(60);
    }
    token.strip_suffix('s')?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::Reply;

    #[test]
    fn distinguishes_cooldown_from_an_incorrect_answer() {
        let too_early =
            "<article>You gave an answer too recently. You have 1m 3s left to wait.</article>";
        assert!(matches!(Reply::parse(too_early), Ok(Reply::Wait(63))));

        let wrong = "<article>That's not the right answer. Please wait one minute before trying again.</article>";
        let reply = Reply::parse(wrong);
        assert!(matches!(reply, Ok(Reply::Incorrect { wait: 60, .. })));
    }
}
