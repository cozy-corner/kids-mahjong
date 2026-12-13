use super::param::Completion;
use crate::counts::{RankCounts, SetCount, TileCounts};
use crate::meld::Meld;
use crate::tile::{Honor, Rank, Run, Suit, TileCount, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Pair(TileKind),
    Shunzi(Suit, Run),
    Kezi(TileKind),
    Gangzi(TileKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wait {
    Tanki,
    Shanpon,
    Ryanmen,
    Kanchan,
    Penchan,
}

impl Shape {
    fn wait(self, win: TileKind) -> Option<Wait> {
        match (self, win) {
            (Shape::Pair(k), _) if k == win => Some(Wait::Tanki),
            (Shape::Kezi(k), _) if k == win => Some(Wait::Shanpon),
            (Shape::Shunzi(suit, run), TileKind::Number(s, r)) if s == suit => {
                let [low, middle, high] = run.ranks();
                match r {
                    _ if r == low && high == Rank::NINE => Some(Wait::Penchan),
                    _ if r == high && low == Rank::ONE => Some(Wait::Penchan),
                    _ if r == low || r == high => Some(Wait::Ryanmen),
                    _ if r == middle => Some(Wait::Kanchan),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(super) fn has_yaojiu(self) -> bool {
        match self {
            Shape::Shunzi(_, run) => run.has_terminal(),
            Shape::Pair(k) | Shape::Kezi(k) | Shape::Gangzi(k) => k.is_yaojiu(),
        }
    }

    pub(super) fn honor(self) -> Option<Honor> {
        match self {
            Shape::Pair(TileKind::Honor(h))
            | Shape::Kezi(TileKind::Honor(h))
            | Shape::Gangzi(TileKind::Honor(h)) => Some(h),
            _ => None,
        }
    }

    pub(super) fn shunzi(self) -> Option<(Suit, Run)> {
        match self {
            Shape::Shunzi(suit, run) => Some((suit, run)),
            _ => None,
        }
    }

    pub(super) fn kezi(self) -> Option<TileKind> {
        match self {
            Shape::Kezi(k) | Shape::Gangzi(k) => Some(k),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Exposure {
    Concealed,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Group {
    pub(super) shape: Shape,
    pub(super) exposure: Exposure,
    pub(super) wait: Option<Wait>,
}

impl Group {
    fn concealed(shape: Shape) -> Group {
        Group {
            shape,
            exposure: Exposure::Concealed,
            wait: None,
        }
    }

    fn open(shape: Shape) -> Group {
        Group {
            shape,
            exposure: Exposure::Open,
            wait: None,
        }
    }

    pub(super) fn is_concealed_kezi(&self, completion: Completion) -> bool {
        let completed_by_ron = self.wait.is_some() && completion == Completion::Ron;
        self.shape.kezi().is_some() && self.exposure == Exposure::Concealed && !completed_by_ron
    }
}

fn suit_sets(suit: Suit, counts: RankCounts, from: Option<Rank>) -> Vec<Vec<Shape>> {
    let Some(rank) = from else {
        return vec![vec![]];
    };
    if counts[rank] == TileCount::ZERO {
        return suit_sets(suit, counts, rank.next());
    }
    let mut out = Vec::new();
    if let Some(run) = Run::starting_at(rank)
        && let Some(rest) = counts.without_run(run)
    {
        for mut sets in suit_sets(suit, rest, Some(rank)) {
            sets.insert(0, Shape::Shunzi(suit, run));
            out.push(sets);
        }
    }
    if let Some(rest) = counts.without(rank, TileCount::THREE)
        && rest[rank] == TileCount::ZERO
    {
        for mut sets in suit_sets(suit, rest, rank.next()) {
            sets.insert(0, Shape::Kezi(TileKind::Number(suit, rank)));
            out.push(sets);
        }
    }
    out
}

fn concealed_sets(counts: &TileCounts) -> Vec<Vec<Shape>> {
    let mut all = vec![vec![]];
    for suit in Suit::ALL {
        let options = suit_sets(suit, counts.suit(suit), Some(Rank::ONE));
        all = all
            .iter()
            .flat_map(|prefix| {
                options
                    .iter()
                    .map(move |rest| [prefix.as_slice(), rest].concat())
            })
            .collect();
    }
    for honor in Honor::ALL {
        let kind = TileKind::Honor(honor);
        match counts[kind] {
            TileCount::ZERO => {}
            TileCount::THREE => all.iter_mut().for_each(|sets| sets.push(Shape::Kezi(kind))),
            _ => return Vec::new(),
        }
    }
    all
}

fn meld_group(meld: &Meld) -> Group {
    match meld {
        Meld::Chi(m) => {
            let (suit, run) = m.run();
            Group::open(Shape::Shunzi(suit, run))
        }
        Meld::Pon(m) => Group::open(Shape::Kezi(m.tiles()[0].kind())),
        Meld::Daiminkan(m) => Group::open(Shape::Gangzi(m.called().kind())),
        Meld::Kakan(m) => Group::open(Shape::Gangzi(m.added().kind())),
        Meld::Ankan(m) => Group::concealed(Shape::Gangzi(m.tiles()[0].kind())),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SetPosition {
    First,
    Second,
    Third,
    Fourth,
}

impl SetPosition {
    const ALL: [SetPosition; 4] = [
        SetPosition::First,
        SetPosition::Second,
        SetPosition::Third,
        SetPosition::Fourth,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Pair,
    Set(SetPosition),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Groups {
    pair: Group,
    sets: [Group; 4],
}

impl Groups {
    pub(super) fn iter(&self) -> impl Iterator<Item = &Group> {
        std::iter::once(&self.pair).chain(&self.sets)
    }

    fn slots(&self) -> impl Iterator<Item = (Slot, &Group)> {
        let sets = SetPosition::ALL
            .into_iter()
            .zip(&self.sets)
            .map(|(position, set)| (Slot::Set(position), set));
        std::iter::once((Slot::Pair, &self.pair)).chain(sets)
    }

    fn with_wait(mut self, slot: Slot, wait: Wait) -> Groups {
        let group = match slot {
            Slot::Pair => &mut self.pair,
            Slot::Set(position) => &mut self.sets[position as usize],
        };
        group.wait = Some(wait);
        self
    }

    pub(super) fn count_sets(&self, holds: impl FnMut(&Group) -> bool) -> SetCount {
        SetCount::of(&self.sets, holds)
    }

    pub(super) fn sets(&self) -> &[Group; 4] {
        &self.sets
    }
}

fn add_win(groups: &Groups, win: TileKind) -> Vec<Groups> {
    let previous = std::iter::once(None).chain(groups.iter().map(Some));
    let mut out = Vec::new();
    for ((slot, g), previous) in groups.slots().zip(previous) {
        if g.exposure == Exposure::Open || previous == Some(g) {
            continue;
        }
        if let Some(wait) = g.shape.wait(win) {
            out.push(groups.with_wait(slot, wait));
        }
    }
    out
}

pub(super) fn hule_mianzi(counts: &TileCounts, melds: &[Meld], win: TileKind) -> Vec<Groups> {
    let melds: Vec<Group> = melds.iter().map(meld_group).collect();
    let mut out = Vec::new();
    for kind in TileKind::all() {
        let Some(rest) = counts.without(kind, TileCount::TWO) else {
            continue;
        };
        for sets in concealed_sets(&rest) {
            let sets: Vec<Group> = sets
                .into_iter()
                .map(Group::concealed)
                .chain(melds.iter().copied())
                .collect();
            if let Ok(sets) = <[Group; 4]>::try_from(sets) {
                let pair = Group::concealed(Shape::Pair(kind));
                out.extend(add_win(&Groups { pair, sets }, win));
            }
        }
    }
    out
}

pub(super) enum Reading {
    Regular(Groups),
    SevenPairs,
}

fn is_seven_pairs(counts: &TileCounts, melds: &[Meld]) -> bool {
    melds.is_empty()
        && counts
            .iter()
            .all(|(_, n)| matches!(n, TileCount::ZERO | TileCount::TWO))
        && counts.iter().filter(|&(_, n)| n == TileCount::TWO).count() == 7
}

pub(super) fn readings(counts: &TileCounts, melds: &[Meld], win: TileKind) -> Vec<Reading> {
    let mut out: Vec<Reading> = hule_mianzi(counts, melds, win)
        .into_iter()
        .map(Reading::Regular)
        .collect();
    if is_seven_pairs(counts, melds) {
        out.push(Reading::SevenPairs);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::Hand;
    use crate::tile::Tile;

    fn decompose(hand: &str, win: &str) -> Vec<Groups> {
        let hand = Hand::from_notation(hand).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi(hand.counts(), hand.melds(), win)
    }

    #[test]
    fn each_group_holding_the_winning_tile_is_a_reading() {
        assert_eq!(decompose("m22234p456s789z11m2", "m2").len(), 2);
        assert_eq!(decompose("m11222333p789z11m1", "m1").len(), 2);
    }

    #[test]
    fn quads_never_hold_the_winning_tile() {
        assert!(decompose("m123p456s789z11,z2222", "z2").is_empty());
        let readings = decompose("m123p456s78z11s9,z2222", "s9");
        assert_eq!(readings.len(), 1);
        assert!(readings[0].iter().any(|g| g.wait.is_some()));
    }

    #[test]
    fn seven_pairs_need_seven_distinct_pairs() {
        let count = |hand: &str| {
            let hand = Hand::from_notation(hand).unwrap();
            let r = readings(
                hand.counts(),
                hand.melds(),
                hand.drawn_tile().unwrap().kind(),
            );
            let pairs = r
                .iter()
                .filter(|r| matches!(r, Reading::SevenPairs))
                .count();
            (r.len() - pairs, pairs)
        };
        assert_eq!(count("m223344p556677s88"), (1, 1));
        assert_eq!(count("m2255p88s1166z1155"), (0, 1));
        assert_eq!(count("m2222p88s1166z1155"), (0, 0));
    }

    #[test]
    fn incomplete_hands_have_no_reading() {
        assert!(decompose("m123p456s789z12z3", "z3").is_empty());
        assert!(decompose("m123p456s789z1112", "z2").is_empty());
    }
}
