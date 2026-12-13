use super::hudi::Hudi;
use super::mianzi::{Groups, Shape};
use super::param::{Completion, HuleParam, RiichiKind, Win};
use super::sum_han;
use crate::counts::SetCount;
use crate::tile::{Honor, Rank, Run, Suit, Tile, TileKind};
use crate::yaku::{Dragon, FanpaiKind, Han, LastTile, Yaku};

const ONE: Han = Han::new(1).unwrap();
const TWO: Han = Han::new(2).unwrap();
const THREE: Han = Han::new(3).unwrap();
const FIVE: Han = Han::new(5).unwrap();
const SIX: Han = Han::new(6).unwrap();

pub(super) type HanList = Vec<(Yaku, Han)>;

pub(super) fn situational_yaku(param: &HuleParam, win: Win) -> HanList {
    let mut yaku = Vec::new();
    if let Some(riichi) = &param.riichi {
        yaku.push(match riichi.kind {
            RiichiKind::Single => (Yaku::Lizhi, ONE),
            RiichiKind::Double => (Yaku::DoubleLizhi, TWO),
        });
        if riichi.ippatsu {
            yaku.push((Yaku::Yifa, ONE));
        }
    }
    match win {
        Win::Haitei => yaku.push((Yaku::Haidi(LastTile::Haitei), ONE)),
        Win::Houtei(_) => yaku.push((Yaku::Haidi(LastTile::Houtei), ONE)),
        Win::Rinshan => yaku.push((Yaku::Lingshang, ONE)),
        Win::Chankan(_) => yaku.push((Yaku::Qianggang, ONE)),
        Win::Tsumo | Win::Heavenly(_) | Win::Ron(_) => {}
    }
    yaku
}

fn dora_of(indicator: Tile) -> TileKind {
    match indicator.kind() {
        TileKind::Number(suit, rank) => TileKind::Number(suit, rank.next_wrapping()),
        TileKind::Honor(honor) => TileKind::Honor(match honor {
            Honor::East => Honor::South,
            Honor::South => Honor::West,
            Honor::West => Honor::North,
            Honor::North => Honor::East,
            Honor::White => Honor::Green,
            Honor::Green => Honor::Red,
            Honor::Red => Honor::White,
        }),
    }
}

fn count<'a>(tiles: impl Iterator<Item = &'a Tile>) -> Option<Han> {
    sum_han(tiles.map(|_| ONE))
}

fn count_dora(tiles: &[Tile], indicators: &[Tile]) -> Option<Han> {
    count(
        indicators
            .iter()
            .map(|i| dora_of(*i))
            .flat_map(|dora| tiles.iter().filter(move |t| t.kind() == dora)),
    )
}

pub(super) fn dora_yaku(tiles: &[Tile], param: &HuleParam) -> HanList {
    let counts = [
        (Yaku::Baopai, count_dora(tiles, &param.dora)),
        (Yaku::Hongpai, count(tiles.iter().filter(|t| t.is_red()))),
        (
            Yaku::Fubaopai,
            param
                .riichi
                .as_ref()
                .and_then(|r| count_dora(tiles, &r.ura_dora)),
        ),
    ];
    counts
        .into_iter()
        .filter_map(|(yaku, n)| Some((yaku, n?)))
        .collect()
}

fn is_green(kind: TileKind) -> bool {
    match kind {
        TileKind::Number(Suit::Sou, rank) => matches!(
            rank,
            Rank::TWO | Rank::THREE | Rank::FOUR | Rank::SIX | Rank::EIGHT
        ),
        TileKind::Number(..) => false,
        TileKind::Honor(honor) => honor == Honor::Green,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Suits {
    None,
    Single(Suit),
    Mixed,
}

impl Suits {
    fn with(self, suit: Suit) -> Suits {
        match self {
            Suits::None => Suits::Single(suit),
            Suits::Single(s) if s == suit => self,
            Suits::Single(_) | Suits::Mixed => Suits::Mixed,
        }
    }
}

pub(super) struct TileSet {
    suits: Suits,
    honors: bool,
    all_yaojiu: bool,
    all_simple: bool,
    all_green: bool,
}

impl TileSet {
    pub(super) fn new(tiles: &[Tile]) -> TileSet {
        let mut set = TileSet {
            suits: Suits::None,
            honors: false,
            all_yaojiu: true,
            all_simple: true,
            all_green: true,
        };
        for kind in tiles.iter().map(|t| t.kind()) {
            match kind {
                TileKind::Number(suit, _) => set.suits = set.suits.with(suit),
                TileKind::Honor(_) => set.honors = true,
            }
            let yaojiu = kind.is_yaojiu();
            set.all_yaojiu &= yaojiu;
            set.all_simple &= !yaojiu;
            set.all_green &= is_green(kind);
        }
        set
    }

    fn hunyise(&self) -> bool {
        self.honors && matches!(self.suits, Suits::Single(_))
    }

    fn qingyise(&self) -> bool {
        !self.honors && matches!(self.suits, Suits::Single(_))
    }

    fn hunlaotou(&self) -> bool {
        self.honors && self.all_yaojiu
    }

    pub(super) fn ziyise(&self) -> bool {
        self.suits == Suits::None
    }

    pub(super) fn lvyise(&self) -> bool {
        self.all_green
    }

    pub(super) fn qinglaotou(&self) -> bool {
        !self.honors && self.all_yaojiu
    }
}

fn shunzi(groups: &Groups) -> impl Iterator<Item = (Suit, Run)> + '_ {
    groups.iter().filter_map(|g| g.shape.shunzi())
}

pub(super) fn kezi(groups: &Groups) -> impl Iterator<Item = TileKind> + '_ {
    groups.iter().filter_map(|g| g.shape.kezi())
}

