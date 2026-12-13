mod defen;
mod hudi;
mod hupai;
mod mianzi;
mod param;

use std::fmt;
use std::num::NonZeroU8;

use crate::hand::Hand;
use crate::meld::Meld;
use crate::seat::Seats;
use crate::tile::{KIND_COUNT, Tile};
use crate::yaku::{Value, Yaku};
use mianzi::Reading;
pub use param::{Deposits, HuleParam, HuleParamError, Riichi, RiichiKind, Ron, Win};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleError {
    TileCount,
    FifthTile,
    RiichiMismatch,
    RinshanWithoutKan,
    IppatsuOnRinshan,
}

impl fmt::Display for HuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HuleError::TileCount => "tile count does not fit the win",
            HuleError::FifthTile => "fifth copy of a tile",
            HuleError::RiichiMismatch => "riichi differs between hand and parameters",
            HuleError::RinshanWithoutKan => "rinshan win without a kan",
            HuleError::IppatsuOnRinshan => "ippatsu on a rinshan win",
        })
    }
}

impl std::error::Error for HuleError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuleResult {
    pub yaku: Vec<(Yaku, Value)>,
    pub fu: u8,
    pub value: Value,
    pub score: i32,
    pub payments: Seats<i32>,
}

impl HuleResult {
    fn outranks(&self, other: &HuleResult) -> bool {
        match (self.score.cmp(&other.score), self.value, other.value) {
            (std::cmp::Ordering::Greater, _, _) => true,
            (std::cmp::Ordering::Less, _, _) => false,
            (_, Value::Yakuman(_), _) => true,
            (_, Value::Han(a), Value::Han(b)) => a > b || a == b && self.fu > other.fu,
            (_, Value::Han(_), Value::Yakuman(_)) => false,
        }
    }
}

const HAN_BOUND: &str = "han fits in u8: at most 14 tiles and 5 dora and 5 ura dora indicators";

fn sum_han(han: impl Iterator<Item = u8>) -> u8 {
    han.fold(0, |total, n| total.checked_add(n).expect(HAN_BOUND))
}

fn is_kan(meld: &Meld) -> bool {
    matches!(meld, Meld::Daiminkan(_) | Meld::Kakan(_) | Meld::Ankan(_))
}

fn check_situation(hand: &Hand, win: Win, param: &HuleParam) -> Result<(), HuleError> {
    if param.riichi.is_some() != hand.is_riichi() {
        return Err(HuleError::RiichiMismatch);
    }
    if param.riichi.as_ref().is_some_and(|r| r.ippatsu) && win == Win::Rinshan {
        return Err(HuleError::IppatsuOnRinshan);
    }
    if win == Win::Rinshan && !hand.melds().iter().any(is_kan) {
        return Err(HuleError::RinshanWithoutKan);
    }
    Ok(())
}

fn winning_counts(hand: &Hand, win: Win) -> Result<([u8; KIND_COUNT], Tile), HuleError> {
    let mut counts = *hand.kind_counts();
    let Some(Ron { tile, .. }) = win.ron() else {
        let drawn = hand.drawn_tile().ok_or(HuleError::TileCount)?;
        return Ok((counts, drawn));
    };
    if !hand.awaits_tile() {
        return Err(HuleError::TileCount);
    }
    let kind = tile.kind();
    let in_melds = hand
        .melds()
        .iter()
        .flat_map(|m| m.tiles())
        .filter(|t| t.kind() == kind)
        .count();
    if usize::from(counts[kind.index()]) + in_melds >= 4 {
        return Err(HuleError::FifthTile);
    }
    counts[kind.index()] += 1;
    Ok((counts, tile))
}

