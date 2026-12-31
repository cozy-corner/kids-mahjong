//! 座席（風）と、4席ぶんの値。

use std::ops::{Index, IndexMut};

use crate::mianzi::Relative;
use crate::tile::Honor;

/// 風。座席と、場風・自風の区別に使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wind {
    /// 東。
    East,
    /// 南。
    South,
    /// 西。
    West,
    /// 北。
    North,
}

impl Wind {
    /// 東・南・西・北の順に並べた全4風。
    pub const ALL: [Wind; 4] = [Wind::East, Wind::South, Wind::West, Wind::North];

    fn index(self) -> usize {
        self as usize
    }

    /// この風の席から見て、`relative` の位置にある席の風を返す。
    pub fn shift(self, relative: Relative) -> Wind {
        let steps = match relative {
            Relative::Next => 1,
            Relative::Across => 2,
            Relative::Prev => 3,
        };
        Wind::ALL[(self.index() + steps) % 4]
    }

    /// この風の席から見て、`other` の席がある位置。同じ席なら `None`。`self.shift(r) == other` となる `r` を返す。
    pub fn relative_to(self, other: Wind) -> Option<Relative> {
        match (other.index() + 4 - self.index()) % 4 {
            1 => Some(Relative::Next),
            2 => Some(Relative::Across),
            3 => Some(Relative::Prev),
            _ => None,
        }
    }

    /// この風に対応する字牌を返す。
    pub fn honor(self) -> Honor {
        match self {
            Wind::East => Honor::East,
            Wind::South => Honor::South,
            Wind::West => Honor::West,
            Wind::North => Honor::North,
        }
    }
}

macro_rules! four_values {
    ($(#[$doc:meta])* $name:ident, $index:ty, |$i:ident| $position:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub struct $name<T>([T; 4]);

        impl<T> From<[T; 4]> for $name<T> {
            fn from(values: [T; 4]) -> $name<T> {
                $name(values)
            }
        }

        impl<T> Index<$index> for $name<T> {
            type Output = T;

            fn index(&self, $i: $index) -> &T {
                &self.0[$position]
            }
        }

        impl<T> IndexMut<$index> for $name<T> {
            fn index_mut(&mut self, $i: $index) -> &mut T {
                &mut self.0[$position]
            }
        }
    };
}

four_values! {
    /// 4席ぶんの値。席の風（`Wind`）で添字を引く。
    Seats, Wind, |wind| wind.index()
}

impl<T> Seats<T> {
    /// 4席それぞれに、`f` で作った値を入れる。
    pub fn from_fn(mut f: impl FnMut() -> T) -> Seats<T> {
        Seats(std::array::from_fn(|_| f()))
    }
}

/// 固定の席。0〜3。局が進んでも変わらず、`Wind`（その局の門風）とは区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(u8);

impl PlayerId {
    /// 全4席。
    pub const ALL: [PlayerId; 4] = [PlayerId(0), PlayerId(1), PlayerId(2), PlayerId(3)];

    /// `n` から席を作る。3を超えれば `None`。
    pub fn new(n: u8) -> Option<PlayerId> {
        (n < 4).then_some(PlayerId(n))
    }

    /// 席の番号を返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

four_values! {
    /// 4人ぶんの値。固定の席（`PlayerId`）で添字を引く。
    Players, PlayerId, |id| usize::from(id.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_fn_fills_each_seat_with_its_own_value() {
        let mut n = 0;
        let seats = Seats::from_fn(|| {
            n += 1;
            vec![n]
        });
        for (wind, expected) in Wind::ALL.into_iter().zip(1..) {
            assert_eq!(seats[wind], vec![expected]);
        }
    }

    #[test]
    fn shift_follows_seat_order() {
        assert_eq!(Wind::East.shift(Relative::Next), Wind::South);
        assert_eq!(Wind::West.shift(Relative::Across), Wind::East);
        assert_eq!(Wind::East.shift(Relative::Prev), Wind::North);
        assert_eq!(Wind::North.shift(Relative::Next), Wind::East);
    }

    #[test]
    fn relative_to_is_the_inverse_of_shift() {
        for from in Wind::ALL {
            for relative in [Relative::Next, Relative::Across, Relative::Prev] {
                assert_eq!(from.relative_to(from.shift(relative)), Some(relative));
            }
            assert_eq!(from.relative_to(from), None);
        }
    }

    #[test]
    fn seats_are_indexed_by_wind() {
        let mut s = Seats::from([1, 2, 3, 4]);
        assert_eq!(s[Wind::West], 3);
        s[Wind::North] += 10;
        assert_eq!(s, Seats::from([1, 2, 3, 14]));
    }

    #[test]
    fn player_id_is_range_checked() {
        assert_eq!(PlayerId::new(3).map(PlayerId::get), Some(3));
        assert_eq!(PlayerId::new(4), None);
        assert_eq!(PlayerId::ALL.map(PlayerId::get), [0, 1, 2, 3]);
    }

    #[test]
    fn players_are_indexed_by_player_id() {
        let mut p = Players::from([1, 2, 3, 4]);
        let id = |n| PlayerId::new(n).unwrap();
        assert_eq!(p[id(2)], 3);
        p[id(0)] += 10;
        assert_eq!(p, Players::from([11, 2, 3, 4]));
    }
}