fn has_kezi(groups: &Groups, honor: Honor) -> bool {
    kezi(groups).any(|k| k == TileKind::Honor(honor))
}

fn has_shunzi(groups: &Groups, suit: Suit, run: Run) -> bool {
    shunzi(groups).any(|shunzi| shunzi == (suit, run))
}

fn has_number_kezi(groups: &Groups, suit: Suit, rank: Rank) -> bool {
    kezi(groups).any(|k| k == TileKind::Number(suit, rank))
}

pub(super) fn gangzi(groups: &Groups) -> SetCount {
    groups.count_sets(|g| matches!(g.shape, Shape::Gangzi(_)))
}

pub(super) fn concealed_kezi(groups: &Groups, completion: Completion) -> SetCount {
    groups.count_sets(|g| g.is_concealed_kezi(completion))
}

fn when(holds: bool, yaku: Yaku, han: Han) -> Option<(Yaku, Han)> {
    holds.then_some((yaku, han))
}

fn beikou(groups: &Groups) -> SetCount {
    let runs = groups.sets().map(|set| set.shape.shunzi());
    let positions: [_; 4] = std::array::from_fn(|i| i);
    SetCount::of(&positions, |&i| {
        let Some(run) = runs[i] else {
            return false;
        };
        let earlier = runs[..i].iter().filter(|&&r| r == Some(run)).count();
        matches!(earlier, 1 | 3)
    })
}

fn fanpai(groups: &Groups, param: &HuleParam) -> HanList {
    [
        FanpaiKind::RoundWind(param.round_wind),
        FanpaiKind::SeatWind(param.seat_wind),
        FanpaiKind::Dragon(Dragon::White),
        FanpaiKind::Dragon(Dragon::Green),
        FanpaiKind::Dragon(Dragon::Red),
    ]
    .into_iter()
    .filter(|kind| {
        has_kezi(
            groups,
            match kind {
                FanpaiKind::RoundWind(w) | FanpaiKind::SeatWind(w) => w.honor(),
                FanpaiKind::Dragon(d) => d.honor(),
            },
        )
    })
    .map(|kind| (Yaku::Fanpai(kind), ONE))
    .collect()
}

