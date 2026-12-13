use std::num::NonZeroU8;

use super::hupai::{TileSet, kezi, n_gangzi};
use super::mianzi::{Group, Reading, Shape};
use crate::tile::{Honor, TileKind};
use crate::yaku::{FourWinds, Yaku};

const SINGLE: NonZeroU8 = NonZeroU8::MIN;
const DOUBLE: NonZeroU8 = NonZeroU8::new(2).unwrap();

pub(super) type YakumanList = Vec<(Yaku, NonZeroU8)>;

fn honor_kezi(groups: &[Group], pick: fn(Honor) -> bool) -> usize {
    kezi(groups)
        .filter(|k| matches!(k, TileKind::Honor(h) if pick(*h)))
        .count()
}

fn pair_is(groups: &[Group], pick: fn(Honor) -> bool) -> bool {
    groups
        .iter()
        .any(|g| matches!(g.shape, Shape::Pair(TileKind::Honor(h)) if pick(h)))
}

fn is_wind(honor: Honor) -> bool {
    !honor.is_dragon()
}

fn regular_yakuman(groups: &[Group], ron: bool) -> YakumanList {
    let mut yaku = Vec::new();
    if groups.iter().filter(|g| g.is_concealed_kezi(ron)).count() == 4 {
        let tanki = groups
            .iter()
            .any(|g| matches!(g.shape, Shape::Pair(_)) && g.wait.is_some());
        yaku.push((Yaku::Sianke { tanki }, if tanki { DOUBLE } else { SINGLE }));
    }
    if honor_kezi(groups, Honor::is_dragon) == 3 {
        yaku.push((Yaku::Dasanyuan, SINGLE));
    }
    match honor_kezi(groups, is_wind) {
        4 => yaku.push((Yaku::Sixihu(FourWinds::Big), DOUBLE)),
        3 if pair_is(groups, is_wind) => yaku.push((Yaku::Sixihu(FourWinds::Little), SINGLE)),
        _ => {}
    }
    yaku
}

pub(super) fn yakuman(reading: &Reading, tiles: &TileSet, ron: bool) -> YakumanList {
    let mut yaku = match reading {
        Reading::Regular(groups) => regular_yakuman(groups, ron),
        Reading::SevenPairs => Vec::new(),
    };
    yaku.extend(
        [
            (Yaku::Ziyise, tiles.ziyise()),
            (Yaku::Lvyise, tiles.lvyise()),
            (Yaku::Qinglaotou, tiles.qinglaotou()),
        ]
        .into_iter()
        .filter(|(_, holds)| *holds)
        .map(|(y, _)| (y, SINGLE)),
    );
    if let Reading::Regular(groups) = reading
        && n_gangzi(groups) == 4
    {
        yaku.push((Yaku::Sigangzi, SINGLE));
    }
    yaku
}

#[cfg(test)]
mod tests {
    use super::super::{Deposits, HuleParam, HuleResult, HuleValue, Ron, Win, hule};
    use super::*;
    use crate::hand::Hand;
    use crate::meld::Relative;
    use crate::rule::Rule;
    use crate::seat::{Seats, Wind};
    use crate::tile::Tile;
    use crate::yaku::Value;

    fn hule_with(hand: &str, ron: Option<&str>, rule: Rule, dora: &str) -> HuleResult {
        let param = HuleParam::new(
            rule,
            Wind::East,
            Wind::South,
            vec![Tile::parse(dora).unwrap()],
            None,
            Deposits::default(),
        )
        .unwrap();
        let win = match ron {
            None => Win::Tsumo,
            Some(t) => Win::Ron(Ron {
                tile: Tile::parse(t).unwrap(),
                from: Relative::Across,
            }),
        };
        hule(&Hand::from_notation(hand).unwrap(), win, &param)
            .unwrap()
            .unwrap()
    }

