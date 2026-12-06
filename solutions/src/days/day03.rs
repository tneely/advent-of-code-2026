use aoc_helper::{Result, parse};

use super::Parts;

type Coord = (usize, usize);

const TREE: char = '#';
const SAMPLE_INPUT: &str = "\
#...#
.....
.....
.....
#...#
";

pub(super) const PARTS: Parts = Parts {
    one: solution!(part_one, SAMPLE_INPUT => 1),
    two: solution!(part_two, SAMPLE_INPUT => 1),
};

fn part_one(input: &str) -> Result<u32> {
    let rows = parse::lines::<String>(input)?;

    let is_tree = |coords: Coord| {
        rows.get(coords.1).and_then(|row| row.chars().nth(coords.0)).is_some_and(|c| c == TREE)
    };

    let scan = |ul: Coord, ur: Coord, ll: Coord, lr: Coord| {
        let mut squares = 0;

        for y in 0..rows.len() {
            for x in 0..rows[y].len() {
                let is_ul = is_tree((ul.0 + x, ul.1 + y));
                let is_ur = is_tree((ur.0 + x, ur.1 + y));
                let is_ll = is_tree((ll.0 + x, ll.1 + y));
                let is_lr = is_tree((lr.0 + x, lr.1 + y));
                squares += (is_ul & is_ur & is_ll & is_lr) as u32;
            }
        }

        squares
    };
    
    let mut squares = 0;
    for square in 1..=rows.len() {
        squares += scan((0, 0), (square, 0), (0, square), (square, square));
    }

    Ok(squares)
}

fn part_two(input: &str) -> Result<u32> {
        let rows = parse::lines::<String>(input)?;

    let is_tree = |coords: Coord| {
        rows.get(coords.1).and_then(|row| row.chars().nth(coords.0)).is_some_and(|c| c == TREE)
    };

    let scan = |ul: Coord, ur: Coord, ll: Coord, lr: Coord| {
        let mut squares = 0;

        for y in 0..rows.len() {
            for x in 0..rows[y].len() {
                let is_ul = is_tree((ul.0 + x, ul.1 + y));
                let is_ur = is_tree((ur.0 + x, ur.1 + y));
                let is_ll = is_tree((ll.0 + x, ll.1 + y));
                let is_lr = is_tree((lr.0 + x, lr.1 + y));
                squares += (is_ul & is_ur & is_ll & is_lr) as u32;
            }
        }

        squares
    };
    
    let mut squares = 0;
    for dx in 1..rows.len() {
        for dy in 0..rows.len() - dx {
            squares += scan(
                (dy, 0),
                (dx + dy, dy),
                (0, dx),
                (dx, dx + dy),
            );
        }
    }

    Ok(squares)
}
