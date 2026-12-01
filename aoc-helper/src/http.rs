use std::env;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::{Day, Part, Result, YEAR};

pub(crate) enum Request<'a> {
    Input,
    Puzzle,
    Answer(Part, &'a str),
}

pub(crate) struct Client {
    session: String,
    contact: String,
}

impl Client {
    pub(crate) fn from_env() -> Result<Self> {
        let session = env::var("AOC_SESSION")
            .map_err(|_| "set and export AOC_SESSION with your session cookie")?;
        let contact = env::var("AOC_CONTACT")
            .map_err(|_| "set and export AOC_CONTACT with your email or repo URL")?;
        let cookie_octet =
            |byte: u8| byte.is_ascii_graphic() && !matches!(byte, b'"' | b',' | b';' | b'\\');
        if session.is_empty() || !session.bytes().all(cookie_octet) {
            return Err("AOC_SESSION must contain the session cookie value".into());
        }
        let printable = contact
            .bytes()
            .all(|byte| byte == b' ' || byte.is_ascii_graphic());
        if contact.trim().is_empty() || !printable {
            return Err("AOC_CONTACT must contain a printable email or repo URL".into());
        }
        Ok(Self { session, contact })
    }

    pub(crate) fn send(&self, day: Day, request: Request<'_>) -> Result<String> {
        let mut command = Command::new("curl");
        command.args(["--disable", "--silent", "--show-error", "--max-time", "30"]);
        command.args([
            "--proto",
            "=https",
            "--header",
            "@-",
            "--write-out",
            "\n%{content_type}\n%{http_code}",
        ]);
        command.env_remove("AOC_SESSION");
        command.stdin(Stdio::piped());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
        command.arg("--user-agent");
        command.arg(format!("aoc-{YEAR}-rust (contact: {})", self.contact));

        let (suffix, media_type) = match request {
            Request::Input => ("/input", "text/plain"),
            Request::Puzzle => ("", "text/html"),
            Request::Answer(part, answer) => {
                command.arg("--data-urlencode").arg(format!("level={part}"));
                command
                    .arg("--data-urlencode")
                    .arg(format!("answer={answer}"));
                ("/answer", "text/html")
            }
        };
        command.arg(format!("https://adventofcode.com/{YEAR}/day/{day}{suffix}"));
        let mut child = command
            .spawn()
            .map_err(|error| format!("starting curl: {error}"))?;

        // Feed the cookie through stdin to keep it out of curl's process arguments.
        let mut stdin = child.stdin.take().expect("curl stdin is piped");
        let cookie = writeln!(stdin, "Cookie: session={}", self.session);
        drop(stdin);
        let response = child.wait_with_output()?;
        if !response.status.success() {
            return Err(String::from_utf8_lossy(&response.stderr)
                .trim()
                .to_owned()
                .into());
        }
        cookie?;

        decode_response(String::from_utf8(response.stdout)?, media_type)
    }
}

fn decode_response(response: String, expected_type: &str) -> Result<String> {
    let (response, status) = response
        .rsplit_once('\n')
        .ok_or("missing AoC HTTP status")?;
    match status {
        "200" => {}
        "400" | "401" | "403" => {
            return Err(format!("AoC returned HTTP {status}; check AOC_SESSION").into());
        }
        "429" => return Err("AoC returned HTTP 429; wait before trying again".into()),
        _ => return Err(format!("AoC returned HTTP {status}").into()),
    }
    let (body, content_type) = response
        .rsplit_once('\n')
        .ok_or("missing AoC content type")?;
    let media_type = content_type.split(';').next().unwrap_or_default();
    if !media_type.eq_ignore_ascii_case(expected_type) || body.trim().is_empty() {
        return Err(format!("expected a nonempty AoC {expected_type} response").into());
    }
    Ok(body.to_owned())
}
