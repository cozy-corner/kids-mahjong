use std::ops::{Index, IndexMut};

use crate::meld::Meld;
use crate::tile::{Honor, Rank, Run, Suit, TileCount, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TileTotal(u8);

impl TileTotal {
    pub(crate) const FULL_HAND: TileTotal = TileTotal(14);
    const MAX: TileTotal = TileTotal(136);

    pub(crate) fn new(n: usize) -> Option<TileTotal> {
        u8::try_from(n)
            .ok()
            .filter(|&n| n <= TileTotal::MAX.0)
            .map(TileTotal)
    }

    pub(crate) fn next(self) -> Option<TileTotal> {
        TileTotal::new(usize::from(self.0) + 1)
    }

    fn sum(counts: impl Iterator<Item = TileCount>) -> TileTotal {
        TileTotal(counts.map(TileCount::get).sum())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct SetCount(u8);

impl SetCount {
    pub(crate) const ZERO: SetCount = SetCount(0);
    pub(crate) const ONE: SetCount = SetCount(1);
    pub(crate) const TWO: SetCount = SetCount(2);
    pub(crate) const THREE: SetCount = SetCount(3);
    pub(crate) const FOUR: SetCount = SetCount(4);

    pub(crate) fn new(n: usize) -> Option<SetCount> {
        u8::try_from(n)
            .ok()
            .filter(|&n| n <= SetCount::FOUR.0)
            .map(SetCount)
    }

    pub(crate) fn of<T>(sets: &[T; 4], mut holds: impl FnMut(&T) -> bool) -> SetCount {
        sets.iter().fold(SetCount::ZERO, |n, set| {
            if holds(set) { SetCount(n.0 + 1) } else { n }
        })
    }

    pub(crate) fn identical_pairs<T: PartialEq>(sets: &[Option<T>; 4]) -> SetCount {
        let mut pairs: u8 = 0;
        for (i, item) in sets.iter().enumerate() {
            let Some(item) = item else {
                continue;
            };
            let first = !sets[..i].iter().flatten().any(|earlier| earlier == item);
            if first {
                let copies = sets.iter().flatten().filter(|other| *other == item);
                pairs += copies.fold(0u8, |n, _| n + 1) / 2;
            }
        }
        SetCount(pairs)
    }

    pub(crate) fn concealed_capacity(self) -> TileTotal {
        TileTotal(TileTotal::FULL_HAND.0 - 3 * self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MeldList {
    melds: Vec<Meld>,
    count: SetCount,
}

impl MeldList {
    pub(crate) fn new(melds: Vec<Meld>) -> Option<MeldList> {
        let count = SetCount::new(melds.len())?;
        Some(MeldList { melds, count })
    }

    pub(crate) fn as_slice(&self) -> &[Meld] {
        &self.melds
    }

    pub(crate) fn count(&self) -> SetCount {
        self.count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct SuitMap<T>([T; 3]);

impl<T> SuitMap<T> {
    pub(crate) fn from_fn(f: impl FnMut(Suit) -> T) -> SuitMap<T> {
        SuitMap(Suit::ALL.map(f))
    }
}

impl<T> Index<Suit> for SuitMap<T> {
    type Output = T;

    fn index(&self, suit: Suit) -> &T {
        &self.0[suit as usize]
    }
}

impl<T> IndexMut<Suit> for SuitMap<T> {
    fn index_mut(&mut self, suit: Suit) -> &mut T {
        &mut self.0[suit as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RankCounts([TileCount; 9]);

impl RankCounts {
    pub(crate) fn from_fn(f: impl FnMut(Rank) -> TileCount) -> RankCounts {
        RankCounts(Rank::ALL.map(f))
    }

    pub(crate) fn total(&self) -> TileTotal {
        TileTotal::sum(self.0.into_iter())
    }

    pub(crate) fn without(mut self, rank: Rank, n: TileCount) -> Option<RankCounts> {
        self[rank] = self[rank].checked_sub(n)?;
        Some(self)
    }

    pub(crate) fn without_run(self, run: Run) -> Option<RankCounts> {
        run.ranks()
            .into_iter()
            .try_fold(self, |counts, rank| counts.without(rank, TileCount::ONE))
    }
}

impl Index<Rank> for RankCounts {
    type Output = TileCount;

    fn index(&self, rank: Rank) -> &TileCount {
        &self.0[rank.offset()]
    }
}

impl IndexMut<Rank> for RankCounts {
    fn index_mut(&mut self, rank: Rank) -> &mut TileCount {
        &mut self.0[rank.offset()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct TileCounts {
    numbers: SuitMap<RankCounts>,
    honors: [TileCount; 7],
}

impl TileCounts {
    pub(crate) fn suit(&self, suit: Suit) -> RankCounts {
        self.numbers[suit]
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (TileKind, TileCount)> + '_ {
        TileKind::all().map(|kind| (kind, self[kind]))
    }

    pub(crate) fn total(&self) -> TileTotal {
        TileTotal::sum(self.iter().map(|(_, n)| n))
    }

    pub(crate) fn with_one(mut self, kind: TileKind) -> Option<TileCounts> {
        self[kind] = self[kind].checked_add(TileCount::ONE)?;
        Some(self)
    }

    pub(crate) fn without(mut self, kind: TileKind, n: TileCount) -> Option<TileCounts> {
        self[kind] = self[kind].checked_sub(n)?;
        Some(self)
    }
}

impl Index<TileKind> for TileCounts {
    type Output = TileCount;

    fn index(&self, kind: TileKind) -> &TileCount {
        match kind {
            TileKind::Number(suit, rank) => &self.numbers[suit][rank],
            TileKind::Honor(honor) => &self.honors[honor_offset(honor)],
        }
    }
}

impl IndexMut<TileKind> for TileCounts {
    fn index_mut(&mut self, kind: TileKind) -> &mut TileCount {
        match kind {
            TileKind::Number(suit, rank) => &mut self.numbers[suit][rank],
            TileKind::Honor(honor) => &mut self.honors[honor_offset(honor)],
        }
    }
}

fn honor_offset(honor: Honor) -> usize {
    honor as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_stay_within_four_copies() {
        let m1 = TileKind::Number(Suit::Man, Rank::ONE);
        let full = (0..4).try_fold(TileCounts::default(), |c, _| c.with_one(m1));
        let full = full.unwrap();
        assert_eq!(full[m1], TileCount::FOUR);
        assert_eq!(full.with_one(m1), None);
        assert_eq!(full.total(), TileTotal::new(4).unwrap());
        assert_eq!(full.suit(Suit::Man)[Rank::ONE], TileCount::FOUR);
        assert_eq!(full.suit(Suit::Pin).total(), TileTotal::new(0).unwrap());
        let two = full.without(m1, TileCount::TWO).unwrap();
        assert_eq!(two[m1], TileCount::TWO);
        assert_eq!(two.without(m1, TileCount::THREE), None);
    }

    #[test]
    fn tile_totals_are_range_checked() {
        assert_eq!(TileTotal::new(14), Some(TileTotal::FULL_HAND));
        assert_eq!(TileTotal::new(137), None);
        assert_eq!(TileTotal::MAX.next(), None);
    }

    #[test]
    fn set_counts_stay_within_four() {
        assert_eq!(SetCount::new(5), None);
        assert_eq!(SetCount::new(4), Some(SetCount::FOUR));
        assert_eq!(SetCount::of(&[1, 2, 3, 4], |&n| n > 1), SetCount::THREE);
        let pairs = |sets: [Option<u8>; 4]| SetCount::identical_pairs(&sets);
        assert_eq!(pairs([Some(1), Some(1), Some(1), Some(1)]), SetCount::TWO);
        assert_eq!(pairs([Some(1), Some(2), Some(1), Some(1)]), SetCount::ONE);
        assert_eq!(pairs([Some(1), None, Some(2), None]), SetCount::ZERO);
        assert_eq!(pairs([Some(2), Some(1), Some(2), Some(1)]), SetCount::TWO);
        let capacity = |n| SetCount::new(n).unwrap().concealed_capacity();
        assert_eq!(capacity(0), TileTotal::FULL_HAND);
        assert_eq!(capacity(4), TileTotal::new(2).unwrap());
    }

    #[test]
    fn runs_need_every_rank() {
        let counts = RankCounts::from_fn(|r| {
            if r == Rank::THREE {
                TileCount::ZERO
            } else {
                TileCount::ONE
            }
        });
        let run = |r| Run::starting_at(r).unwrap();
        assert_eq!(counts.without_run(run(Rank::TWO)), None);
        let rest = counts.without_run(run(Rank::FOUR)).unwrap();
        assert_eq!(rest.total(), TileTotal::new(5).unwrap());
        assert_eq!(rest[Rank::FIVE], TileCount::ZERO);
    }

    #[test]
    fn kinds_iterate_in_notation_order() {
        let counts = TileCounts::default();
        let kinds: Vec<TileKind> = counts.iter().map(|(k, _)| k).collect();
        assert_eq!(kinds.len(), 34);
        assert_eq!(kinds[0], TileKind::Number(Suit::Man, Rank::ONE));
        assert_eq!(kinds[33], TileKind::Honor(Honor::Red));
    }
}
