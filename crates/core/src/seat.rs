//! 座席（風）と、4席ぶんの値。

use std::ops::{Index, IndexMut};

use crate::meld::Relative;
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

/// 4席ぶんの値。席の風（`Wind`）で添字を引く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Seats<T>([T; 4]);

impl<T> Seats<T> {
    /// 4席それぞれに、`f` で作った値を入れる。
    pub fn from_fn(mut f: impl FnMut() -> T) -> Seats<T> {
        Seats(std::array::from_fn(|_| f()))
    }
}

impl<T> From<[T; 4]> for Seats<T> {
    fn from(values: [T; 4]) -> Seats<T> {
        Seats(values)
    }
}

impl<T> Index<Wind> for Seats<T> {
    type Output = T;

    fn index(&self, wind: Wind) -> &T {
        &self.0[wind.index()]
    }
}

impl<T> IndexMut<Wind> for Seats<T> {
    fn index_mut(&mut self, wind: Wind) -> &mut T {
        &mut self.0[wind.index()]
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

/// 4人ぶんの値。固定の席（`PlayerId`）で添字を引く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Players<T>([T; 4]);

impl<T> From<[T; 4]> for Players<T> {
    fn from(values: [T; 4]) -> Players<T> {
        Players(values)
    }
}

impl<T> Index<PlayerId> for Players<T> {
    type Output = T;

    fn index(&self, id: PlayerId) -> &T {
        &self.0[usize::from(id.0)]
    }
}

impl<T> IndexMut<PlayerId> for Players<T> {
    fn index_mut(&mut self, id: PlayerId) -> &mut T {
        &mut self.0[usize::from(id.0)]
    }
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
