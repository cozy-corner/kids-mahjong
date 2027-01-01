use std::collections::BTreeSet;

use super::hudi::Hudi;
use super::mianzi::{Mianzi, Shape};
use super::param::{Completion, HuleParam, LizhiKind, Win};
use super::sum_fanshu;
use crate::pai::{Pai, PaiKind, Rank, Suit, Zipai};
use crate::yaku::{FanpaiKind, Fanshu, Haidi, Sanyuanpai, Yaku};

const ONE: Fanshu = Fanshu::new(1).unwrap();
const TWO: Fanshu = Fanshu::new(2).unwrap();
const THREE: Fanshu = Fanshu::new(3).unwrap();
const FIVE: Fanshu = Fanshu::new(5).unwrap();
const SIX: Fanshu = Fanshu::new(6).unwrap();

pub(super) type FanshuList = Vec<(Yaku, Fanshu)>;

pub(super) fn pre_hupai(param: &HuleParam, win: Win) -> FanshuList {
    let mut yaku = Vec::new();
    if let Some(lizhi) = &param.lizhi {
        yaku.push(match lizhi.kind {
            LizhiKind::Single => (Yaku::Lizhi, ONE),
            LizhiKind::Double => (Yaku::DoubleLizhi, TWO),
        });
        if lizhi.yifa {
            yaku.push((Yaku::Yifa, ONE));
        }
    }
    match win {
        Win::Haidimoyue => yaku.push((Yaku::Haidi(Haidi::Haidimoyue), ONE)),
        Win::Hedilaoyu(_) => yaku.push((Yaku::Haidi(Haidi::Hedilaoyu), ONE)),
        Win::Lingshang => yaku.push((Yaku::Lingshang, ONE)),
        Win::Qianggang(_) => yaku.push((Yaku::Qianggang, ONE)),
        Win::Zimo | Win::Tianhu(_) | Win::Rong(_) => {}
    }
    yaku
}

fn count<'a>(pai: impl Iterator<Item = &'a Pai>) -> Option<Fanshu> {
    sum_fanshu(pai.map(|_| ONE))
}

fn count_baopai(pai: &[Pai], indicators: &[Pai]) -> Option<Fanshu> {
    count(
        indicators
            .iter()
            .map(|i| PaiKind::zhenbaopai(i.kind()))
            .flat_map(|baopai| pai.iter().filter(move |t| t.kind() == baopai)),
    )
}

pub(super) fn post_hupai(pai: &[Pai], param: &HuleParam) -> FanshuList {
    let counts = [
        (Yaku::Baopai, count_baopai(pai, &param.baopai)),
        (Yaku::Hongpai, count(pai.iter().filter(|t| t.is_hongpai()))),
        (
            Yaku::Fubaopai,
            param
                .lizhi
                .as_ref()
                .and_then(|r| count_baopai(pai, &r.fubaopai)),
        ),
    ];
    counts
        .into_iter()
        .filter_map(|(yaku, n)| Some((yaku, n?)))
        .collect()
}

fn is_green(kind: PaiKind) -> bool {
    match kind {
        PaiKind::Shupai(Suit::Sou, rank) => matches!(rank.get(), 2 | 3 | 4 | 6 | 8),
        PaiKind::Shupai(..) => false,
        PaiKind::Zipai(zipai) => zipai == Zipai::Green,
    }
}

pub(super) struct PaiSet {
    suits: BTreeSet<Suit>,
    zipai: bool,
    all_yaojiu: bool,
    all_simple: bool,
    all_green: bool,
}

impl PaiSet {
    pub(super) fn new(pai: &[Pai]) -> PaiSet {
        let mut set = PaiSet {
            suits: BTreeSet::new(),
            zipai: false,
            all_yaojiu: true,
            all_simple: true,
            all_green: true,
        };
        for kind in pai.iter().map(|t| t.kind()) {
            match kind {
                PaiKind::Shupai(suit, _) => {
                    set.suits.insert(suit);
                }
                PaiKind::Zipai(_) => set.zipai = true,
            }
            let yaojiu = kind.is_yaojiu();
            set.all_yaojiu &= yaojiu;
            set.all_simple &= !yaojiu;
            set.all_green &= is_green(kind);
        }
        set
    }

    fn n_suit(&self) -> usize {
        self.suits.len()
    }

    fn hunyise(&self) -> bool {
        self.zipai && self.n_suit() == 1
    }

    fn qingyise(&self) -> bool {
        !self.zipai && self.n_suit() == 1
    }

