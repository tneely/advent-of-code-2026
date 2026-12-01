use std::fmt::{self, Display, Formatter};
use std::str::FromStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::Result;

pub const YEAR: u16 = 2026;
const FIRST_UNLOCK: Duration = Duration::from_secs(1_796_101_200); // December 1 at midnight EST
const SECONDS_PER_DAY: u64 = 86_400;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Day(u8);

impl Day {
    pub const COUNT: usize = 12;

    pub fn released(now: SystemTime) -> impl DoubleEndedIterator<Item = Self> {
        let since_epoch = now.duration_since(UNIX_EPOCH).ok();
        let elapsed = since_epoch.and_then(|time| time.checked_sub(FIRST_UNLOCK));
        let count = elapsed.map_or(0, |time| 1 + time.as_secs() / SECONDS_PER_DAY);
        (1..=count.min(Self::COUNT as u64) as u8).map(Self)
    }

    pub fn select_released(now: SystemTime, requested: Option<Self>) -> Result<Self> {
        let latest = Self::released(now)
            .next_back()
            .ok_or("day 1 has yet to unlock")?;
        let day = requested.unwrap_or(latest);
        if day > latest {
            return Err(
                format!("day {day} has yet to unlock. Latest released day is {latest}.").into(),
            );
        }
        Ok(day)
    }

    pub fn index(self) -> usize {
        usize::from(self.0 - 1)
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Day {
    type Err = Box<dyn std::error::Error>;

    fn from_str(value: &str) -> Result<Self> {
        match value.parse::<u8>() {
            Ok(day) if (1..=Self::COUNT).contains(&usize::from(day)) => Ok(Self(day)),
            _ => Err(format!("day must be between 1 and {}", Self::COUNT).into()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    One = 1,
    Two = 2,
}

impl Part {
    pub const ALL: [Self; 2] = [Self::One, Self::Two];
}

impl Display for Part {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        (*self as u8).fmt(f)
    }
}

impl FromStr for Part {
    type Err = Box<dyn std::error::Error>;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "1" => Ok(Self::One),
            "2" => Ok(Self::Two),
            _ => Err("part must be 1 or 2".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_a_day_at_each_est_midnight() {
        let unlock = UNIX_EPOCH + FIRST_UNLOCK;
        let before = unlock - Duration::from_secs(1);
        let overnight = unlock + Duration::from_secs(SECONDS_PER_DAY - 1);
        let day_two = overnight + Duration::from_secs(1);
        let next_year = unlock + Duration::from_secs(366 * SECONDS_PER_DAY);

        assert_eq!(Day::released(before).next(), None);
        assert_eq!(Day::released(unlock).next_back(), Some(Day(1)));
        assert_eq!(Day::released(overnight).next_back(), Some(Day(1)));
        assert_eq!(Day::released(day_two).next_back(), Some(Day(2)));
        assert_eq!(Day::released(next_year).count(), Day::COUNT);
    }
}
