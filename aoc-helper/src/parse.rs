use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

#[derive(Debug)]
pub struct ParseError<E> {
    kind: &'static str,
    position: usize,
    source: E,
}

impl<E: Display> Display for ParseError<E> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.kind, self.position, self.source)
    }
}

impl<E: Error + 'static> Error for ParseError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

pub fn lines<T: FromStr>(input: &str) -> Result<Vec<T>, ParseError<T::Err>> {
    parse_each(input.lines(), "line")
}

pub fn tokens<T: FromStr>(input: &str) -> Result<Vec<T>, ParseError<T::Err>> {
    parse_each(input.split_whitespace(), "token")
}

fn parse_each<'a, T: FromStr>(
    values: impl Iterator<Item = &'a str>,
    kind: &'static str,
) -> Result<Vec<T>, ParseError<T::Err>> {
    values
        .enumerate()
        .map(|(index, value)| {
            value.parse().map_err(|source| ParseError {
                kind,
                position: index + 1,
                source,
            })
        })
        .collect()
}
