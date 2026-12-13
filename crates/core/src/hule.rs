mod defen;
mod hudi;
mod mianzi;
mod param;

use std::fmt;
use std::num::NonZeroU8;

use crate::hand::Hand;
use crate::meld::Meld;
use crate::seat::Seats;
use crate::tile::{Honor, KIND_COUNT, Tile, TileKind};
use crate::yaku::{Dragon, FanpaiKind, LastTile, Value, Yaku};
use hudi::Hudi;
use mianzi::{Group, Shape};
pub use param::{Deposits, HuleParam, HuleParamError, Riichi, RiichiKind, Ron, Win};

const FULL_HAND: usize = 14;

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

const ONE: NonZeroU8 = NonZeroU8::MIN;
const TWO: NonZeroU8 = NonZeroU8::new(2).unwrap();
const HAN_BOUND: &str = "han fits in u8: at most 14 tiles and 5 dora and 5 ura dora indicators";

fn sum_han(han: impl Iterator<Item = u8>) -> u8 {
    han.fold(0, |total, n| total.checked_add(n).expect(HAN_BOUND))
}

type HanList = Vec<(Yaku, NonZeroU8)>;

fn situational_yaku(param: &HuleParam, win: Win) -> HanList {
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
        Win::Tsumo | Win::Ron(_) => {}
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

fn count<T>(items: impl Iterator<Item = T>) -> u8 {
    sum_han(items.map(|_| 1))
}

fn count_dora(tiles: &[Tile], indicators: &[Tile]) -> u8 {
    sum_han(
        indicators
            .iter()
            .map(|i| dora_of(*i))
            .map(|dora| count(tiles.iter().filter(|t| t.kind() == dora))),
    )
}

fn dora_yaku(tiles: &[Tile], param: &HuleParam) -> HanList {
    let counts = [
        (Yaku::Baopai, count_dora(tiles, &param.dora)),
        (Yaku::Hongpai, count(tiles.iter().filter(|t| t.is_red()))),
        (
            Yaku::Fubaopai,
            param
                .riichi
                .as_ref()
                .map_or(0, |r| count_dora(tiles, &r.ura_dora)),
        ),
    ];
    counts
        .into_iter()
        .filter_map(|(yaku, n)| Some((yaku, NonZeroU8::new(n)?)))
        .collect()
}

fn has_kezi(groups: &[Group], honor: Honor) -> bool {
    groups.iter().any(
        |g| matches!(g.shape, Shape::Kezi(k) | Shape::Gangzi(k) if k == TileKind::Honor(honor)),
    )
}

fn hand_yaku(groups: &[Group], hudi: Hudi, tsumo: bool, param: &HuleParam) -> HanList {
    let mut yaku = Vec::new();
    if hudi.menqian && tsumo {
        yaku.push((Yaku::Menqianqing, ONE));
    }
    let fanpai = [
        FanpaiKind::RoundWind(param.round_wind),
        FanpaiKind::SeatWind(param.seat_wind),
        FanpaiKind::Dragon(Dragon::White),
        FanpaiKind::Dragon(Dragon::Green),
        FanpaiKind::Dragon(Dragon::Red),
    ];
    for kind in fanpai {
        let honor = match kind {
            FanpaiKind::RoundWind(w) | FanpaiKind::SeatWind(w) => w.honor(),
            FanpaiKind::Dragon(d) => d.honor(),
        };
        if has_kezi(groups, honor) {
            yaku.push((Yaku::Fanpai(kind), ONE));
        }
    }
    if hudi.pinghu {
        yaku.push((Yaku::Pinghu, ONE));
    }
    if !groups.iter().any(|g| g.shape.has_yaojiu()) && (param.rule.open_tanyao || hudi.menqian) {
        yaku.push((Yaku::Duanyaojiu, ONE));
    }
    yaku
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
    let concealed: usize = counts.iter().map(|&n| usize::from(n)).sum();
    if hand.has_drawn() || concealed + 1 + hand.melds().len() * 3 != FULL_HAND {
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
    let situational = situational_yaku(param, win);
    let dora = dora_yaku(&tiles, param);

    let mut best: Option<HuleResult> = None;
    for groups in mianzi::hule_mianzi(&counts, hand.melds(), win_tile.kind()) {
        let hudi = hudi::get_hudi(
            &groups,
            ron.is_some(),
            param.round_wind,
            param.seat_wind,
            &param.rule,
        );
        let mut yaku = situational.clone();
        yaku.extend(hand_yaku(&groups, hudi, ron.is_none(), param));
        let Some(total) = NonZeroU8::new(sum_han(yaku.iter().map(|(_, n)| n.get()))) else {
            continue;
        };
        let total = total
            .checked_add(sum_han(dora.iter().map(|(_, n)| n.get())))
            .expect(HAN_BOUND);
        yaku.extend(dora.iter().copied());
        let base = defen::base_points(total.get(), hudi.fu, &param.rule);
        let defen = defen::get_defen(base, ron.map(|r| r.from), param.seat_wind, param.deposits);
        let result = HuleResult {
            yaku: yaku.into_iter().map(|(y, n)| (y, Value::Han(n))).collect(),
            fu: hudi.fu,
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
        assert_eq!(r.yaku, [(Yaku::Pinghu, han(1)), (Yaku::Duanyaojiu, han(1))]);
        assert_eq!((r.fu, r.value, r.score), (30, han(2), 2000));
        assert_eq!(r.payments, Seats::from([-2000, 2000, 0, 0]));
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
