use super::hupai::{TileSet, kezi, n_gangzi};
use super::mianzi::{Group, Reading, Shape};
use super::param::{Completion, Win};
use crate::fulou::{Fulou, Relative};
use crate::shoupai::TileCounts;
use crate::tile::{Honor, TileKind};
use crate::yaku::{FourWinds, GuoshiWait, JiulianWait, SiankeWait, Yaku, YakumanMultiple};

const SINGLE: YakumanMultiple = YakumanMultiple::Single;
const DOUBLE: YakumanMultiple = YakumanMultiple::Double;

pub(super) type Entry = (Yaku, YakumanMultiple);

type YakumanList = Vec<Entry>;

pub(super) struct Yakuman {
    pub(super) first: Entry,
    pub(super) rest: Vec<Entry>,
}

impl Yakuman {
    fn from_list(list: YakumanList) -> Option<Yakuman> {
        let mut entries = list.into_iter();
        let first = entries.next()?;
        Some(Yakuman {
            first,
            rest: entries.collect(),
        })
    }

    pub(super) fn with_shape(win: Win, shape: Entry) -> Yakuman {
        match heavenly(win) {
            Some(first) => Yakuman {
                first,
                rest: vec![shape],
            },
            None => Yakuman {
                first: shape,
                rest: Vec::new(),
            },
        }
    }
}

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

fn regular_yakuman(groups: &[Group], completion: Completion) -> YakumanList {
    let mut yaku = Vec::new();
    if groups
        .iter()
        .filter(|g| g.is_concealed_kezi(completion))
        .count()
        == 4
    {
        let tanki = groups
            .iter()
            .any(|g| matches!(g.shape, Shape::Pair(_)) && g.wait.is_some());
        yaku.push(if tanki {
            (Yaku::Sianke(SiankeWait::Tanki), DOUBLE)
        } else {
            (Yaku::Sianke(SiankeWait::Shanpon), SINGLE)
        });
    }
    if honor_kezi(groups, Honor::is_dragon) == 3 {
        yaku.push((Yaku::Dasanyuan, SINGLE));
    }
    match honor_kezi(groups, Honor::is_wind) {
        4 => yaku.push((Yaku::Sixihu(FourWinds::Big), DOUBLE)),
        3 if pair_is(groups, Honor::is_wind) => {
            yaku.push((Yaku::Sixihu(FourWinds::Little), SINGLE))
        }
        _ => {}
    }
    yaku
}

fn heavenly(win: Win) -> Option<Entry> {
    match win {
        Win::Heavenly(h) => Some((Yaku::Tianhu(h), SINGLE)),
        _ => None,
    }
}

pub(super) fn yakuman(reading: &Reading, tiles: &TileSet, win: Win) -> Option<Yakuman> {
    let mut yaku: YakumanList = heavenly(win).into_iter().collect();
    if let Reading::Regular(groups) = reading {
        yaku.extend(regular_yakuman(groups, win.completion()));
    }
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
    Yakuman::from_list(yaku)
}

fn guoshiwushuang(counts: &TileCounts, win: TileKind) -> Option<(Yaku, YakumanMultiple)> {
    let yaojiu = || TileKind::all().filter(|k| k.is_yaojiu());
    let pairs = yaojiu().filter(|k| counts[*k].get() == 2).count();
    let shape = pairs == 1 && yaojiu().all(|k| matches!(counts[k].get(), 1 | 2));
    let entry = if counts[win].get() == 2 {
        (Yaku::Guoshiwushuang(GuoshiWait::Thirteen), DOUBLE)
    } else {
        (Yaku::Guoshiwushuang(GuoshiWait::Single), SINGLE)
    };
    shape.then_some(entry)
}

fn jiulianbaodeng(counts: &TileCounts, win: TileKind) -> Option<(Yaku, YakumanMultiple)> {
    const PURE: [u8; 9] = [3, 1, 1, 1, 1, 1, 1, 1, 3];
    let TileKind::Number(suit, rank) = win else {
        return None;
    };
    let mut suit_counts = counts.suit_counts(suit);
    let total: u8 = suit_counts.iter().sum();
    let shape = total == 14 && suit_counts.iter().zip(PURE).all(|(&n, min)| n >= min);
    suit_counts[usize::from(rank.get() - 1)] -= 1;
    let entry = if suit_counts == PURE {
        (Yaku::Jiulianbaodeng(JiulianWait::Nine), DOUBLE)
    } else {
        (Yaku::Jiulianbaodeng(JiulianWait::Single), SINGLE)
    };
    shape.then_some(entry)
}