    fn hunlaotou(&self) -> bool {
        self.zipai && self.all_yaojiu
    }

    pub(super) fn ziyise(&self) -> bool {
        self.n_suit() == 0
    }

    pub(super) fn lvyise(&self) -> bool {
        self.all_green
    }

    pub(super) fn qinglaotou(&self) -> bool {
        !self.zipai && self.all_yaojiu
    }
}

fn shunzi(mianzi: &[Mianzi]) -> impl Iterator<Item = (Suit, Rank)> + '_ {
    mianzi.iter().filter_map(|g| match g.shape {
        Shape::Shunzi(suit, low) => Some((suit, low)),
        _ => None,
    })
}

pub(super) fn kezi(mianzi: &[Mianzi]) -> impl Iterator<Item = PaiKind> + '_ {
    mianzi.iter().filter_map(|g| g.shape.kezi())
}

fn has_kezi(mianzi: &[Mianzi], zipai: Zipai) -> bool {
    kezi(mianzi).any(|k| k == PaiKind::Zipai(zipai))
}

fn has_shunzi(mianzi: &[Mianzi], suit: Suit, low: Rank) -> bool {
    shunzi(mianzi).any(|(s, r)| s == suit && r == low)
}

fn has_shupai_kezi(mianzi: &[Mianzi], suit: Suit, rank: Rank) -> bool {
    kezi(mianzi).any(|k| k == PaiKind::Shupai(suit, rank))
}

pub(super) fn n_gangzi(mianzi: &[Mianzi]) -> usize {
    mianzi
        .iter()
        .filter(|g| matches!(g.shape, Shape::Gangzi(_)))
        .count()
}

fn when(holds: bool, yaku: Yaku, fanshu: Fanshu) -> Option<(Yaku, Fanshu)> {
    holds.then_some((yaku, fanshu))
}

fn beikou(mianzi: &[Mianzi]) -> usize {
    let mut runs: Vec<(Suit, Rank)> = shunzi(mianzi).collect();
    runs.sort();
    runs.chunk_by(|a, b| a == b)
        .map(|same| same.len() / 2)
        .sum()
}

fn fanpai(mianzi: &[Mianzi], param: &HuleParam) -> FanshuList {
    [
        FanpaiKind::Zhuangfeng(param.zhuangfeng),
        FanpaiKind::Menfeng(param.menfeng),
        FanpaiKind::Sanyuanpai(Sanyuanpai::White),
        FanpaiKind::Sanyuanpai(Sanyuanpai::Green),
        FanpaiKind::Sanyuanpai(Sanyuanpai::Red),
    ]
    .into_iter()
    .filter(|kind| {
        has_kezi(
            mianzi,
            match kind {
                FanpaiKind::Zhuangfeng(w) | FanpaiKind::Menfeng(w) => w.zipai(),
                FanpaiKind::Sanyuanpai(d) => d.zipai(),
            },
        )
    })
    .map(|kind| (Yaku::Fanpai(kind), ONE))
    .collect()
}

