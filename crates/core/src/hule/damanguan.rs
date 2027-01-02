use super::hupai::{PaiSet, kezi, n_gangzi};
use super::mianzi::{Mianzi, Reading, Shape};
use super::param::{Completion, Hule};
use crate::fulou::{Fulou, Relative};
use crate::hupai::{DamanguanMultiple, GuoshiWait, HupaiName, JiulianWait, SiankeWait, Sixihu};
use crate::pai::{PaiKind, Zipai};
use crate::shoupai::PaiCounts;

const SINGLE: DamanguanMultiple = DamanguanMultiple::Single;
const DOUBLE: DamanguanMultiple = DamanguanMultiple::Double;

pub(super) type Entry = (HupaiName, DamanguanMultiple);

type DamanguanList = Vec<Entry>;

pub(super) struct Damanguan {
    pub(super) first: Entry,
    pub(super) rest: Vec<Entry>,
}

impl Damanguan {
    fn from_list(list: DamanguanList) -> Option<Damanguan> {
        let mut entries = list.into_iter();
        let first = entries.next()?;
        Some(Damanguan {
            first,
            rest: entries.collect(),
        })
    }

    pub(super) fn with_shape(hule_kind: Hule, shape: Entry) -> Damanguan {
        match tianhu(hule_kind) {
            Some(first) => Damanguan {
                first,
                rest: vec![shape],
            },
            None => Damanguan {
                first: shape,
                rest: Vec::new(),
            },
        }
    }
}

fn zipai_kezi(mianzi: &[Mianzi], pick: fn(Zipai) -> bool) -> usize {
    kezi(mianzi)
        .filter(|k| matches!(k, PaiKind::Zipai(h) if pick(*h)))
        .count()
}

fn jiangpai_is(mianzi: &[Mianzi], pick: fn(Zipai) -> bool) -> bool {
    mianzi
        .iter()
        .any(|g| matches!(g.shape, Shape::Jiangpai(PaiKind::Zipai(h)) if pick(h)))
}

fn yiban_damanguan(mianzi: &[Mianzi], completion: Completion) -> DamanguanList {
    let mut hupai = Vec::new();
    if mianzi.iter().filter(|g| g.is_ankezi(completion)).count() == 4 {
        let danqi = mianzi
            .iter()
            .any(|g| matches!(g.shape, Shape::Jiangpai(_)) && g.wait.is_some());
        hupai.push(if danqi {
            (HupaiName::Sianke(SiankeWait::Danqi), DOUBLE)
        } else {
            (HupaiName::Sianke(SiankeWait::Shanpon), SINGLE)
        });
    }
    if zipai_kezi(mianzi, Zipai::is_sanyuanpai) == 3 {
        hupai.push((HupaiName::Dasanyuan, SINGLE));
    }
    match zipai_kezi(mianzi, Zipai::is_feng) {
        4 => hupai.push((HupaiName::Sixihu(Sixihu::Big), DOUBLE)),
        3 if jiangpai_is(mianzi, Zipai::is_feng) => {
            hupai.push((HupaiName::Sixihu(Sixihu::Little), SINGLE))
        }
        _ => {}
    }
    hupai
}

fn tianhu(hule_kind: Hule) -> Option<Entry> {
    match hule_kind {
        Hule::Tianhu(h) => Some((HupaiName::Tianhu(h), SINGLE)),
        _ => None,
    }
}

pub(super) fn damanguan(reading: &Reading, pai: &PaiSet, hule_kind: Hule) -> Option<Damanguan> {
    let mut hupai: DamanguanList = tianhu(hule_kind).into_iter().collect();
    if let Reading::Yiban(mianzi) = reading {
        hupai.extend(yiban_damanguan(mianzi, hule_kind.completion()));
    }
    hupai.extend(
        [
            (HupaiName::Ziyise, pai.ziyise()),
            (HupaiName::Lvyise, pai.lvyise()),
            (HupaiName::Qinglaotou, pai.qinglaotou()),
        ]
        .into_iter()
        .filter(|(_, holds)| *holds)
        .map(|(y, _)| (y, SINGLE)),
    );
    if let Reading::Yiban(mianzi) = reading
        && n_gangzi(mianzi) == 4
    {
        hupai.push((HupaiName::Sigangzi, SINGLE));
    }
    Damanguan::from_list(hupai)
}