fn called_honor(fulou: &Fulou) -> Option<(Honor, Option<Relative>)> {
    let (tile, from) = match fulou {
        Fulou::Chi(_) => return None,
        Fulou::Peng(m) => (m.tiles()[0], Some(m.from())),
        Fulou::Daiminkan(m) => (m.called(), Some(m.from())),
        Fulou::Kakan(m) => (m.added(), Some(m.peng().from())),
        Fulou::Ankan(m) => (m.tiles()[0], None),
    };
    match tile.kind() {
        TileKind::Honor(honor) => Some((honor, from)),
        TileKind::Number(..) => None,
    }
}

pub(super) fn pao(melds: &[Fulou], yaku: Yaku) -> Option<Relative> {
    let (pick, needed): (fn(Honor) -> bool, usize) = match yaku {
        Yaku::Dasanyuan => (Honor::is_dragon, 3),
        Yaku::Sixihu(FourWinds::Big) => (Honor::is_wind, 4),
        _ => return None,
    };
    let called: Vec<Option<Relative>> = melds
        .iter()
        .filter_map(called_honor)
        .filter(|(honor, _)| pick(*honor))
        .map(|(_, from)| from)
        .collect();
    if called.len() == needed {
        called.last().copied().flatten()
    } else {
        None
    }
}

pub(super) fn shape_yakuman(
    counts: &TileCounts,
    melds: &[Fulou],
    win: TileKind,
) -> Option<(Yaku, YakumanMultiple)> {
    if !melds.is_empty() {
        return None;
    }
    guoshiwushuang(counts, win).or_else(|| jiulianbaodeng(counts, win))
}

#[cfg(test)]
mod tests {
    use super::super::{
        Deposits, HuleError, HuleParam, HuleResult, HuleValue, Riichi, RiichiKind, Ron, Win, hule,
    };
    use super::*;
    use crate::rule::Rule;
    use crate::seat::{Seats, Wind};
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiView;
    use crate::tile::Tile;
    use crate::yaku::{Heavenly, Value, YakumanCount};

    fn hule_with(shoupai: &str, ron: Option<&str>, rule: Rule, dora: &str) -> HuleResult {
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
        hule(&Shoupai::from_notation(shoupai).unwrap(), win, &param)
            .unwrap()
            .unwrap()
    }

    fn yakuman(list: &[(Yaku, u8)]) -> Vec<(Yaku, Value)> {
        list.iter()
            .map(|&(y, n)| (y, Value::Yakuman(multiple(n))))
            .collect()
    }

    fn multiple(n: u8) -> YakumanMultiple {
        match n {
            1 => YakumanMultiple::Single,
            2 => YakumanMultiple::Double,
            _ => panic!("multiple {n}"),
        }
    }

    fn count(n: u8) -> HuleValue {
        HuleValue::Yakuman(YakumanCount::new(n).unwrap())
    }

