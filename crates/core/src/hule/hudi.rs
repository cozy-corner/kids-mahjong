use super::mianzi::{Group, Shape};
use crate::rule::Rule;
use crate::seat::Wind;
use crate::tile::{Honor, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hudi {
    pub(super) fu: u8,
    pub(super) menqian: bool,
    pub(super) pinghu: bool,
}

fn pair_fu(kind: TileKind, round_wind: Wind, seat_wind: Wind, rule: &Rule) -> u8 {
    let TileKind::Honor(honor) = kind else {
        return 0;
    };
    let mut fu = 0;
    if honor == round_wind.honor() {
        fu += 2;
    }
    if honor == seat_wind.honor() {
        fu += 2;
    }
    if matches!(honor, Honor::White | Honor::Green | Honor::Red) {
        fu += 2;
    }
    if rule.double_wind_pair_two_fu && fu > 2 {
        2
    } else {
        fu
    }
}

fn wait_fu(low: u8, win: TileKind) -> u8 {
    let TileKind::Number(_, rank) = win else {
        return 0;
    };
    match (low, rank.get() - low) {
        (_, 1) | (1, 2) | (7, 0) => 2,
        _ => 0,
    }
}

pub(super) fn get_hudi(
    groups: &[Group],
    win: TileKind,
    ron: bool,
    round_wind: Wind,
    seat_wind: Wind,
    rule: &Rule,
) -> Hudi {
    let menqian = groups.iter().all(|g| !g.open);
    let mut fu: u8 = 20;
    for g in groups {
        fu += match g.shape {
            Shape::Pair(kind) => {
                pair_fu(kind, round_wind, seat_wind, rule) + if g.won { 2 } else { 0 }
            }
            Shape::Kezi(_) | Shape::Gangzi(_) => {
                let mut f = 2;
                if g.shape.has_yaojiu() {
                    f *= 2;
                }
                if !g.open && !(g.won && ron) {
                    f *= 2;
                }
                if matches!(g.shape, Shape::Gangzi(_)) {
                    f *= 4;
                }
                f
            }
            Shape::Shunzi(_, low) if g.won => wait_fu(low.get(), win),
            Shape::Shunzi(..) => 0,
        };
    }
    let pinghu = menqian && fu == 20;
    if !ron {
        if !pinghu {
            fu += 2;
        }
    } else if menqian {
        fu += 10;
    } else if fu == 20 {
        fu = 30;
    }
    Hudi {
        fu: fu.div_ceil(10) * 10,
        menqian,
        pinghu,
    }
}

#[cfg(test)]
mod tests {
    use super::super::mianzi::hule_mianzi;
    use super::*;
    use crate::hand::Hand;
    use crate::tile::Tile;

    fn fu_list(hand: &str, win: &str, ron: bool, rule: &Rule) -> Vec<u8> {
        let hand = Hand::from_notation(hand).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi(hand.kind_counts(), hand.melds(), win)
            .iter()
            .map(|g| get_hudi(g, win, ron, Wind::East, Wind::East, rule).fu)
            .collect()
    }

    #[test]
    fn pinghu_shape() {
        let rule = Rule::default();
        assert_eq!(fu_list("m2366p234456s789m4", "m4", false, &rule), [20]);
        let hand = Hand::from_notation("m2366p234456s789m4").unwrap();
        let win = Tile::parse("m4").unwrap().kind();
        let g = &hule_mianzi(hand.kind_counts(), hand.melds(), win)[0];
        let ron = get_hudi(g, win, true, Wind::East, Wind::South, &rule);
        assert_eq!((ron.fu, ron.pinghu), (30, true));
    }

    #[test]
    fn waits_and_triplets() {
        let rule = Rule::default();
        assert_eq!(fu_list("m1366p456s789z111m2", "m2", false, &rule), [40]);
        assert_eq!(fu_list("m1266p456s789z111m3", "m3", true, &rule), [40]);
        assert_eq!(fu_list("m11234p456s789z11z1", "z1", true, &rule), [40]);
    }

    #[test]
    fn double_wind_pair() {
        let mut rule = Rule::default();
        assert_eq!(fu_list("m222234p456s789z1z1", "z1", false, &rule), [40]);
        rule.double_wind_pair_two_fu = true;
        assert_eq!(fu_list("m222234p456s789z1z1", "z1", false, &rule), [30]);
    }

    #[test]
    fn open_hands() {
        let rule = Rule::default();
        assert_eq!(fu_list("m2366p456789m4,s7-89", "m4", true, &rule), [30]);
        assert_eq!(fu_list("m2366p456789m4,z1111+", "m4", false, &rule), [40]);
    }
}