pub(super) fn regular_yaku(
    groups: &Groups,
    hudi: Hudi,
    tiles: &TileSet,
    completion: Completion,
    param: &HuleParam,
) -> HanList {
    let menqian = hudi.menqian;
    let by_menqian = |closed, open| if menqian { closed } else { open };
    let any_shunzi = shunzi(groups).next().is_some();
    let has_zipai = groups.iter().any(|g| g.shape.honor().is_some());
    let all_yaojiu = groups.iter().all(|g| g.shape.has_yaojiu());
    let beikou = if menqian {
        beikou(groups)
    } else {
        SetCount::ZERO
    };
    let dragon_kezi =
        groups.count_sets(|g| matches!(g.shape.kezi(), Some(TileKind::Honor(h)) if h.is_dragon()));
    let dragon_pair = groups
        .iter()
        .any(|g| matches!(g.shape, Shape::Pair(TileKind::Honor(h)) if h.is_dragon()));

    let tsumo = completion == Completion::Tsumo;
    let mut yaku: HanList = when(menqian && tsumo, Yaku::Menqianqing, ONE)
        .into_iter()
        .collect();
    yaku.extend(fanpai(groups, param));
    yaku.extend(
        [
            when(hudi.pinghu, Yaku::Pinghu, ONE),
            when(
                tiles.all_simple && (param.rule.open_tanyao || menqian),
                Yaku::Duanyaojiu,
                ONE,
            ),
            when(beikou == SetCount::ONE, Yaku::Yibeikou, ONE),
            when(
                Run::ALL
                    .iter()
                    .any(|&run| Suit::ALL.iter().all(|&s| has_shunzi(groups, s, run))),
                Yaku::Sansetongshun,
                by_menqian(TWO, ONE),
            ),
            when(
                Suit::ALL
                    .iter()
                    .any(|&s| Run::STRAIGHT.iter().all(|&run| has_shunzi(groups, s, run))),
                Yaku::Yiqitongguan,
                by_menqian(TWO, ONE),
            ),
            when(
                all_yaojiu && any_shunzi && has_zipai,
                Yaku::Hunquandaiyaojiu,
                by_menqian(TWO, ONE),
            ),
            when(
                groups.count_sets(|g| g.shape.kezi().is_some()) == SetCount::FOUR,
                Yaku::Duiduihu,
                TWO,
            ),
            when(
                concealed_kezi(groups, completion) == SetCount::THREE,
                Yaku::Sananke,
                TWO,
            ),
            when(gangzi(groups) == SetCount::THREE, Yaku::Sangangzi, TWO),
            when(
                Rank::ALL
                    .iter()
                    .any(|&r| Suit::ALL.iter().all(|&s| has_number_kezi(groups, s, r))),
                Yaku::Sansetongke,
                TWO,
            ),
            when(tiles.hunlaotou(), Yaku::Hunlaotou, TWO),
            when(
                dragon_kezi == SetCount::TWO && dragon_pair,
                Yaku::Xiaosanyuan,
                TWO,
            ),
            when(tiles.hunyise(), Yaku::Hunyise, by_menqian(THREE, TWO)),
            when(
                all_yaojiu && any_shunzi && !has_zipai,
                Yaku::Chunquandaiyaojiu,
                by_menqian(THREE, TWO),
            ),
            when(beikou == SetCount::TWO, Yaku::Erbeikou, THREE),
            when(tiles.qingyise(), Yaku::Qingyise, by_menqian(SIX, FIVE)),
        ]
        .into_iter()
        .flatten(),
    );
    yaku
}

pub(super) fn seven_pairs_yaku(tiles: &TileSet, completion: Completion) -> HanList {
    [
        when(completion == Completion::Tsumo, Yaku::Menqianqing, ONE),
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
    use super::super::{Deposits, Ron, hule};
    use super::*;
    use crate::hand::Hand;
    use crate::meld::Relative;
    use crate::rule::Rule;
    use crate::seat::Wind;
    use crate::yaku::Value;

    fn win(ron: Option<&str>) -> Win {
        match ron {
            None => Win::Tsumo,
            Some(s) => Win::Ron(Ron {
                tile: Tile::parse(&s[..2]).unwrap(),
                from: match &s[2..] {
                    "+" => Relative::Next,
                    "=" => Relative::Across,
                    _ => Relative::Prev,
                },
            }),
        }
    }

    fn yaku_of(hand: &str, ron: Option<&str>) -> Option<Vec<(Yaku, Value)>> {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            vec![Tile::parse("z1").unwrap()],
            None,
            Deposits::default(),
        )
        .unwrap();
        let r = hule(&Hand::from_notation(hand).unwrap(), win(ron), &param).unwrap()?;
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
                .map(|&(y, n)| (y, Value::Han(Han::new(n.into()).unwrap())))
                .collect(),
        )
    }

    #[test]
    fn regular_hand_yaku() {
        const WHITE: Yaku = Yaku::Fanpai(FanpaiKind::Dragon(Dragon::White));
        const GREEN: Yaku = Yaku::Fanpai(FanpaiKind::Dragon(Dragon::Green));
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
        for &(hand, ron, expected) in cases {
            assert_eq!(yaku_of(hand, ron), han(expected), "{hand}");
        }
    }

    #[test]
    fn seven_pairs_yaku() {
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
        for &(hand, ron, expected) in cases {
            assert_eq!(yaku_of(hand, ron), han(expected), "{hand}");
        }
    }

    #[test]
    fn half_flush_needs_one_suit_and_honors() {
        let set = |s: &str| {
            let tiles: Vec<Tile> = Hand::from_notation(s).unwrap().concealed_tiles();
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