    #[test]
    fn each_yakuman() {
        let cases: [(&str, Option<&str>, Yaku, u8); 11] = [
            (
                "m33m111p333s777z111",
                None,
                Yaku::Sianke(SiankeWait::Shanpon),
                1,
            ),
            (
                "m111p333s777z111m3",
                Some("m3"),
                Yaku::Sianke(SiankeWait::Tanki),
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
        for (shoupai, ron, yaku, n) in cases {
            let r = hule_with(shoupai, ron, Rule::default(), "m2");
            assert_eq!(r.yaku, yakuman(&[(yaku, n)]), "{shoupai}");
            assert_eq!(r.value(), count(n), "{shoupai}");
            let score = 32000 * i32::from(n);
            assert_eq!(r.score, score, "{shoupai}");
        }
    }

    #[test]
    fn compound_yakuman() {
        let shoupai = "z77111z444,z222+,z333-";
        let yaku = yakuman(&[(Yaku::Sixihu(FourWinds::Big), 2), (Yaku::Ziyise, 1)]);
        let r = hule_with(shoupai, None, Rule::default(), "z1");
        assert_eq!(r.yaku, yaku);
        assert_eq!((r.value(), r.score), (count(3), 96000));
        assert_eq!(r.fenpei, Seats::from([-48000, 96000, -24000, -24000]));

        let single = Rule {
            yakuman_compound: false,
            ..Rule::default()
        };
        let r = hule_with(shoupai, None, single.clone(), "z1");
        assert_eq!(r.yaku, yaku);
        assert_eq!((r.value(), r.score), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));

        let r = hule_with("s22233344466s88s8", None, single, "z1");
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Sianke(SiankeWait::Shanpon), 1), (Yaku::Lvyise, 1)])
        );
    }

    #[test]
    fn double_yakuman_follows_the_rule() {
        let rule = Rule {
            double_yakuman: false,
            ..Rule::default()
        };
        let cases = [
            ("m111p333s777z111m3", "m3", Yaku::Sianke(SiankeWait::Tanki)),
            ("m22z22244,z333+,z111-", "z4", Yaku::Sixihu(FourWinds::Big)),
        ];
        for (shoupai, ron, yaku) in cases {
            let r = hule_with(shoupai, Some(ron), rule.clone(), "z1");
            assert_eq!(r.yaku, yakuman(&[(yaku, 1)]), "{shoupai}");
            assert_eq!((r.value(), r.score), (count(1), 32000), "{shoupai}");
            assert_eq!(r.fenpei, Seats::from([0, 32000, 0, -32000]), "{shoupai}");
        }
    }

    #[test]
    fn shape_yakuman_have_no_fu_and_no_dora() {
        let cases = [
            (
                "m119p19s19z1234567",
                None,
                Yaku::Guoshiwushuang(GuoshiWait::Single),
                1,
            ),
            (
                "m19p19s19z1234567m1",
                None,
                Yaku::Guoshiwushuang(GuoshiWait::Thirteen),
                2,
            ),
            (
                "m1112235678999",
                Some("m4"),
                Yaku::Jiulianbaodeng(JiulianWait::Single),
                1,
            ),
            (
                "m1112345678999",
                Some("m2"),
                Yaku::Jiulianbaodeng(JiulianWait::Nine),
                2,
            ),
            (
                "m11123456789995",
                None,
                Yaku::Jiulianbaodeng(JiulianWait::Nine),
                2,
            ),
            (
                "s1113445678999s2",
                None,
                Yaku::Jiulianbaodeng(JiulianWait::Single),
                1,
            ),
        ];
        for (shoupai, ron, yaku, n) in cases {
            let r = hule_with(shoupai, ron, Rule::default(), "m9");
            assert_eq!(r.yaku, yakuman(&[(yaku, n)]), "{shoupai}");
            assert_eq!(r.value(), count(n), "{shoupai}");
        }
    }

    #[test]
    fn single_yakuman_shapes_without_double_yakuman() {
        let rule = Rule {
            double_yakuman: false,
            ..Rule::default()
        };
        let r = hule_with("m19p19s19z1234567", Some("m1"), rule.clone(), "z1");
        let thirteen = Yaku::Guoshiwushuang(GuoshiWait::Thirteen);
        assert_eq!(r.yaku, yakuman(&[(thirteen, 1)]));
        assert_eq!((r.value(), r.score), (count(1), 32000));
        let r = hule_with("m1112345678999", Some("m2"), rule, "z1");
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Jiulianbaodeng(JiulianWait::Nine), 1)])
        );
    }

    #[test]
    fn incomplete_thirteen_orphans_is_no_win() {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            vec![Tile::parse("z1").unwrap()],
            None,
            Deposits::default(),
        )
        .unwrap();
        let win = Win::Ron(Ron {
            tile: Tile::parse("m1").unwrap(),
            from: Relative::Across,
        });
        let shoupai = Shoupai::from_notation("m19p19s19z1234566").unwrap();
        assert_eq!(hule(&shoupai, win, &param), Ok(None));
    }

    #[test]
    fn yakuman_beats_counted_yakuman() {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            vec![Tile::parse("m2").unwrap()],
            Some(Riichi {
                kind: RiichiKind::Single,
                ippatsu: true,
                ura_dora: vec![Tile::parse("m5").unwrap()],
            }),
            Deposits::default(),
        )
        .unwrap();
        let shoupai = Shoupai::from_notation("m11123457899996*").unwrap();
        let r = hule(&shoupai, Win::Tsumo, &param).unwrap().unwrap();
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Jiulianbaodeng(JiulianWait::Single), 1)])
        );
        assert_eq!((r.value(), r.score), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));
    }

    fn pao_hule(shoupai: &str, ron: Option<(&str, Relative)>, rule: Rule) -> HuleResult {
        let param = HuleParam::new(
            rule,
            Wind::East,
            Wind::South,
            vec![Tile::parse("m1").unwrap()],
            None,
            Deposits {
                honba: 1,
                riichi_sticks: 1,
            },
        )
        .unwrap();
        let win = match ron {
            None => Win::Tsumo,
            Some((t, from)) => Win::Ron(Ron {
                tile: Tile::parse(t).unwrap(),
                from,
            }),
        };
        hule(&Shoupai::from_notation(shoupai).unwrap(), win, &param)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn the_last_called_fulou_makes_pao() {
        let no_pao = Rule {
            yakuman_pao: false,
            ..Rule::default()
        };
        let cases = [
            (
                "m2234,z555-5,z6666,z777+",
                "m5",
                Seats::from([0, 33300, -16000, -16300]),
                Seats::from([0, 33300, 0, -32300]),
            ),
            (
                "m2,z222+,z4444,z333+,z111-",
                "m2",
                Seats::from([-32000, 65300, 0, -32300]),
                Seats::from([0, 65300, 0, -64300]),
            ),
        ];
        for (shoupai, tile, with_pao, without) in cases {
            let ron = Some((tile, Relative::Across));
            let r = pao_hule(shoupai, ron, Rule::default());
            assert_eq!(r.fenpei, with_pao, "{shoupai}");
            assert_eq!(
                pao_hule(shoupai, ron, no_pao.clone()).fenpei,
                without,
                "{shoupai}"
            );
        }
    }

    #[test]
    fn pao_follows_fulou_order() {
        let dasanyuan = [
            ("m2234,z5555,z666-,z777+", Some(Relative::Next)),
            ("m2234,z555-,z6666,z777+", Some(Relative::Next)),
            ("m2234,z555-,z666+,z7777", None),
            ("m2234,z555+5,z666-,z777=", Some(Relative::Across)),
            ("m2234,z666-,z777=,z5555+", Some(Relative::Next)),
            ("m2234,z777=,z555-,z666+6", Some(Relative::Next)),
            ("m22z555,z666-,z777+", None),
        ];
        for (shoupai, expected) in dasanyuan {
            let melds = Shoupai::from_notation(shoupai).unwrap().melds().to_vec();
            assert_eq!(pao(&melds, Yaku::Dasanyuan), expected, "{shoupai}");
        }
        let big = Yaku::Sixihu(FourWinds::Big);
        let sixihu = [
            ("m2,z222+,z4444,z333+,z111-", Some(Relative::Prev)),
            ("m2,z222+,z333+,z111-,z4444", None),
            ("m22z111,z222+,z333+,z444-", None),
        ];
        for (shoupai, expected) in sixihu {
            let melds = Shoupai::from_notation(shoupai).unwrap().melds().to_vec();
            assert_eq!(pao(&melds, big), expected, "{shoupai}");
        }
        let little = Shoupai::from_notation("m22z11,z222+,z333+,z444-").unwrap();
        assert_eq!(pao(&little.melds(), Yaku::Sixihu(FourWinds::Little)), None);
    }

    #[test]
    fn ankan_makes_no_pao() {
        let r = pao_hule(
            "m2234,z555+,z666+,z7777",
            Some(("m5", Relative::Across)),
            Rule::default(),
        );
        assert_eq!(r.fenpei, Seats::from([0, 33300, 0, -32300]));
    }

    #[test]
    fn pao_for_a_single_yakuman_count() {
        let single = Rule {
            yakuman_compound: false,
            ..Rule::default()
        };
        let r = pao_hule("z77,z111-,z2222,z333=3,z444+", None, single.clone());
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Sixihu(FourWinds::Big), 2), (Yaku::Ziyise, 1)])
        );
        assert_eq!((r.value(), r.score), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([0, 33300, -32300, 0]));
        let r = pao_hule(
            "z7,z111-,z2222,z333=3,z444+",
            Some(("z7", Relative::Prev)),
            single,
        );
        assert_eq!(r.fenpei, Seats::from([-16300, 33300, -16000, 0]));
    }

    fn heavenly_param(seat: Wind, dora: &[&str], riichi: bool) -> HuleParam {
        HuleParam::new(
            Rule::default(),
            Wind::East,
            seat,
            dora.iter().map(|t| Tile::parse(t).unwrap()).collect(),
            riichi.then(|| Riichi {
                kind: RiichiKind::Double,
                ippatsu: false,
                ura_dora: dora.iter().map(|t| Tile::parse(t).unwrap()).collect(),
            }),
            Deposits::default(),
        )
        .unwrap()
    }

    #[test]
    fn heavenly_wins_are_yakuman() {
        let tenhou = Win::Heavenly(Heavenly::Tenhou);
        let chiihou = Win::Heavenly(Heavenly::Chiihou);
        let shoupai = |s| Shoupai::from_notation(s).unwrap();
        let plain = shoupai("m344556s24678z66s3");
        let dealer = heavenly_param(Wind::East, &["z1"], false);
        let south = heavenly_param(Wind::South, &["z1"], false);

        let r = hule(&plain, tenhou, &dealer).unwrap().unwrap();
        assert_eq!(r.yaku, yakuman(&[(Yaku::Tianhu(Heavenly::Tenhou), 1)]));
        assert_eq!((r.value(), r.score), (count(1), 48000));
        assert_eq!(r.fenpei, Seats::from([48000, -16000, -16000, -16000]));

        let r = hule(&plain, chiihou, &south).unwrap().unwrap();
        assert_eq!(r.yaku, yakuman(&[(Yaku::Tianhu(Heavenly::Chiihou), 1)]));
        assert_eq!((r.value(), r.score), (count(1), 32000));

        let r = hule(&shoupai("m19p19s19z1234567m1"), tenhou, &dealer)
            .unwrap()
            .unwrap();
        let thirteen = Yaku::Guoshiwushuang(GuoshiWait::Thirteen);
        assert_eq!(
            r.yaku,
            yakuman(&[(Yaku::Tianhu(Heavenly::Tenhou), 1), (thirteen, 2)])
        );
        assert_eq!((r.value(), r.score), (count(3), 144000));

        let r = hule(&shoupai("m33m111p333s777z111"), chiihou, &south)
            .unwrap()
            .unwrap();
        assert_eq!(
            r.yaku,
            yakuman(&[
                (Yaku::Tianhu(Heavenly::Chiihou), 1),
                (Yaku::Sianke(SiankeWait::Shanpon), 1)
            ])
        );

        assert_eq!(
            hule(&shoupai("m344556s24678z16s3"), tenhou, &dealer),
            Ok(None)
        );
    }

    #[test]
    fn the_later_of_equal_yakuman_readings_wins() {
        let mut param = heavenly_param(Wind::South, &["z1"], false);
        param.rule.yakuman_compound = false;
        let shoupai = Shoupai::from_notation("m11222333444z555").unwrap();
        let r = hule(&shoupai, Win::Heavenly(Heavenly::Chiihou), &param)
            .unwrap()
            .unwrap();
        assert_eq!(r.yaku, yakuman(&[(Yaku::Tianhu(Heavenly::Chiihou), 1)]));
        assert_eq!((r.value(), r.score), (count(1), 32000));
    }

    #[test]
    fn heavenly_wins_need_the_first_uninterrupted_draw() {
        let tenhou = Win::Heavenly(Heavenly::Tenhou);
        let chiihou = Win::Heavenly(Heavenly::Chiihou);
        let shoupai = |s| Shoupai::from_notation(s).unwrap();
        let plain = shoupai("m344556s24678z66s3");
        let dealer = heavenly_param(Wind::East, &["z1"], false);
        let south = heavenly_param(Wind::South, &["z1"], false);
        assert_eq!(hule(&plain, tenhou, &south), Err(HuleError::HeavenlySeat));
        assert_eq!(hule(&plain, chiihou, &dealer), Err(HuleError::HeavenlySeat));
        let interrupted = [
            (
                shoupai("m344556s24678z66s3*"),
                heavenly_param(Wind::South, &["z1"], true),
            ),
            (
                shoupai("m344556s24z66s3,z7777"),
                heavenly_param(Wind::South, &["z1", "z2"], false),
            ),
            (shoupai("m344556s24z66s3,p888+"), south.clone()),
            (plain, heavenly_param(Wind::South, &["z1", "z2"], false)),
        ];
        for (h, p) in interrupted {
            assert_eq!(hule(&h, chiihou, &p), Err(HuleError::HeavenlyInterrupted));
        }
    }
}
