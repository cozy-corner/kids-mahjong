use std::collections::BTreeSet;

use super::hudi::Hudi;
use super::mianzi::{Group, Shape};
use super::param::{Completion, HuleParam, LizhiKind, Win};
use super::sum_fanshu;
use crate::tile::{Rank, Suit, Tile, TileKind, Zipai};
use crate::yaku::{FanpaiKind, Fanshu, LastTile, Sanyuanpai, Yaku};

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
        Win::Haitei => yaku.push((Yaku::Haidi(LastTile::Haitei), ONE)),
        Win::Houtei(_) => yaku.push((Yaku::Haidi(LastTile::Houtei), ONE)),
        Win::Lingshang => yaku.push((Yaku::Lingshang, ONE)),
        Win::Qianggang(_) => yaku.push((Yaku::Qianggang, ONE)),
        Win::Zimo | Win::Heavenly(_) | Win::Rong(_) => {}
    }
    yaku
}

fn count<'a>(tiles: impl Iterator<Item = &'a Tile>) -> Option<Fanshu> {
    sum_fanshu(tiles.map(|_| ONE))
}

fn count_baopai(tiles: &[Tile], indicators: &[Tile]) -> Option<Fanshu> {
    count(
        indicators
            .iter()
            .map(|i| TileKind::zhenbaopai(i.kind()))
            .flat_map(|dora| tiles.iter().filter(move |t| t.kind() == dora)),
    )
}

pub(super) fn post_hupai(tiles: &[Tile], param: &HuleParam) -> FanshuList {
    let counts = [
        (Yaku::Baopai, count_baopai(tiles, &param.baopai)),
        (
            Yaku::Hongpai,
            count(tiles.iter().filter(|t| t.is_hongpai())),
        ),
        (
            Yaku::Fubaopai,
            param
                .lizhi
                .as_ref()
                .and_then(|r| count_baopai(tiles, &r.fubaopai)),
        ),
    ];
    counts
        .into_iter()
        .filter_map(|(yaku, n)| Some((yaku, n?)))
        .collect()
}

fn is_green(kind: TileKind) -> bool {
    match kind {
        TileKind::Shupai(Suit::Sou, rank) => matches!(rank.get(), 2 | 3 | 4 | 6 | 8),
        TileKind::Shupai(..) => false,
        TileKind::Zipai(honor) => honor == Zipai::Green,
    }
}

pub(super) struct TileSet {
    suits: BTreeSet<Suit>,
    zipai: bool,
    all_yaojiu: bool,
    all_simple: bool,
    all_green: bool,
}

