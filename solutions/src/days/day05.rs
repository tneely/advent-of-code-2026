use std::collections::HashSet;

use aoc_helper::Result;

use super::Parts;

const SAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

pub(super) const PARTS: Parts = Parts {
    one: solution!(part_one, SAMPLE_INPUT => 4268),
    two: solution!(part_two, SAMPLE_INPUT => 35332647),
};

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn from_string(btn: &str) -> Self {
        let btn = btn.trim_matches(['[', ']']);
        let btn = match btn {
            "oct" => return Self::Octal,
            "bksp" => return Self::Backspace,
            btn => btn,
        };

        if let Some(val) = btn.strip_prefix("*") {
            return Button::Multiply(val.parse().unwrap())
        }

        if let Some(val) = btn.strip_prefix("/") {
            return Button::Divide(val.parse().unwrap())
        }

        if let Some((a, b)) = btn.split_once("->") {
            return Button::Replace(a.parse().unwrap(), b.parse().unwrap())
        }

        Button::Append(btn.parse().unwrap())
    }

    fn apply(&self, val: usize) -> usize {
        match self {
            Button::Append(a) => val * 10 + a,
            Button::Multiply(m) => val * m,
            Button::Divide(d) => val / d,
            Button::Replace(a, b) => format!("{val}")
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{val:o}").parse().unwrap(),
            Button::Backspace => val / 10,
        }
    }
}

fn part_one(input: &str) -> Result<usize> {
    let mut seen = HashSet::new();
    let btns: Vec<Button> = input.split_whitespace().map(Button::from_string).collect();

    for btn1 in &btns {
        let start = btn1.apply(0);
        for btn2 in &btns {
            let next = btn2.apply(start);
            for btn3 in &btns {
                seen.insert(btn3.apply(next));
            }
        }
    }

    Ok(seen.into_iter().sum())
}

fn part_two(input: &str) -> Result<usize> {
    let mut seen = HashSet::new();
    let btns: Vec<Button> = input.split_whitespace().map(Button::from_string).collect();

    fn push(btns: &[Button], seen: &mut HashSet<usize>, val: usize, depth: usize) {
        if val >= 10000 || seen.contains(&val) {
            return;
        }

        seen.insert(val);
        for btn in btns {
            push(btns, seen, btn.apply(val), depth + 1)
        }
    }

    push(&btns, &mut seen, 0, 0);
    Ok(seen.into_iter().sum())
}
