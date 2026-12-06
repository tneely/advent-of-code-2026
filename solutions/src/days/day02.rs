use aoc_helper::Result;

use super::Parts;

pub(super) const PARTS: Parts = Parts {
    one: solution!(part_one, "obbvb" => 16),
    two: solution!(part_two, "rybryb" => 32),
};

fn part_one(input: &str) -> Result<i32> {
    let distance = input.chars().fold(0, |dist, c| {
        let current = dist % 6;

        let next = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => return dist, // ignore invalid steps for now
        };

        let diff: i32 = next - current;
        let step = if diff.is_positive() {
            diff
        } else {
            diff + 6
        };

        dist + step
    });

    Ok(distance)
}

fn part_two(input: &str) -> Result<i32> {
    let mut counts = [0; 6];
    for c in input.chars() {
        let i = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => continue, // ignore invalid steps for now
        };
        counts[i] += 1;
    }

    let mut distance = 0;
    let mut prev = 0;

    for current in [0, 5, 4, 3, 2, 1] {
        let repeats = counts[current] - 1;
        if repeats < 0 {
            continue;
        }

        let diff = current as i32 - prev;
        let step = if diff.is_positive() {
            diff
        } else {
            diff + 6
        };

        distance += step + repeats * 6;
        prev = current as i32;
    }

    Ok(distance)
}