pub(super) fn yiban_hupai(
    mianzi: &[Mianzi],
    hudi: Hudi,
    pai: &PaiSet,
    completion: Completion,
    param: &HuleParam,
) -> FanshuList {
    let menqian = hudi.menqian;
    let by_menqian = |closed, open| if menqian { closed } else { open };
    let n_shunzi = shunzi(mianzi).count();
    let n_zipai = mianzi.iter().filter(|g| g.shape.zipai().is_some()).count();
    let all_yaojiu = mianzi.iter().all(|g| g.shape.has_yaojiu());
    let beikou = if menqian { beikou(mianzi) } else { 0 };
    let sanyuanpai_kezi = kezi(mianzi)
        .filter(|k| matches!(k, PaiKind::Zipai(h) if h.is_sanyuanpai()))
        .count();
    let sanyuanpai_jiangpai = mianzi
        .iter()
        .any(|g| matches!(g.shape, Shape::Jiangpai(PaiKind::Zipai(h)) if h.is_sanyuanpai()));

    let zimo = completion == Completion::Zimo;
    let mut yaku: FanshuList = when(menqian && zimo, Yaku::Menqianqing, ONE)
        .into_iter()
        .collect();
    yaku.extend(fanpai(mianzi, param));
    yaku.extend(
        [
            when(hudi.pinghu, Yaku::Pinghu, ONE),
            when(
                pai.all_simple && (param.rule.open_duanyao || menqian),
                Yaku::Duanyaojiu,
                ONE,
            ),
            when(beikou == 1, Yaku::Yibeikou, ONE),
            when(
                Rank::ALL
                    .iter()
                    .any(|&n| Suit::ALL.iter().all(|&s| has_shunzi(mianzi, s, n))),
                Yaku::Sansetongshun,
                by_menqian(TWO, ONE),
            ),
            when(
                Suit::ALL.iter().any(|&s| {
                    Rank::ALL
                        .iter()
                        .step_by(3)
                        .all(|&n| has_shunzi(mianzi, s, n))
                }),
                Yaku::Yiqitongguan,
                by_menqian(TWO, ONE),
            ),
            when(
                all_yaojiu && n_shunzi > 0 && n_zipai > 0,
                Yaku::Hunquandaiyaojiu,
                by_menqian(TWO, ONE),
            ),
            when(kezi(mianzi).count() == 4, Yaku::Duiduihu, TWO),
            when(
                mianzi.iter().filter(|g| g.is_ankezi(completion)).count() == 3,
                Yaku::Sananke,
                TWO,
            ),
            when(n_gangzi(mianzi) == 3, Yaku::Sangangzi, TWO),
            when(
                Rank::ALL
                    .iter()
                    .any(|&n| Suit::ALL.iter().all(|&s| has_shupai_kezi(mianzi, s, n))),
                Yaku::Sansetongke,
                TWO,
            ),
            when(pai.hunlaotou(), Yaku::Hunlaotou, TWO),
            when(
                sanyuanpai_kezi == 2 && sanyuanpai_jiangpai,
                Yaku::Xiaosanyuan,
                TWO,
            ),
            when(pai.hunyise(), Yaku::Hunyise, by_menqian(THREE, TWO)),
            when(
                all_yaojiu && n_shunzi > 0 && n_zipai == 0,
                Yaku::Chunquandaiyaojiu,
                by_menqian(THREE, TWO),
            ),
            when(beikou == 2, Yaku::Erbeikou, THREE),
            when(pai.qingyise(), Yaku::Qingyise, by_menqian(SIX, FIVE)),
        ]
        .into_iter()
        .flatten(),
    );
    yaku
}