impl TileSet {
    pub(super) fn new(tiles: &[Tile]) -> TileSet {
        let mut set = TileSet {
            suits: BTreeSet::new(),
            zipai: false,
            all_yaojiu: true,
            all_simple: true,
            all_green: true,
        };
        for kind in tiles.iter().map(|t| t.kind()) {
            match kind {
                TileKind::Shupai(suit, _) => {
                    set.suits.insert(suit);
                }
                TileKind::Zipai(_) => set.zipai = true,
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

fn shunzi(groups: &[Group]) -> impl Iterator<Item = (Suit, Rank)> + '_ {
    groups.iter().filter_map(|g| match g.shape {
        Shape::Shunzi(suit, low) => Some((suit, low)),
        _ => None,
    })
}

pub(super) fn kezi(groups: &[Group]) -> impl Iterator<Item = TileKind> + '_ {
    groups.iter().filter_map(|g| g.shape.kezi())
}

fn has_kezi(groups: &[Group], honor: Zipai) -> bool {
    kezi(groups).any(|k| k == TileKind::Zipai(honor))
}

fn has_shunzi(groups: &[Group], suit: Suit, low: Rank) -> bool {
    shunzi(groups).any(|(s, r)| s == suit && r == low)
}

fn has_shupai_kezi(groups: &[Group], suit: Suit, rank: Rank) -> bool {
    kezi(groups).any(|k| k == TileKind::Shupai(suit, rank))
}

pub(super) fn n_gangzi(groups: &[Group]) -> usize {
    groups
        .iter()
        .filter(|g| matches!(g.shape, Shape::Gangzi(_)))
        .count()
}

fn when(holds: bool, yaku: Yaku, han: Fanshu) -> Option<(Yaku, Fanshu)> {
    holds.then_some((yaku, han))
}

fn beikou(groups: &[Group]) -> usize {
    let mut runs: Vec<(Suit, Rank)> = shunzi(groups).collect();
    runs.sort();
    runs.chunk_by(|a, b| a == b)
        .map(|same| same.len() / 2)
        .sum()
}

fn fanpai(groups: &[Group], param: &HuleParam) -> FanshuList {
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
            groups,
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
    groups: &[Group],
    hudi: Hudi,
    tiles: &TileSet,
    completion: Completion,
    param: &HuleParam,
) -> FanshuList {
    let menqian = hudi.menqian;
    let by_menqian = |closed, open| if menqian { closed } else { open };
    let n_shunzi = shunzi(groups).count();
    let n_zipai = groups.iter().filter(|g| g.shape.zipai().is_some()).count();
    let all_yaojiu = groups.iter().all(|g| g.shape.has_yaojiu());
    let beikou = if menqian { beikou(groups) } else { 0 };
    let dragon_kezi = kezi(groups)
        .filter(|k| matches!(k, TileKind::Zipai(h) if h.is_sanyuanpai()))
        .count();
    let dragon_pair = groups
        .iter()
        .any(|g| matches!(g.shape, Shape::Jiangpai(TileKind::Zipai(h)) if h.is_sanyuanpai()));

    let tsumo = completion == Completion::Zimo;
    let mut yaku: FanshuList = when(menqian && tsumo, Yaku::Menqianqing, ONE)
        .into_iter()
        .collect();
    yaku.extend(fanpai(groups, param));
    yaku.extend(
        [
            when(hudi.pinghu, Yaku::Pinghu, ONE),
            when(
                tiles.all_simple && (param.rule.open_duanyao || menqian),
                Yaku::Duanyaojiu,
                ONE,
            ),
            when(beikou == 1, Yaku::Yibeikou, ONE),
            when(
                Rank::ALL
                    .iter()
                    .any(|&n| Suit::ALL.iter().all(|&s| has_shunzi(groups, s, n))),
                Yaku::Sansetongshun,
                by_menqian(TWO, ONE),
            ),
            when(
                Suit::ALL.iter().any(|&s| {
                    Rank::ALL
                        .iter()
                        .step_by(3)
                        .all(|&n| has_shunzi(groups, s, n))
                }),
                Yaku::Yiqitongguan,
                by_menqian(TWO, ONE),
            ),
            when(
                all_yaojiu && n_shunzi > 0 && n_zipai > 0,
                Yaku::Hunquandaiyaojiu,
                by_menqian(TWO, ONE),
            ),
            when(kezi(groups).count() == 4, Yaku::Duiduihu, TWO),
            when(
                groups.iter().filter(|g| g.is_ankezi(completion)).count() == 3,
                Yaku::Sananke,
                TWO,
            ),
            when(n_gangzi(groups) == 3, Yaku::Sangangzi, TWO),
            when(
                Rank::ALL
                    .iter()
                    .any(|&n| Suit::ALL.iter().all(|&s| has_shupai_kezi(groups, s, n))),
                Yaku::Sansetongke,
                TWO,
            ),
            when(tiles.hunlaotou(), Yaku::Hunlaotou, TWO),
            when(dragon_kezi == 2 && dragon_pair, Yaku::Xiaosanyuan, TWO),
            when(tiles.hunyise(), Yaku::Hunyise, by_menqian(THREE, TWO)),
            when(
                all_yaojiu && n_shunzi > 0 && n_zipai == 0,
                Yaku::Chunquandaiyaojiu,
                by_menqian(THREE, TWO),
            ),
            when(beikou == 2, Yaku::Erbeikou, THREE),
            when(tiles.qingyise(), Yaku::Qingyise, by_menqian(SIX, FIVE)),
        ]
        .into_iter()
        .flatten(),
    );
    yaku
}

pub(super) fn qidui_hupai(tiles: &TileSet, completion: Completion) -> FanshuList {
    [
        when(completion == Completion::Zimo, Yaku::Menqianqing, ONE),
        when(tiles.all_simple, Yaku::Duanyaojiu, ONE),
        Some((Yaku::Qiduizi, TWO)),
        when(tiles.hunlaotou(), Yaku::Hunlaotou, TWO),
        when(tiles.hunyise(), Yaku::Hunyise, THREE),
        when(tiles.qingyise(), Yaku::Qingyise, SIX),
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

    fn win(ron: Option<&str>) -> Win {
        match ron {
            None => Win::Zimo,
            Some(s) => Win::Rong(Rong {
                tile: Tile::parse(&s[..2]).unwrap(),
                from: match &s[2..] {
                    "+" => Relative::Next,
                    "=" => Relative::Across,
                    _ => Relative::Prev,
                },
            }),
        }
    }

    fn yaku_of(shoupai: &str, ron: Option<&str>) -> Option<Vec<(Yaku, Value)>> {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            vec![Tile::parse("z1").unwrap()],
            None,
            Jicun::default(),
        )
        .unwrap();
        let r = hule(&Shoupai::from_notation(shoupai).unwrap(), win(ron), &param).unwrap()?;
        Some(
            r.yaku
                .into_iter()
                .filter(|(y, _)| *y != Yaku::Baopai)
                .collect(),
        )
    }

    fn han(list: &[(Yaku, u8)]) -> Option<Vec<(Yaku, Value)>> {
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
        for &(shoupai, ron, expected) in cases {
            assert_eq!(yaku_of(shoupai, ron), han(expected), "{shoupai}");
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
        for &(shoupai, ron, expected) in cases {
            assert_eq!(yaku_of(shoupai, ron), han(expected), "{shoupai}");
        }
    }

    #[test]
    fn half_flush_needs_one_suit_and_honors() {
        let set = |s: &str| {
            let tiles: Vec<Tile> = Shoupai::from_notation(s).unwrap().concealed_tiles();
            TileSet::new(&tiles)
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