pub fn hule(hand: &Hand, win: Win, param: &HuleParam) -> Result<Option<HuleResult>, HuleError> {
    check_situation(hand, win, param)?;
    let (counts, win_tile) = winning_counts(hand, win)?;
    let ron = win.ron();
    let mut tiles = hand.concealed_tiles();
    tiles.extend(hand.melds().iter().flat_map(|m| m.tiles()));
    tiles.extend(ron.map(|r| r.tile));
    let situational = hupai::situational_yaku(param, win);
    let dora = hupai::dora_yaku(&tiles, param);
    let tile_set = hupai::TileSet::new(&tiles);

    let mut best: Option<HuleResult> = None;
    for reading in mianzi::readings(&counts, hand.melds(), win_tile.kind()) {
        let (fu, hand_yaku) = match &reading {
            Reading::Regular(groups) => {
                let hudi = hudi::get_hudi(
                    groups,
                    ron.is_some(),
                    param.round_wind,
                    param.seat_wind,
                    &param.rule,
                );
                let yaku = hupai::regular_yaku(groups, hudi, &tile_set, ron.is_some(), param);
                (hudi.fu, yaku)
            }
            Reading::SevenPairs => (
                hudi::SEVEN_PAIRS_FU,
                hupai::seven_pairs_yaku(&tile_set, ron.is_some()),
            ),
        };
        let mut yaku = situational.clone();
        yaku.extend(hand_yaku);
        let Some(total) = NonZeroU8::new(sum_han(yaku.iter().map(|(_, n)| n.get()))) else {
            continue;
        };
        let total = total
            .checked_add(sum_han(dora.iter().map(|(_, n)| n.get())))
            .expect(HAN_BOUND);
        yaku.extend(dora.iter().copied());
        let base = defen::base_points(total.get(), fu, &param.rule);
        let defen = defen::get_defen(base, ron.map(|r| r.from), param.seat_wind, param.deposits);
        let result = HuleResult {
            yaku: yaku.into_iter().map(|(y, n)| (y, Value::Han(n))).collect(),
            fu,
            value: Value::Han(total),
            score: defen.score,
            payments: defen.payments,
        };
        if best.as_ref().is_none_or(|b| result.outranks(b)) {
            best = Some(result);
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meld::Relative;
    use crate::rule::Rule;
    use crate::seat::Wind;
    use crate::yaku::{FanpaiKind, LastTile};

    type HanTable = &'static [(Yaku, u8)];

    fn han(n: u8) -> Value {
        Value::Han(NonZeroU8::new(n).unwrap())
    }

    fn tiles(s: &[&str]) -> Vec<Tile> {
        s.iter().map(|t| Tile::parse(t).unwrap()).collect()
    }

    fn param_with(dora: &[&str], riichi: Option<Riichi>) -> HuleParam {
        HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            tiles(dora),
            riichi,
            Deposits::default(),
        )
        .unwrap()
    }

    fn param() -> HuleParam {
        param_with(&["z1"], None)
    }

    fn riichi(kind: RiichiKind, ippatsu: bool, ura: &[&str]) -> Option<Riichi> {
        Some(Riichi {
            kind,
            ippatsu,
            ura_dora: tiles(ura),
        })
    }

    fn ron(s: &str, from: Relative) -> Ron {
        Ron {
            tile: Tile::parse(s).unwrap(),
            from,
        }
    }

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn yaku_of(h: &str, win: Win, param: &HuleParam) -> Vec<(Yaku, Value)> {
        hule(&hand(h), win, param).unwrap().unwrap().yaku
    }

    #[test]
    fn winning_without_yaku_is_no_win() {
        let win = Win::Ron(ron("z3", Relative::Next));
        assert_eq!(hule(&hand("m123p456s789m11z33"), win, &param()), Ok(None));
        let p = param_with(&["z1"], riichi(RiichiKind::Single, false, &["p9"]));
        let r = hule(&hand("m123p456s789m11z33*"), win, &p)
            .unwrap()
            .unwrap();
        assert_eq!(r.yaku, [(Yaku::Lizhi, han(1))]);
        assert_eq!((r.fu, r.score), (40, 1300));
    }

    #[test]
    fn tile_count_must_fit_the_win() {
        let p = param();
        let ron_p5 = Win::Ron(ron("p5", Relative::Next));
        let cases = [
            ("m234p456s789m66z1", Win::Tsumo),
            ("m234p456s789m66p55p5", ron_p5),
            ("m234p456s789z1", ron_p5),
            ("m234p456m66p555,s7-89,", Win::Tsumo),
        ];
        for (h, win) in cases {
            assert_eq!(hule(&hand(h), win, &p), Err(HuleError::TileCount), "{h}");
        }
        assert_eq!(
            hule(&hand("m234s789z11p55556"), ron_p5, &p),
            Err(HuleError::FifthTile)
        );
    }

    #[test]
    fn meld_tiles_count_toward_the_fifth_tile() {
        let h = hand("m234s789z11p45,p555=");
        let p = param();
        assert_eq!(
            hule(&h, Win::Ron(ron("p5", Relative::Next)), &p),
            Err(HuleError::FifthTile)
        );
        assert!(hule(&h, Win::Ron(ron("p3", Relative::Next)), &p).is_ok());
    }

    #[test]
    fn open_tanyao_follows_the_rule() {
        let h = hand("m2366p345678,s2-34");
        let win = Win::Ron(ron("m4", Relative::Next));
        let r = hule(&h, win, &param()).unwrap().unwrap();
        assert_eq!(r.yaku, [(Yaku::Duanyaojiu, han(1))]);
        let closed_only = HuleParam {
            rule: Rule {
                open_tanyao: false,
                ..Rule::default()
            },
            ..param()
        };
        assert_eq!(hule(&h, win, &closed_only), Ok(None));
    }

    #[test]
    fn outranks_compares_score_then_value_then_fu() {
        let result = |score, value, fu| HuleResult {
            yaku: Vec::new(),
            fu,
            value,
            score,
            payments: Seats::default(),
        };
        let yakuman = Value::Yakuman(NonZeroU8::MIN);
        assert!(result(8000, han(2), 30).outranks(&result(7700, han(4), 30)));
        assert!(!result(7700, han(4), 30).outranks(&result(8000, han(2), 30)));
        assert!(result(8000, han(4), 30).outranks(&result(8000, han(3), 70)));
        assert!(result(8000, han(4), 40).outranks(&result(8000, han(4), 30)));
        assert!(!result(8000, han(4), 30).outranks(&result(8000, han(4), 30)));
        assert!(result(8000, yakuman, 30).outranks(&result(8000, han(4), 30)));
        assert!(!result(8000, han(4), 30).outranks(&result(8000, yakuman, 30)));
    }

    #[test]
    fn situation_must_fit_the_hand() {
        let ura = ["p9"];
        let single = param_with(&["z1"], riichi(RiichiKind::Single, false, &ura));
        let ippatsu = param_with(&["z1"], riichi(RiichiKind::Single, true, &ura));
        let m4 = Win::Ron(ron("m4", Relative::Next));
        let cases = [
            ("m23p456s789m11z333", m4, &single, HuleError::RiichiMismatch),
            (
                "m23p456s789m11z333*",
                m4,
                &param(),
                HuleError::RiichiMismatch,
            ),
            (
                "m234p456s789m66p55p5",
                Win::Rinshan,
                &param(),
                HuleError::RinshanWithoutKan,
            ),
            (
                "m234p456s78z11s9*,z3333",
                Win::Rinshan,
                &ippatsu,
                HuleError::IppatsuOnRinshan,
            ),
        ];
        for (h, win, p, err) in cases {
            assert_eq!(hule(&hand(h), win, p), Err(err), "{h}");
        }
    }

    #[test]
    fn win_situations_give_their_yaku() {
        let p = param();
        assert_eq!(
            yaku_of("m234p456s78z11s9,z3333", Win::Rinshan, &p),
            [(Yaku::Lingshang, han(1)), (Yaku::Menqianqing, han(1))]
        );
        let m4 = ron("m4", Relative::Next);
        assert_eq!(
            yaku_of("m23p456s789m11z333", Win::Chankan(m4), &p),
            [(Yaku::Qianggang, han(1))]
        );
        assert_eq!(
            yaku_of("m23p456s789m11z333", Win::Houtei(m4), &p),
            [(Yaku::Haidi(LastTile::Houtei), han(1))]
        );
        assert_eq!(
            hule(&hand("m23p456s789m11z333"), Win::Ron(m4), &p),
            Ok(None)
        );
    }

    #[test]
    fn highest_reading_wins() {
        let h = hand("m22233344p234s66");
        let r = hule(&h, Win::Ron(ron("m4", Relative::Prev)), &param())
            .unwrap()
            .unwrap();
        assert_eq!(
            r.yaku,
            [
                (Yaku::Pinghu, han(1)),
                (Yaku::Duanyaojiu, han(1)),
                (Yaku::Yibeikou, han(1))
            ]
        );
        assert_eq!((r.fu, r.value, r.score), (30, han(3), 3900));
        assert_eq!(r.payments, Seats::from([-3900, 3900, 0, 0]));
    }

    #[test]
    fn higher_reading_wins_among_yaku() {
        const RED: Yaku = Yaku::Fanpai(FanpaiKind::Dragon(crate::yaku::Dragon::Red));
        let cases: [(&str, &str, HanTable, u8, i32); 6] = [
            (
                "m223344p556677s8",
                "s8",
                &[(Yaku::Duanyaojiu, 1), (Yaku::Erbeikou, 3)],
                40,
                8000,
            ),
            (
                "m2234455p234s234",
                "m3",
                &[
                    (Yaku::Duanyaojiu, 1),
                    (Yaku::Yibeikou, 1),
                    (Yaku::Sansetongshun, 2),
                ],
                40,
                8000,
            ),
            (
                "m111222333p8999",
                "p7",
                &[(Yaku::Yibeikou, 1), (Yaku::Chunquandaiyaojiu, 3)],
                40,
                8000,
            ),
            ("m12334p567z11z777", "m2", &[(RED, 1)], 50, 1600),
            (
                "m111222333p7899",
                "p9",
                &[
                    (Yaku::Pinghu, 1),
                    (Yaku::Yibeikou, 1),
                    (Yaku::Chunquandaiyaojiu, 3),
                ],
                30,
                8000,
            ),
            (
                "s1112223335578",
                "s9",
                &[(Yaku::Sananke, 2), (Yaku::Qingyise, 6)],
                50,
                16000,
            ),
        ];
        for (h, tile, yaku, fu, score) in cases {
            let r = hule(&hand(h), Win::Ron(ron(tile, Relative::Across)), &param())
                .unwrap()
                .unwrap();
            let yaku: Vec<_> = yaku.iter().map(|&(y, n)| (y, han(n))).collect();
            assert_eq!(r.yaku, yaku, "{h}");
            assert_eq!((r.fu, r.score), (fu, score), "{h}");
            assert_eq!(r.payments, Seats::from([0, score, 0, -score]), "{h}");
        }
    }

    #[test]
    fn situational_and_dora_yaku() {
        let p = param_with(
            &["z4", "m4"],
            riichi(RiichiKind::Double, true, &["z7", "p1"]),
        );
        let r = hule(&hand("m055p456s789z111z5z5*"), Win::Haitei, &p)
            .unwrap()
            .unwrap();
        assert_eq!(
            r.yaku,
            [
                (Yaku::DoubleLizhi, han(2)),
                (Yaku::Yifa, han(1)),
                (Yaku::Haidi(LastTile::Haitei), han(1)),
                (Yaku::Menqianqing, han(1)),
                (Yaku::Fanpai(FanpaiKind::RoundWind(Wind::East)), han(1)),
                (Yaku::Baopai, han(6)),
                (Yaku::Hongpai, han(1)),
                (Yaku::Fubaopai, han(2)),
            ]
        );
        assert_eq!(r.value, han(15));
        assert_eq!(r.payments, Seats::from([-16000, 32000, -8000, -8000]));
    }
}
