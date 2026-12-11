use aoc_helper::{Result, parse};

use super::Parts;

const WILDCARD: char = '?';

const SAMPLE_INPUT_1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

const SAMPLE_INPUT_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

pub(super) const PARTS: Parts = Parts {
    one: solution!(part_one, SAMPLE_INPUT_1 => 16),
    two: solution!(part_two, SAMPLE_INPUT_2 => 16),
};

fn solve(barcode: String) -> usize {
    let len = barcode.len();

    'outer: for chunk_size in 1..=len {
        let mut slots: Vec<Option<char>> = vec![None; chunk_size];
        for (i, char) in barcode.chars().enumerate() {
            match (char, &mut slots[i % chunk_size]) {
                (WILDCARD, _) => continue,
                (_, Some(slot_char)) if char == *slot_char => continue,
                (_, Some(_)) => continue 'outer,
                (char, slot @ None) => *slot = Some(char),
            }
        }
        return chunk_size;
    }

    barcode.len()
}

fn part_one(input: &str) -> Result<usize> {
    let values = parse::lines::<String>(input)?;
    let sum = values.into_iter().map(solve).sum();
    Ok(sum)
}

fn part_two(input: &str) -> Result<usize> {
    let barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    Ok(solve(barcode))
}
