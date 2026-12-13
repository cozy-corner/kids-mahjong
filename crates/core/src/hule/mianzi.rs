use crate::meld::Meld;
use crate::tile::{Honor, KIND_COUNT, Rank, Suit, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Pair(TileKind),
    Shunzi(Suit, Rank),
    Kezi(TileKind),
    Gangzi(TileKind),
}

impl Shape {
    fn contains(self, kind: TileKind) -> bool {
        match (self, kind) {
            (Shape::Shunzi(suit, low), TileKind::Number(s, r)) => {
                s == suit && (low.get()..=low.get() + 2).contains(&r.get())
            }
            (Shape::Shunzi(..), TileKind::Honor(_)) => false,
            (Shape::Pair(k) | Shape::Kezi(k) | Shape::Gangzi(k), _) => k == kind,
        }
    }

    pub(super) fn has_yaojiu(self) -> bool {
        match self {
            Shape::Shunzi(_, low) => matches!(low.get(), 1 | 7),
            Shape::Pair(k) | Shape::Kezi(k) | Shape::Gangzi(k) => match k {
                TileKind::Number(_, r) => matches!(r.get(), 1 | 9),
                TileKind::Honor(_) => true,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Group {
    pub(super) shape: Shape,
    pub(super) open: bool,
    pub(super) won: bool,
}

impl Group {
    fn concealed(shape: Shape) -> Group {
        Group {
            shape,
            open: false,
            won: false,
        }
    }

    fn open(shape: Shape) -> Group {
        Group {
            shape,
            open: true,
            won: false,
        }
    }
}

fn suit_sets(suit: Suit, counts: &mut [u8; 9], n: usize) -> Vec<Vec<Shape>> {
    let Some(rank) = u8::try_from(n + 1).ok().and_then(Rank::new) else {
        return vec![vec![]];
    };
    if counts[n] == 0 {
        return suit_sets(suit, counts, n + 1);
    }
    let mut out = Vec::new();
    if n + 2 < counts.len() && counts[n + 1] > 0 && counts[n + 2] > 0 {
        counts[n..n + 3].iter_mut().for_each(|c| *c -= 1);
        for mut rest in suit_sets(suit, counts, n) {
            rest.insert(0, Shape::Shunzi(suit, rank));
            out.push(rest);
        }
        counts[n..n + 3].iter_mut().for_each(|c| *c += 1);
    }
    if counts[n] == 3 {
        counts[n] = 0;
        for mut rest in suit_sets(suit, counts, n + 1) {
            rest.insert(0, Shape::Kezi(TileKind::Number(suit, rank)));
            out.push(rest);
        }
        counts[n] = 3;
    }
    out
}

fn concealed_sets(counts: &[u8; KIND_COUNT]) -> Vec<Vec<Shape>> {
    let mut all = vec![vec![]];
    for suit in Suit::ALL {
        let mut suit_counts = [0u8; 9];
        suit_counts.copy_from_slice(&counts[suit.index() * 9..][..9]);
        let options = suit_sets(suit, &mut suit_counts, 0);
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
        match counts[kind.index()] {
            0 => {}
            3 => all.iter_mut().for_each(|sets| sets.push(Shape::Kezi(kind))),
            _ => return Vec::new(),
        }
    }
    all
}

fn meld_group(meld: &Meld) -> Option<Group> {
    let kind = meld.tiles().first()?.kind();
    Some(match meld {
        Meld::Chi(_) => {
            let low = meld
                .tiles()
                .iter()
                .filter_map(|t| match t.kind() {
                    TileKind::Number(_, r) => Some(r),
                    TileKind::Honor(_) => None,
                })
                .min()?;
            let TileKind::Number(suit, _) = kind else {
                return None;
            };
            Group::open(Shape::Shunzi(suit, low))
        }
        Meld::Pon(_) => Group::open(Shape::Kezi(kind)),
        Meld::Daiminkan(_) | Meld::Kakan(_) => Group::open(Shape::Gangzi(kind)),
        Meld::Ankan(_) => Group::concealed(Shape::Gangzi(kind)),
    })
}

fn add_win(groups: &[Group], win: TileKind) -> Vec<Vec<Group>> {
    let mut out = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        if g.open || matches!(g.shape, Shape::Gangzi(_)) || !g.shape.contains(win) {
            continue;
        }
        if i > 0 && groups[i - 1] == *g {
            continue;
        }
        let mut won = groups.to_vec();
        won[i].won = true;
        out.push(won);
    }
    out
}

pub(super) fn hule_mianzi(
    counts: &[u8; KIND_COUNT],
    melds: &[Meld],
    win: TileKind,
) -> Vec<Vec<Group>> {
    let Some(melds) = melds.iter().map(meld_group).collect::<Option<Vec<_>>>() else {
        return Vec::new();
    };
    let mut counts = *counts;
    let mut out = Vec::new();
    for i in 0..KIND_COUNT {
        let Some(kind) = TileKind::from_index(i) else {
            continue;
        };
        if counts[i] < 2 {
            continue;
        }
        counts[i] -= 2;
        for sets in concealed_sets(&counts) {
            let groups: Vec<Group> = std::iter::once(Group::concealed(Shape::Pair(kind)))
                .chain(sets.into_iter().map(Group::concealed))
                .chain(melds.iter().copied())
                .collect();
            if groups.len() == 5 {
                out.extend(add_win(&groups, win));
            }
        }
        counts[i] += 2;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::Hand;
    use crate::tile::Tile;

    fn decompose(hand: &str, win: &str) -> Vec<Vec<Group>> {
        let hand = Hand::from_notation(hand).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi(hand.kind_counts(), hand.melds(), win)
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
        assert!(readings[0].iter().any(|g| g.won));
    }

    #[test]
    fn incomplete_hands_have_no_reading() {
        assert!(decompose("m123p456s789z12z3", "z3").is_empty());
        assert!(decompose("m123p456s789z1112", "z2").is_empty());
    }
}