fn guoshiwushuang(counts: &PaiCounts, hulepai: PaiKind) -> Option<(HupaiName, DamanguanMultiple)> {
    let yaojiu = || PaiKind::all().filter(|k| k.is_yaojiu());
    let duizi = yaojiu().filter(|k| counts[*k].get() == 2).count();
    let shape = duizi == 1 && yaojiu().all(|k| matches!(counts[k].get(), 1 | 2));
    let entry = if counts[hulepai].get() == 2 {
        (HupaiName::Guoshiwushuang(GuoshiWait::Thirteen), DOUBLE)
    } else {
        (HupaiName::Guoshiwushuang(GuoshiWait::Single), SINGLE)
    };
    shape.then_some(entry)
}

fn jiulianbaodeng(counts: &PaiCounts, hulepai: PaiKind) -> Option<(HupaiName, DamanguanMultiple)> {
    const PURE: [u8; 9] = [3, 1, 1, 1, 1, 1, 1, 1, 3];
    let PaiKind::Shupai(suit, rank) = hulepai else {
        return None;
    };
    let mut suit_counts = counts.suit_counts(suit);
    let total: u8 = suit_counts.iter().sum();
    let shape = total == 14 && suit_counts.iter().zip(PURE).all(|(&n, min)| n >= min);
    suit_counts[usize::from(rank.get() - 1)] -= 1;
    let entry = if suit_counts == PURE {
        (HupaiName::Jiulianbaodeng(JiulianWait::Nine), DOUBLE)
    } else {
        (HupaiName::Jiulianbaodeng(JiulianWait::Single), SINGLE)
    };
    shape.then_some(entry)
}

fn called_zipai(fulou: &Fulou) -> Option<(Zipai, Option<Relative>)> {
    let (pai, from) = match fulou {
        Fulou::Chi(_) => return None,
        Fulou::Peng(m) => (m.pai()[0], Some(m.from())),
        Fulou::Daminggang(m) => (m.called(), Some(m.from())),
        Fulou::Jiagang(m) => (m.added(), Some(m.peng().from())),
        Fulou::Angang(m) => (m.pai()[0], None),
    };
    match pai.kind() {
        PaiKind::Zipai(zipai) => Some((zipai, from)),
        PaiKind::Shupai(..) => None,
    }
}

pub(super) fn baojia(fulou: &[Fulou], hupai: HupaiName) -> Option<Relative> {
    let (pick, needed): (fn(Zipai) -> bool, usize) = match hupai {
        HupaiName::Dasanyuan => (Zipai::is_sanyuanpai, 3),
        HupaiName::Sixihu(Sixihu::Big) => (Zipai::is_feng, 4),
        _ => return None,
    };
    let called: Vec<Option<Relative>> = fulou
        .iter()
        .filter_map(called_zipai)
        .filter(|(zipai, _)| pick(*zipai))
        .map(|(_, from)| from)
        .collect();
    if called.len() == needed {
        called.last().copied().flatten()
    } else {
        None
    }
}

pub(super) fn shape_damanguan(
    counts: &PaiCounts,
    fulou: &[Fulou],
    hulepai: PaiKind,
) -> Option<(HupaiName, DamanguanMultiple)> {
    if !fulou.is_empty() {
        return None;
    }
    guoshiwushuang(counts, hulepai).or_else(|| jiulianbaodeng(counts, hulepai))
}

#[cfg(test)]
mod tests {
    use super::super::{
        Hule, HuleError, HuleParam, HuleResult, HuleValue, Jicun, Lizhi, LizhiKind, Rong, hule,
    };
    use super::*;
    use crate::hupai::{Damanguan, Tianhu, Value};
    use crate::pai::Pai;
    use crate::rule::Rule;
    use crate::seat::{Feng, Seats};
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiView;

