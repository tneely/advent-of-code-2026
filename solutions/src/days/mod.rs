use aoc_helper::{Day, Part, Result};

type Solver = fn(&str) -> Result<String>;

pub(super) struct Sample {
    pub(super) input: &'static str,
    pub(super) expected: fn() -> String,
}

pub(super) struct Solution {
    pub(super) solve: Option<Solver>,
    pub(super) samples: &'static [Sample],
}

impl Solution {
    const EMPTY: Self = Self {
        solve: None,
        samples: &[],
    };
}

pub(super) struct Parts {
    one: Solution,
    two: Solution,
}

impl Parts {
    const EMPTY: Self = Self {
        one: Solution::EMPTY,
        two: Solution::EMPTY,
    };

    pub(super) fn get(&self, part: Part) -> &Solution {
        match part {
            Part::One => &self.one,
            Part::Two => &self.two,
        }
    }
}

macro_rules! solution {
    ($solve:path $(, $input:expr => $expected:expr)* $(,)?) => {
        $crate::days::Solution {
            solve: Some(|input| $solve(input).map(|answer| ToString::to_string(&answer))),
            samples: &[
                $($crate::days::Sample {
                    input: $input,
                    expected: || ToString::to_string(&$expected),
                }),*
            ],
        }
    };
}

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

macro_rules! days {
    ($($module:ident),+ $(,)?) => {
        static DAYS: [Parts; Day::COUNT] = [$($module::PARTS),+];
    };
}

days!(
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12
);

pub(super) fn solutions(day: Day) -> &'static Parts {
    &DAYS[day.index()]
}