pub(super) fn qidui_hupai(pai: &PaiSet, completion: Completion) -> FanshuList {
    [
        when(completion == Completion::Zimo, Yaku::Menqianqing, ONE),
        when(pai.all_simple, Yaku::Duanyaojiu, ONE),
        Some((Yaku::Qiduizi, TWO)),
        when(pai.hunlaotou(), Yaku::Hunlaotou, TWO),
        when(pai.hunyise(), Yaku::Hunyise, THREE),
        when(pai.qingyise(), Yaku::Qingyise, SIX),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::HanTable;
    use super::super::{Jicun, Rong, hule};
    use super::*;
    use crate::fulou::Relative;
    use crate::rule::Rule;
    use crate::seat::Wind;
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiView;
    use crate::yaku::Value;

    fn win(rong: Option<&str>) -> Win {
        match rong {
            None => Win::Zimo,
            Some(s) => Win::Rong(Rong {
                pai: Pai::parse(&s[..2]).unwrap(),
                from: match &s[2..] {
                    "+" => Relative::Next,
                    "=" => Relative::Across,
                    _ => Relative::Prev,
                },
            }),
        }
    }

    fn yaku_of(shoupai: &str, rong: Option<&str>) -> Option<Vec<(Yaku, Value)>> {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            vec![Pai::parse("z1").unwrap()],
            None,
            Jicun::default(),
        )
        .unwrap();
        let r = hule(&Shoupai::from_notation(shoupai).unwrap(), win(rong), &param).unwrap()?;
        Some(
            r.yaku
                .into_iter()
                .filter(|(y, _)| *y != Yaku::Baopai)
                .collect(),
        )
    }

    fn fanshu(list: &[(Yaku, u8)]) -> Option<Vec<(Yaku, Value)>> {
        Some(
            list.iter()
                .map(|&(y, n)| (y, Value::Fanshu(Fanshu::new(n.into()).unwrap())))
                .collect(),
        )
    }

    #[test]
    fn yiban_hand_yaku() {
        const WHITE: Yaku = Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White));
        const GREEN: Yaku = Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Green));
        let cases: &[(&str, Option<&str>, HanTable)] = &[
            ("m33455p111s33789", Some("m4="), &[(Yaku::Yibeikou, 1)]),
            ("m567p567s2256799", Some("s9="), &[(Yaku::Sansetongshun, 2)]),
            (
                "m567s2256799,p56-7",
                Some("s9="),
                &[(Yaku::Sansetongshun, 1)],
            ),
            ("m12456789s33789", Some("m3="), &[(Yaku::Yiqitongguan, 2)]),
            (
                "m12789s33789,m4-56",
                Some("m3="),
                &[(Yaku::Yiqitongguan, 1)],
            ),
            (
                "m123999p789z33s12",
                Some("s3="),
                &[(Yaku::Hunquandaiyaojiu, 2)],
            ),
            (
                "m123p789z33s12,m999+",
                Some("s3="),
                &[(Yaku::Hunquandaiyaojiu, 1)],
            ),
            ("m55888z333s22,p111=", Some("s2="), &[(Yaku::Duiduihu, 2)]),
            ("p99s111m555,p345-,s3333", None, &[(Yaku::Sananke, 2)]),
            (
                "p11m45,s2222+,m888=8,z4444",
                Some("m3="),
                &[(Yaku::Sangangzi, 2)],
            ),
            (
                "s12377m22,p222-,s222-",
                Some("m2="),
                &[(Yaku::Sansetongke, 2)],
            ),
            (
                "z11p11199,m111=,z333+",
                Some("p9="),
                &[(Yaku::Duiduihu, 2), (Yaku::Hunlaotou, 2)],
            ),
            (
                "z55577m567p22,z666-",
                Some("p2="),
                &[(WHITE, 1), (GREEN, 1), (Yaku::Xiaosanyuan, 2)],
            ),
            ("m111234789z1133", Some("z3="), &[(Yaku::Hunyise, 3)]),
            ("z11333p23478,p111+", Some("p9="), &[(Yaku::Hunyise, 2)]),
            (
                "m11s123p789s789m99",
                Some("m9="),
                &[(Yaku::Chunquandaiyaojiu, 3)],
            ),
            (
                "m11s123p789s78,m999=",
                Some("s9="),
                &[(Yaku::Chunquandaiyaojiu, 2)],
            ),
            ("m223344p667788s9", Some("s9="), &[(Yaku::Erbeikou, 3)]),
            ("m222233334444s9", Some("s9="), &[(Yaku::Erbeikou, 3)]),
            ("m1113456677778", Some("m9="), &[(Yaku::Qingyise, 6)]),
            ("p2344555,p12-3,p7-89", Some("p1="), &[(Yaku::Qingyise, 5)]),
        ];
        for &(shoupai, rong, expected) in cases {
            assert_eq!(yaku_of(shoupai, rong), fanshu(expected), "{shoupai}");
        }
    }

    #[test]
    fn qidui_yaku() {
        let cases: &[(&str, Option<&str>, HanTable)] = &[
            ("m115599p2233s8z22", Some("s8="), &[(Yaku::Qiduizi, 2)]),
            (
                "m2255p4488s33667",
                Some("s7="),
                &[(Yaku::Duanyaojiu, 1), (Yaku::Qiduizi, 2)],
            ),
            (
                "m1199p11s99z11335",
                Some("z5="),
                &[(Yaku::Qiduizi, 2), (Yaku::Hunlaotou, 2)],
            ),
            (
                "s11224488z22557",
                Some("z7="),
                &[(Yaku::Qiduizi, 2), (Yaku::Hunyise, 3)],
            ),
            (
                "s1122445577889",
                Some("s9="),
                &[(Yaku::Qiduizi, 2), (Yaku::Qingyise, 6)],
            ),
            (
                "m2255p88s1166z1155",
                None,
                &[(Yaku::Menqianqing, 1), (Yaku::Qiduizi, 2)],
            ),
        ];
        for &(shoupai, rong, expected) in cases {
            assert_eq!(yaku_of(shoupai, rong), fanshu(expected), "{shoupai}");
        }
    }

    #[test]
    fn half_flush_needs_one_suit_and_honors() {
        let set = |s: &str| {
            let pai: Vec<Pai> = Shoupai::from_notation(s).unwrap().concealed_tiles();
            PaiSet::new(&pai)
        };
        assert!(set("s11224488z22557z7").hunyise());
        assert!(!set("z11223344556677").hunyise());
        assert!(!set("s11224488p22557").hunyise());
        assert!(!set("s1122448855779").hunyise());
    }

    #[test]
    fn open_beikou_is_no_yaku() {
        assert_eq!(yaku_of("m33455p111s33,s78-9", Some("m4=")), None);
        assert_eq!(yaku_of("m223344p678s9,p678-", Some("s9=")), None);
    }
}
