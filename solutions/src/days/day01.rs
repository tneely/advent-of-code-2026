use std::collections::HashMap;

use aoc_helper::{Result, parse};
use super::{Parts, Sample, Solution};

const SAMPLE_INPUT: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

pub(super) const PARTS: Parts = Parts {
    one: Solution {
        solve: Some(part_one),
        samples: &[Sample {
            input: SAMPLE_INPUT,
            expected: "186276",
        }],
    },
    two: Solution {
        solve: Some(part_two),
        samples: &[Sample {
            input: SAMPLE_INPUT,
            expected: "193050",
        }],
    },
};

fn part_one(input: &str) -> Result<String> {
    let values = parse::lines::<u32>(input)?;
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_by_key(|e| e.1);
    let freq = counts.last_chunk::<3>().ok_or("not enough values")?;

    Ok(freq.iter().fold(1, |acc, e| acc * e.0 ).to_string())
}

fn part_two(input: &str) -> Result<String> {
    let values = parse::lines::<u32>(input)?;
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.iter().collect();
    counts.sort_by_key(|e| e.1);
    let freq = counts.first_chunk::<3>().ok_or("not enough values")?;

    Ok(freq.iter().fold(1, |acc, e| acc * e.0 ).to_string())
}
