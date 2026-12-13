use std::ops::{Index, IndexMut};

use crate::meld::Relative;
use crate::tile::Honor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wind {
    East,
    South,
    West,
    North,
}

impl Wind {
    pub const ALL: [Wind; 4] = [Wind::East, Wind::South, Wind::West, Wind::North];

    fn next(self) -> Wind {
        match self {
            Wind::East => Wind::South,
            Wind::South => Wind::West,
            Wind::West => Wind::North,
            Wind::North => Wind::East,
        }
    }

    pub fn shift(self, relative: Relative) -> Wind {
        match relative {
            Relative::Next => self.next(),
            Relative::Across => self.next().next(),
            Relative::Prev => self.next().next().next(),
        }
    }

    pub fn honor(self) -> Honor {
        match self {
            Wind::East => Honor::East,
            Wind::South => Honor::South,
            Wind::West => Honor::West,
            Wind::North => Honor::North,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Seats<T>([T; 4]);

impl<T> From<[T; 4]> for Seats<T> {
    fn from(values: [T; 4]) -> Seats<T> {
        Seats(values)
    }
}

impl<T> Index<Wind> for Seats<T> {
    type Output = T;

    fn index(&self, wind: Wind) -> &T {
        &self.0[wind as usize]
    }
}

impl<T> IndexMut<Wind> for Seats<T> {
    fn index_mut(&mut self, wind: Wind) -> &mut T {
        &mut self.0[wind as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_follows_seat_order() {
        assert_eq!(Wind::East.shift(Relative::Next), Wind::South);
        assert_eq!(Wind::West.shift(Relative::Across), Wind::East);
        assert_eq!(Wind::East.shift(Relative::Prev), Wind::North);
        assert_eq!(Wind::North.shift(Relative::Next), Wind::East);
    }

    #[test]
    fn seats_are_indexed_by_wind() {
        let mut s = Seats::from([1, 2, 3, 4]);
        assert_eq!(s[Wind::West], 3);
        s[Wind::North] += 10;
        assert_eq!(s, Seats::from([1, 2, 3, 14]));
    }
}
