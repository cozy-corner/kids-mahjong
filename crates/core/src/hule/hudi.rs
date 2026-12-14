use super::mianzi::{Exposure, Group, Shape, Wait};
use super::param::Completion;
use crate::rule::Rule;
use crate::seat::Wind;
use crate::tile::TileKind;

const MAX_FU: u8 = 170;
const FU_BOUND: &str = "fu is at most 20 + 6 pair + 4 * 32 quads + 10 closed ron = 164";

/// 符。20〜170 の10の倍数か、七対子の25だけを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fu(u8);

impl Fu {
    pub(super) const SEVEN_PAIRS: Fu = Fu(25);

    /// `n` から符を作る。20〜170 の10の倍数でも25でもなければ `None`。
    pub fn new(n: u8) -> Option<Fu> {
        let rounded = n.is_multiple_of(10) && (20..=MAX_FU).contains(&n);
        (rounded || n == Fu::SEVEN_PAIRS.0).then_some(Fu(n))
    }

    /// 符を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hudi {
    pub(super) fu: Fu,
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
    if honor.is_dragon() {
        fu += 2;
    }
    if rule.double_wind_pair_two_fu && fu > 2 {
        2
    } else {
        fu
    }
}

pub(super) fn get_hudi(
    groups: &[Group],
    completion: Completion,
    round_wind: Wind,
    seat_wind: Wind,
    rule: &Rule,
) -> Hudi {
    let menqian = groups.iter().all(|g| g.exposure == Exposure::Concealed);
    let mut fu: u8 = 20;
    for g in groups {
        fu += match g.shape {
            Shape::Pair(kind) => {
                pair_fu(kind, round_wind, seat_wind, rule) + if g.wait.is_some() { 2 } else { 0 }
            }
            Shape::Kezi(_) | Shape::Gangzi(_) => {
                let mut f = 2;
                if g.shape.has_yaojiu() {
                    f *= 2;
                }
                if g.is_concealed_kezi(completion) {
                    f *= 2;
                }
                if matches!(g.shape, Shape::Gangzi(_)) {
                    f *= 4;
                }
                f
            }
            Shape::Shunzi(..) => match g.wait {
                Some(Wait::Kanchan | Wait::Penchan) => 2,
                _ => 0,
            },
        };
    }
    let pinghu = menqian && fu == 20;
    match completion {
        Completion::Tsumo if !pinghu => fu += 2,
        Completion::Tsumo => {}
        Completion::Ron if menqian => fu += 10,
        Completion::Ron if fu == 20 => fu = 30,
        Completion::Ron => {}
    }
    Hudi {
        fu: Fu::new(fu.div_ceil(10) * 10).expect(FU_BOUND),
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

    fn fu_list(hand: &str, win: &str, completion: Completion, rule: &Rule) -> Vec<u8> {
        let hand = Hand::from_notation(hand).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi(hand.kind_counts(), hand.melds(), win)
            .iter()
            .map(|g| {
                get_hudi(g, completion, Wind::East, Wind::East, rule)
                    .fu
                    .get()
            })
            .collect()
    }

    #[test]
    fn fu_is_range_checked() {
        for n in [0, 15, 21, 26, 180, 255] {
            assert_eq!(Fu::new(n), None, "{n}");
        }
        for n in [20, 25, 30, 110, 170] {
            assert_eq!(Fu::new(n).map(Fu::get), Some(n));
        }
    }

    #[test]
    fn pinghu_shape() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m2366p234456s789m4", "m4", Completion::Tsumo, &rule),
            [20]
        );
        let hand = Hand::from_notation("m2366p234456s789m4").unwrap();
        let win = Tile::parse("m4").unwrap().kind();
        let g = &hule_mianzi(hand.kind_counts(), hand.melds(), win)[0];
        let ron = get_hudi(g, Completion::Ron, Wind::East, Wind::South, &rule);
        assert_eq!((ron.fu.get(), ron.pinghu), (30, true));
    }

    #[test]
    fn waits_and_triplets() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m1366p456s789z111m2", "m2", Completion::Tsumo, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m1266p456s789z111m3", "m3", Completion::Ron, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m11234p456s789z11z1", "z1", Completion::Ron, &rule),
            [40]
        );
    }

    #[test]
    fn double_wind_pair() {
        let mut rule = Rule::default();
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Tsumo, &rule),
            [40]
        );
        rule.double_wind_pair_two_fu = true;
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Tsumo, &rule),
            [30]
        );
    }

    #[test]
    fn open_hands() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m2366p456789m4,s7-89", "m4", Completion::Ron, &rule),
            [30]
        );
        assert_eq!(
            fu_list("m2366p456789m4,z1111+", "m4", Completion::Tsumo, &rule),
            [40]
        );
    }
}