    fn hule_with(shoupai: &str, rong: Option<&str>, rule: Rule, baopai: &str) -> HuleResult {
        let param = HuleParam::new(
            rule,
            Feng::East,
            Feng::South,
            vec![Pai::parse(baopai).unwrap()],
            None,
            Jicun::default(),
        )
        .unwrap();
        let hule_kind = match rong {
            None => Hule::Zimo,
            Some(t) => Hule::Rong(Rong {
                pai: Pai::parse(t).unwrap(),
                from: Relative::Across,
            }),
        };
        hule(&Shoupai::from_notation(shoupai).unwrap(), hule_kind, &param)
            .unwrap()
            .unwrap()
    }

    fn damanguan(list: &[(HupaiName, u8)]) -> Vec<(HupaiName, Value)> {
        list.iter()
            .map(|&(y, n)| (y, Value::Damanguan(multiple(n))))
            .collect()
    }

    fn multiple(n: u8) -> DamanguanMultiple {
        match n {
            1 => DamanguanMultiple::Single,
            2 => DamanguanMultiple::Double,
            _ => panic!("multiple {n}"),
        }
    }

    fn count(n: u8) -> HuleValue {
        HuleValue::Damanguan(Damanguan::new(n).unwrap())
    }

    #[test]
    fn each_yakuman() {
        let cases: [(&str, Option<&str>, HupaiName, u8); 11] = [
            (
                "m33m111p333s777z111",
                None,
                HupaiName::Sianke(SiankeWait::Shanpon),
                1,
            ),
            (
                "m111p333s777z111m3",
                Some("m3"),
                HupaiName::Sianke(SiankeWait::Danqi),
                2,
            ),
            ("z555m456p22z66,z777+", Some("z6"), HupaiName::Dasanyuan, 1),
            (
                "m234z2244,z333+,z111-",
                Some("z4"),
                HupaiName::Sixihu(Sixihu::Little),
                1,
            ),
            (
                "m22z22244,z333+,z111-",
                Some("z4"),
                HupaiName::Sixihu(Sixihu::Big),
                2,
            ),
            ("z1112277,z555=,z444+", Some("z7"), HupaiName::Ziyise, 1),
            ("z1122334455667", Some("z7"), HupaiName::Ziyise, 1),
            ("s22334466z66,s888+", Some("z6"), HupaiName::Lvyise, 1),
            ("s4466,s222=,s333+,s888-", Some("s6"), HupaiName::Lvyise, 1),
            (
                "s11p111m11,s999-,m999=",
                Some("m1"),
                HupaiName::Qinglaotou,
                1,
            ),
            (
                "m1,z5555,p222+2,p777-7,s1111-",
                Some("m1"),
                HupaiName::Sigangzi,
                1,
            ),
        ];
        for (shoupai, rong, hupai, n) in cases {
            let r = hule_with(shoupai, rong, Rule::default(), "m2");
            assert_eq!(r.hupai, damanguan(&[(hupai, n)]), "{shoupai}");
            assert_eq!(r.value(), count(n), "{shoupai}");
            let defen = 32000 * i32::from(n);
            assert_eq!(r.defen, defen, "{shoupai}");
        }
    }

    #[test]
    fn compound_yakuman() {
        let shoupai = "z77111z444,z222+,z333-";
        let hupai = damanguan(&[(HupaiName::Sixihu(Sixihu::Big), 2), (HupaiName::Ziyise, 1)]);
        let r = hule_with(shoupai, None, Rule::default(), "z1");
        assert_eq!(r.hupai, hupai);
        assert_eq!((r.value(), r.defen), (count(3), 96000));
        assert_eq!(r.fenpei, Seats::from([-48000, 96000, -24000, -24000]));

        let single = Rule {
            damanguan_compound: false,
            ..Rule::default()
        };
        let r = hule_with(shoupai, None, single.clone(), "z1");
        assert_eq!(r.hupai, hupai);
        assert_eq!((r.value(), r.defen), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));