    fn yakuman(list: &[(Yaku, u8)]) -> Vec<(Yaku, Value)> {
        list.iter()
            .map(|&(y, n)| (y, Value::Yakuman(NonZeroU8::new(n).unwrap())))
            .collect()
    }

    fn count(n: u8) -> HuleValue {
        HuleValue::Yakuman(NonZeroU8::new(n).unwrap())
    }

    #[test]
    fn each_yakuman() {
        let cases: [(&str, Option<&str>, Yaku, u8); 11] = [
            (
                "m33m111p333s777z111",
                None,
                Yaku::Sianke { tanki: false },
                1,
            ),
            (
                "m111p333s777z111m3",
                Some("m3"),
                Yaku::Sianke { tanki: true },
                2,
            ),
            ("z555m456p22z66,z777+", Some("z6"), Yaku::Dasanyuan, 1),
            (
                "m234z2244,z333+,z111-",
                Some("z4"),
                Yaku::Sixihu(FourWinds::Little),
                1,
            ),
            (
                "m22z22244,z333+,z111-",
                Some("z4"),
                Yaku::Sixihu(FourWinds::Big),
                2,
            ),
            ("z1112277,z555=,z444+", Some("z7"), Yaku::Ziyise, 1),
            ("z1122334455667", Some("z7"), Yaku::Ziyise, 1),
            ("s22334466z66,s888+", Some("z6"), Yaku::Lvyise, 1),
            ("s4466,s222=,s333+,s888-", Some("s6"), Yaku::Lvyise, 1),
            ("s11p111m11,s999-,m999=", Some("m1"), Yaku::Qinglaotou, 1),
            (
                "m1,z5555,p222+2,p777-7,s1111-",
                Some("m1"),
                Yaku::Sigangzi,
                1,
            ),
        ];
        for (hand, ron, yaku, n) in cases {
            let r = hule_with(hand, ron, Rule::default(), "m2");
            assert_eq!(r.yaku, yakuman(&[(yaku, n)]), "{hand}");
            assert_eq!(r.value, count(n), "{hand}");
            let score = 32000 * i32::from(n);
            assert_eq!(r.score, score, "{hand}");
        }
    }

    #[test]
    fn compound_yakuman() {
        let hand = "z77111z444,z222+,z333-";
        let yaku = yakuman(&[(Yaku::Sixihu(FourWinds::Big), 2), (Yaku::Ziyise, 1)]);
        let r = hule_with(hand, None, Rule::default(), "z1");
        assert_eq!(r.yaku, yaku);
        assert_eq!((r.value, r.score), (count(3), 96000));
        assert_eq!(r.payments, Seats::from([-48000, 96000, -24000, -24000]));

        let single = Rule {
            yakuman_compound: false,
            ..Rule::default()
        };
        let r = hule_with(hand, None, single.clone(), "z1");
        assert_eq!(r.yaku, yaku);
        assert_eq!((r.value, r.score), (count(1), 32000));
        assert_eq!(r.payments, Seats::from([-16000, 32000, -8000, -8000]));

        let r = hule_with("s22233344466s88s8", None, single, "z1");
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Sianke { tanki: false }, 1), (Yaku::Lvyise, 1)])
        );
    }

    #[test]
    fn double_yakuman_follows_the_rule() {
        let rule = Rule {
            double_yakuman: false,
            ..Rule::default()
        };
        let cases = [
            ("m111p333s777z111m3", "m3", Yaku::Sianke { tanki: true }),
            ("m22z22244,z333+,z111-", "z4", Yaku::Sixihu(FourWinds::Big)),
        ];
        for (hand, ron, yaku) in cases {
            let r = hule_with(hand, Some(ron), rule.clone(), "z1");
            assert_eq!(r.yaku, yakuman(&[(yaku, 1)]), "{hand}");
            assert_eq!((r.value, r.score), (count(1), 32000), "{hand}");
            assert_eq!(r.payments, Seats::from([0, 32000, 0, -32000]), "{hand}");
        }
    }
}
