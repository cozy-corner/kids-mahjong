use std::ops::Add;

use crate::counts::{RankCounts, TileCounts};
use crate::hand::Hand;
use crate::meld::Meld;
use crate::tile::{Honor, Rank, Run, Suit, Tile, TileCount, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shanten(i8);

impl Shanten {
    pub const COMPLETE: Shanten = Shanten(-1);
    pub const TENPAI: Shanten = Shanten(0);

    pub const FARTHEST: Shanten = Shanten(13);

    pub fn new(n: i8) -> Option<Shanten> {
        (Shanten::COMPLETE.0..=Shanten::FARTHEST.0)
            .contains(&n)
            .then_some(Shanten(n))
    }

    pub fn get(self) -> i8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Blocks {
    complete: u8,
    partial: u8,
    isolated: u8,
}

impl Blocks {
    const COMPLETE: Blocks = Blocks {
        complete: 1,
        partial: 0,
        isolated: 0,
    };
    const PARTIAL: Blocks = Blocks {
        complete: 0,
        partial: 1,
        isolated: 0,
    };
    const ISOLATED: Blocks = Blocks {
        complete: 0,
        partial: 0,
        isolated: 1,
    };

    fn take(&mut self) -> SetSlot {
        if let Some(n) = self.complete.checked_sub(1) {
            self.complete = n;
            SetSlot::Complete
        } else if let Some(n) = self.partial.checked_sub(1) {
            self.partial = n;
            SetSlot::Partial
        } else if let Some(n) = self.isolated.checked_sub(1) {
            self.isolated = n;
            SetSlot::Isolated
        } else {
            SetSlot::Empty
        }
    }

    fn is_empty(self) -> bool {
        self == Blocks::default()
    }
}

impl Add for Blocks {
    type Output = Blocks;

    fn add(self, other: Blocks) -> Blocks {
        Blocks {
            complete: self.complete + other.complete,
            partial: self.partial + other.partial,
            isolated: self.isolated + other.isolated,
        }
    }
}

#[derive(Clone, Copy)]
enum SetSlot {
    Empty,
    Isolated,
    Partial,
    Complete,
}

impl SetSlot {
    fn useful(self) -> i8 {
        match self {
            SetSlot::Empty => 0,
            SetSlot::Isolated => 1,
            SetSlot::Partial => 2,
            SetSlot::Complete => 3,
        }
    }
}

#[derive(Clone, Copy)]
enum HeadSlot {
    Empty,
    Isolated,
    Pair,
}

impl HeadSlot {
    fn useful(self) -> i8 {
        match self {
            HeadSlot::Empty => 0,
            HeadSlot::Isolated => 1,
            HeadSlot::Pair => 2,
        }
    }
}

#[derive(Clone, Copy)]
enum PairSlot {
    Empty,
    Single,
    Pair,
}

impl PairSlot {
    fn useful(self) -> i8 {
        match self {
            PairSlot::Empty => 0,
            PairSlot::Single => 1,
            PairSlot::Pair => 2,
        }
    }
}

#[derive(Clone, Copy)]
struct Useful(i8);

impl Useful {
    fn regular(sets: [SetSlot; 4], head: HeadSlot) -> Useful {
        Useful(sets.map(SetSlot::useful).iter().sum::<i8>() + head.useful())
    }

    fn chiitoi(slots: [PairSlot; 7]) -> Useful {
        Useful(slots.map(PairSlot::useful).iter().sum())
    }

    fn kokushi(held: Orphans, pair: OrphanPair) -> Useful {
        Useful(held.0 + pair.useful())
    }
}

impl From<Useful> for Shanten {
    fn from(useful: Useful) -> Shanten {
        Shanten(Shanten::FARTHEST.0 - useful.0)
    }
}

#[derive(Clone, Copy)]
struct Orphans(i8);

impl Orphans {
    fn held(counts: &TileCounts) -> Orphans {
        TileKind::YAOJIU.iter().fold(Orphans(0), |held, &kind| {
            if counts[kind] >= TileCount::ONE {
                Orphans(held.0 + 1)
            } else {
                held
            }
        })
    }
}

#[derive(Clone, Copy)]
enum OrphanPair {
    Absent,
    Present,
}

impl OrphanPair {
    fn of(counts: &TileCounts) -> OrphanPair {
        if TileKind::YAOJIU
            .iter()
            .any(|&kind| counts[kind] >= TileCount::TWO)
        {
            OrphanPair::Present
        } else {
            OrphanPair::Absent
        }
    }

    fn useful(self) -> i8 {
        match self {
            OrphanPair::Absent => 0,
            OrphanPair::Present => 1,
        }
    }
}

#[derive(Clone, Copy)]
struct Split {
    fewer_isolated: Blocks,
    more_complete: Blocks,
}

impl Split {
    fn plus_complete(self) -> Split {
        Split {
            fewer_isolated: self.fewer_isolated + Blocks::COMPLETE,
            more_complete: self.more_complete + Blocks::COMPLETE,
        }
    }

    fn both(self) -> [Blocks; 2] {
        [self.fewer_isolated, self.more_complete]
    }
}

fn formula(blocks: Blocks, has_pair: bool) -> Shanten {
    let mut left = blocks;
    let sets = [(); 4].map(|()| left.take());
    let head = match (has_pair, left.is_empty()) {
        (true, _) => HeadSlot::Pair,
        (false, false) => HeadSlot::Isolated,
        (false, true) => HeadSlot::Empty,
    };
    Shanten::from(Useful::regular(sets, head))
}

fn partial_groups(suit: RankCounts) -> Split {
    let mut blocks = Blocks::default();
    let mut tiles = 0;
    let mut flush = |tiles: u8| {
        blocks.partial += tiles / 2;
        blocks.isolated += tiles % 2;
    };
    for rank in Rank::ALL {
        tiles += suit[rank].get();
        if let Some([_, a, b]) = Run::starting_at(rank).map(Run::ranks)
            && suit[a] == TileCount::ZERO
            && suit[b] == TileCount::ZERO
        {
            flush(tiles);
            tiles = 0;
        }
    }
    flush(tiles);
    Split {
        fewer_isolated: blocks,
        more_complete: blocks,
    }
}

fn merge(max: &mut Split, r: Split) {
    let (a, best) = (r.fewer_isolated, max.fewer_isolated);
    if a.isolated < best.isolated || a.isolated == best.isolated && a.partial < best.partial {
        max.fewer_isolated = a;
    }
    let (b, best) = (r.more_complete, max.more_complete);
    if b.complete > best.complete || b.complete == best.complete && b.partial > best.partial {
        max.more_complete = b;
    }
}

fn split_suit(suit: RankCounts, from: Option<Rank>) -> Split {
    let Some(rank) = from else {
        return partial_groups(suit);
    };
    let mut max = split_suit(suit, rank.next());
    if let Some(rest) = Run::starting_at(rank).and_then(|run| suit.without_run(run)) {
        merge(&mut max, split_suit(rest, Some(rank)).plus_complete());
    }
    if let Some(rest) = suit.without(rank, TileCount::THREE) {
        merge(&mut max, split_suit(rest, rank.next()).plus_complete());
    }
    max
}

fn honor_blocks(counts: &TileCounts) -> Blocks {
    Honor::ALL
        .into_iter()
        .map(|honor| match counts[TileKind::Honor(honor)] {
            TileCount::ZERO => Blocks::default(),
            TileCount::ONE => Blocks::ISOLATED,
            TileCount::TWO => Blocks::PARTIAL,
            _ => Blocks::COMPLETE,
        })
        .fold(Blocks::default(), Add::add)
}

fn meld_blocks(melds: &[Meld]) -> Blocks {
    melds
        .iter()
        .map(|_| Blocks::COMPLETE)
        .fold(Blocks::default(), Add::add)
}

fn all_groups(counts: &TileCounts, melds: Blocks, has_pair: bool) -> Shanten {
    let [man, pin, sou] = Suit::ALL.map(|suit| split_suit(counts.suit(suit), Some(Rank::ONE)));
    let fixed = melds + honor_blocks(counts);
    let mut min = Shanten::FARTHEST;
    for m in man.both() {
        for p in pin.both() {
            for s in sou.both() {
                min = min.min(formula(fixed + m + p + s, has_pair));
            }
        }
    }
    min
}

fn regular(counts: &TileCounts, melds: &[Meld], drawn_from_meld: bool) -> Shanten {
    let melds = meld_blocks(melds);
    let mut min = all_groups(counts, melds, false);
    for kind in TileKind::all() {
        if let Some(rest) = counts.without(kind, TileCount::TWO) {
            min = min.min(all_groups(&rest, melds, true));
        }
    }
    if min == Shanten::COMPLETE && drawn_from_meld {
        return Shanten::TENPAI;
    }
    min
}

fn kokushi(counts: &TileCounts) -> Shanten {
    Shanten::from(Useful::kokushi(
        Orphans::held(counts),
        OrphanPair::of(counts),
    ))
}

fn chiitoi(counts: &TileCounts) -> Shanten {
    let mut pairs = counts.iter().filter(|&(_, n)| n >= TileCount::TWO).count();
    let mut singles = counts.iter().filter(|&(_, n)| n == TileCount::ONE).count();
    Shanten::from(Useful::chiitoi([(); 7].map(|()| {
        if let Some(n) = pairs.checked_sub(1) {
            pairs = n;
            PairSlot::Pair
        } else if let Some(n) = singles.checked_sub(1) {
            singles = n;
            PairSlot::Single
        } else {
            PairSlot::Empty
        }
    })))
}

pub fn xiangting_regular(hand: &Hand) -> Shanten {
    regular(hand.counts(), hand.melds(), hand.drawn_from_meld())
}

pub fn xiangting_kokushi(hand: &Hand) -> Option<Shanten> {
    hand.melds().is_empty().then(|| kokushi(hand.counts()))
}

pub fn xiangting_chiitoi(hand: &Hand) -> Option<Shanten> {
    hand.melds().is_empty().then(|| chiitoi(hand.counts()))
}

pub fn xiangting(hand: &Hand) -> Shanten {
    [xiangting_kokushi(hand), xiangting_chiitoi(hand)]
        .into_iter()
        .flatten()
        .fold(xiangting_regular(hand), Shanten::min)
}

fn best(counts: &TileCounts, melds: &[Meld]) -> Shanten {
    let min = regular(counts, melds, false);
    if melds.is_empty() {
        min.min(kokushi(counts)).min(chiitoi(counts))
    } else {
        min
    }
}

pub fn tingpai(hand: &Hand) -> Option<Vec<Tile>> {
    if hand.has_drawn() {
        return None;
    }
    let melds = hand.melds();
    let counts = hand.counts();
    let current = best(counts, melds);
    let waits = TileKind::all()
        .filter(|&kind| {
            counts
                .with_one(kind)
                .is_some_and(|more| best(&more, melds) < current)
        })
        .map(Tile::plain)
        .collect();
    Some(waits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn sh(n: i8) -> Shanten {
        Shanten::new(n).unwrap()
    }

    fn waits(s: &str) -> Vec<String> {
        tingpai(&hand(s))
            .unwrap()
            .iter()
            .map(Tile::to_string)
            .collect()
    }

    #[test]
    fn shanten_range_is_checked() {
        assert!(Shanten::new(-2).is_none());
        assert!(Shanten::new(14).is_none());
        assert_eq!(Shanten::new(-1), Some(Shanten::COMPLETE));
        assert_eq!(Shanten::new(0), Some(Shanten::TENPAI));
        assert_eq!(Shanten::new(13), Some(Shanten::FARTHEST));
    }

    #[test]
    fn regular_cases() {
        let cases = [
            ("", 13),
            ("m123p406s789z1122", 0),
            ("m123p456s789z11222", -1),
            ("m123p456s789z2,z111=", 0),
            ("m12389p456s12789z1", 1),
            ("m12389p456s1289z11", 1),
            ("m133345568z23677", 2),
            ("p234s567,m222=,p0-67", 1),
            ("p222345z1234567", 4),
            ("p2344456z123456", 4),
            ("p11222345z12345", 3),
            ("p2234556788z123", 2),
            ("m11122,p123-,s12-3,z111=,", 0),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_regular(&hand(s)), sh(n), "{s}");
        }
    }

    #[test]
    fn kokushi_cases() {
        let cases = [
            ("", 13),
            ("m23455p345s45678", 13),
            ("m189p12s249z12345", 4),
            ("m119p12s299z12345", 3),
            ("m11p19s19z1234567", 0),
            ("m19p19s19z1234567", 0),
            ("m119p19s19z1234567", -1),
            ("m119p19s19z12345", 1),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_kokushi(&hand(s)), Some(sh(n)), "{s}");
        }
        assert_eq!(xiangting_kokushi(&hand("m19p19s19z1234,z777=")), None);
    }

    #[test]
    fn chiitoi_cases() {
        let cases = [
            ("", 13),
            ("m19p19s19z1234567", 6),
            ("m1188p288s05z1111", 2),
            ("m1188p2388s05z111", 1),
            ("m1188p288s055z111", 2),
            ("m1188p288s05z1177", 0),
            ("m1188p288s05z1177p2", -1),
            ("m1188s05z1122", 3),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_chiitoi(&hand(s)), Some(sh(n)), "{s}");
        }
        assert_eq!(xiangting_chiitoi(&hand("m1188p288s05z2,z111=")), None);
    }

    #[test]
    fn minimum_of_all_forms() {
        assert_eq!(xiangting(&hand("m123p406s789z1122")), sh(0));
        assert_eq!(xiangting(&hand("m19p19s19z1234567")), sh(0));
        assert_eq!(xiangting(&hand("m1188p288s05z1177")), sh(0));
        assert_eq!(xiangting(&hand("m123p456s789z2,z111=")), sh(0));
    }

    #[test]
    fn tingpai_is_none_when_a_tile_is_drawn() {
        assert_eq!(tingpai(&hand("m123p456s789z12345")), None);
        assert_eq!(tingpai(&hand("m123p456z12345,s789-,")), None);
    }

    #[test]
    fn tingpai_cases() {
        assert_eq!(waits("m123p456s789z1234"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(waits("m123p456z1234,s789-"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(
            waits("m19p19s19z1234567"),
            [
                "m1", "m9", "p1", "p9", "s1", "s9", "z1", "z2", "z3", "z4", "z5", "z6", "z7"
            ]
        );
        assert_eq!(waits("m1234444p456s789"), ["m1"]);
        assert_eq!(waits("m13p456s789z11,m2222"), ["m2"]);
        assert_eq!(
            waits("m11155p2278s66z17"),
            ["m5", "p2", "p6", "p7", "p8", "p9", "s6", "z1", "z7"]
        );
    }
}