        let r = hule_with("s22233344466s88s8", None, single, "z1");
        assert_eq!(
            r.hupai,
            damanguan(&[
                (HupaiName::Sianke(SiankeWait::Shanpon), 1),
                (HupaiName::Lvyise, 1)
            ])
        );
    }

    #[test]
    fn double_yakuman_follows_the_rule() {
        let rule = Rule {
            double_damanguan: false,
            ..Rule::default()
        };
        let cases = [
            (
                "m111p333s777z111m3",
                "m3",
                HupaiName::Sianke(SiankeWait::Danqi),
            ),
            (
                "m22z22244,z333+,z111-",
                "z4",
                HupaiName::Sixihu(Sixihu::Big),
            ),
        ];
        for (shoupai, rong, hupai) in cases {
            let r = hule_with(shoupai, Some(rong), rule.clone(), "z1");
            assert_eq!(r.hupai, damanguan(&[(hupai, 1)]), "{shoupai}");
            assert_eq!((r.value(), r.defen), (count(1), 32000), "{shoupai}");
            assert_eq!(r.fenpei, Seats::from([0, 32000, 0, -32000]), "{shoupai}");
        }
    }

    #[test]
    fn shape_yakuman_have_no_fu_and_no_dora() {
        let cases = [
            (
                "m119p19s19z1234567",
                None,
                HupaiName::Guoshiwushuang(GuoshiWait::Single),
                1,
            ),
            (
                "m19p19s19z1234567m1",
                None,
                HupaiName::Guoshiwushuang(GuoshiWait::Thirteen),
                2,
            ),
            (
                "m1112235678999",
                Some("m4"),
                HupaiName::Jiulianbaodeng(JiulianWait::Single),
                1,
            ),
            (
                "m1112345678999",
                Some("m2"),
                HupaiName::Jiulianbaodeng(JiulianWait::Nine),
                2,
            ),
            (
                "m11123456789995",
                None,
                HupaiName::Jiulianbaodeng(JiulianWait::Nine),
                2,
            ),
            (
                "s1113445678999s2",
                None,
                HupaiName::Jiulianbaodeng(JiulianWait::Single),
                1,
            ),
        ];
        for (shoupai, rong, hupai, n) in cases {
            let r = hule_with(shoupai, rong, Rule::default(), "m9");
            assert_eq!(r.hupai, damanguan(&[(hupai, n)]), "{shoupai}");
            assert_eq!(r.value(), count(n), "{shoupai}");
        }
    }

    #[test]
    fn single_yakuman_shapes_without_double_yakuman() {
        let rule = Rule {
            double_damanguan: false,
            ..Rule::default()
        };
        let r = hule_with("m19p19s19z1234567", Some("m1"), rule.clone(), "z1");
        let thirteen = HupaiName::Guoshiwushuang(GuoshiWait::Thirteen);
        assert_eq!(r.hupai, damanguan(&[(thirteen, 1)]));
        assert_eq!((r.value(), r.defen), (count(1), 32000));
        let r = hule_with("m1112345678999", Some("m2"), rule, "z1");
        assert_eq!(
            r.hupai,
            damanguan(&[(HupaiName::Jiulianbaodeng(JiulianWait::Nine), 1)])
        );
    }

    #[test]
    fn incomplete_thirteen_orphans_is_no_hule() {
        let param = HuleParam::new(
            Rule::default(),
            Feng::East,
            Feng::South,
            vec![Pai::parse("z1").unwrap()],
            None,
            Jicun::default(),
        )
        .unwrap();
        let hule_kind = Hule::Rong(Rong {
            pai: Pai::parse("m1").unwrap(),
            from: Relative::Across,
        });
        let shoupai = Shoupai::from_notation("m19p19s19z1234566").unwrap();
        assert_eq!(hule(&shoupai, hule_kind, &param), Ok(None));
    }

    #[test]
    fn yakuman_beats_counted_yakuman() {
        let param = HuleParam::new(
            Rule::default(),
            Feng::East,
            Feng::South,
            vec![Pai::parse("m2").unwrap()],
            Some(Lizhi {
                kind: LizhiKind::Single,
                yifa: true,
                fubaopai: vec![Pai::parse("m5").unwrap()],
            }),
            Jicun::default(),
        )
        .unwrap();
        let shoupai = Shoupai::from_notation("m11123457899996*").unwrap();
        let r = hule(&shoupai, Hule::Zimo, &param).unwrap().unwrap();
        assert_eq!(
            r.hupai,
            damanguan(&[(HupaiName::Jiulianbaodeng(JiulianWait::Single), 1)])
        );
        assert_eq!((r.value(), r.defen), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));
    }

    fn baojia_hule(shoupai: &str, rong: Option<(&str, Relative)>, rule: Rule) -> HuleResult {
        let param = HuleParam::new(
            rule,
            Feng::East,
            Feng::South,
            vec![Pai::parse("m1").unwrap()],
            None,
            Jicun {
                changbang: 1,
                lizhibang: 1,
            },
        )
        .unwrap();
        let hule_kind = match rong {
            None => Hule::Zimo,
            Some((t, from)) => Hule::Rong(Rong {
                pai: Pai::parse(t).unwrap(),
                from,
            }),
        };
        hule(&Shoupai::from_notation(shoupai).unwrap(), hule_kind, &param)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn the_last_called_fulou_makes_pao() {
        let no_baojia = Rule {
            damanguan_baojia: false,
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
        for (shoupai, pai, with_baojia, without) in cases {
            let rong = Some((pai, Relative::Across));
            let r = baojia_hule(shoupai, rong, Rule::default());
            assert_eq!(r.fenpei, with_baojia, "{shoupai}");
            assert_eq!(
                baojia_hule(shoupai, rong, no_baojia.clone()).fenpei,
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
            let fulou = Shoupai::from_notation(shoupai)
                .unwrap()
                .fulou_list()
                .to_vec();
            assert_eq!(baojia(&fulou, HupaiName::Dasanyuan), expected, "{shoupai}");
        }
        let big = HupaiName::Sixihu(Sixihu::Big);
        let sixihu = [
            ("m2,z222+,z4444,z333+,z111-", Some(Relative::Prev)),
            ("m2,z222+,z333+,z111-,z4444", None),
            ("m22z111,z222+,z333+,z444-", None),
        ];
        for (shoupai, expected) in sixihu {
            let fulou = Shoupai::from_notation(shoupai)
                .unwrap()
                .fulou_list()
                .to_vec();
            assert_eq!(baojia(&fulou, big), expected, "{shoupai}");
        }
        let little = Shoupai::from_notation("m22z11,z222+,z333+,z444-").unwrap();
        assert_eq!(
            baojia(&little.fulou_list(), HupaiName::Sixihu(Sixihu::Little)),
            None
        );
    }

    #[test]
    fn angang_makes_no_pao() {
        let r = baojia_hule(
            "m2234,z555+,z666+,z7777",
            Some(("m5", Relative::Across)),
            Rule::default(),
        );
        assert_eq!(r.fenpei, Seats::from([0, 33300, 0, -32300]));
    }

    #[test]
    fn pao_for_a_single_yakuman_count() {
        let single = Rule {
            damanguan_compound: false,
            ..Rule::default()
        };
        let r = baojia_hule("z77,z111-,z2222,z333=3,z444+", None, single.clone());
        assert_eq!(
            r.hupai,
            damanguan(&[(HupaiName::Sixihu(Sixihu::Big), 2), (HupaiName::Ziyise, 1)])
        );
        assert_eq!((r.value(), r.defen), (count(1), 32000));
        assert_eq!(r.fenpei, Seats::from([0, 33300, -32300, 0]));
        let r = baojia_hule(
            "z7,z111-,z2222,z333=3,z444+",
            Some(("z7", Relative::Prev)),
            single,
        );
        assert_eq!(r.fenpei, Seats::from([-16300, 33300, -16000, 0]));
    }

    fn tianhu_param(seat: Feng, baopai: &[&str], lizhi: bool) -> HuleParam {
        HuleParam::new(
            Rule::default(),
            Feng::East,
            seat,
            baopai.iter().map(|t| Pai::parse(t).unwrap()).collect(),
            lizhi.then(|| Lizhi {
                kind: LizhiKind::Double,
                yifa: false,
                fubaopai: baopai.iter().map(|t| Pai::parse(t).unwrap()).collect(),
            }),
            Jicun::default(),
        )
        .unwrap()
    }

    #[test]
    fn heavenly_hule_are_yakuman() {
        let tianhu = Hule::Tianhu(Tianhu::Tianhu);
        let dihu = Hule::Tianhu(Tianhu::Dihu);
        let shoupai = |s| Shoupai::from_notation(s).unwrap();
        let plain = shoupai("m344556s24678z66s3");
        let dealer = tianhu_param(Feng::East, &["z1"], false);
        let south = tianhu_param(Feng::South, &["z1"], false);

        let r = hule(&plain, tianhu, &dealer).unwrap().unwrap();
        assert_eq!(
            r.hupai,
            damanguan(&[(HupaiName::Tianhu(Tianhu::Tianhu), 1)])
        );
        assert_eq!((r.value(), r.defen), (count(1), 48000));
        assert_eq!(r.fenpei, Seats::from([48000, -16000, -16000, -16000]));

        let r = hule(&plain, dihu, &south).unwrap().unwrap();
        assert_eq!(r.hupai, damanguan(&[(HupaiName::Tianhu(Tianhu::Dihu), 1)]));
        assert_eq!((r.value(), r.defen), (count(1), 32000));

        let r = hule(&shoupai("m19p19s19z1234567m1"), tianhu, &dealer)
            .unwrap()
            .unwrap();
        let thirteen = HupaiName::Guoshiwushuang(GuoshiWait::Thirteen);
        assert_eq!(
            r.hupai,
            damanguan(&[(HupaiName::Tianhu(Tianhu::Tianhu), 1), (thirteen, 2)])
        );
        assert_eq!((r.value(), r.defen), (count(3), 144000));

        let r = hule(&shoupai("m33m111p333s777z111"), dihu, &south)
            .unwrap()
            .unwrap();
        assert_eq!(
            r.hupai,
            damanguan(&[
                (HupaiName::Tianhu(Tianhu::Dihu), 1),
                (HupaiName::Sianke(SiankeWait::Shanpon), 1)
            ])
        );

        assert_eq!(
            hule(&shoupai("m344556s24678z16s3"), tianhu, &dealer),
            Ok(None)
        );
    }

    #[test]
    fn the_later_of_equal_yakuman_readings_wins() {
        let mut param = tianhu_param(Feng::South, &["z1"], false);
        param.rule.damanguan_compound = false;
        let shoupai = Shoupai::from_notation("m11222333444z555").unwrap();
        let r = hule(&shoupai, Hule::Tianhu(Tianhu::Dihu), &param)
            .unwrap()
            .unwrap();
        assert_eq!(r.hupai, damanguan(&[(HupaiName::Tianhu(Tianhu::Dihu), 1)]));
        assert_eq!((r.value(), r.defen), (count(1), 32000));
    }

    #[test]
    fn heavenly_hule_need_the_first_uninterrupted_draw() {
        let tianhu = Hule::Tianhu(Tianhu::Tianhu);
        let dihu = Hule::Tianhu(Tianhu::Dihu);
        let shoupai = |s| Shoupai::from_notation(s).unwrap();
        let plain = shoupai("m344556s24678z66s3");
        let dealer = tianhu_param(Feng::East, &["z1"], false);
        let south = tianhu_param(Feng::South, &["z1"], false);
        assert_eq!(hule(&plain, tianhu, &south), Err(HuleError::TianhuSeat));
        assert_eq!(hule(&plain, dihu, &dealer), Err(HuleError::TianhuSeat));
        let interrupted = [
            (
                shoupai("m344556s24678z66s3*"),
                tianhu_param(Feng::South, &["z1"], true),
            ),
            (
                shoupai("m344556s24z66s3,z7777"),
                tianhu_param(Feng::South, &["z1", "z2"], false),
            ),
            (shoupai("m344556s24z66s3,p888+"), south.clone()),
            (plain, tianhu_param(Feng::South, &["z1", "z2"], false)),
        ];
        for (h, p) in interrupted {
            assert_eq!(hule(&h, dihu, &p), Err(HuleError::TianhuInterrupted));
        }
    }
}
