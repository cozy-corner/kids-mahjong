mod defen;
mod hudi;
mod mianzi;

use crate::hand::Hand;
use crate::meld::Relative;
use crate::rule::Rule;
use crate::seat::{Seats, Wind};
use crate::tile::{Honor, KIND_COUNT, Rank, Tile, TileKind};
use crate::yaku::{Dragon, FanpaiKind, LastTile, Value, Yaku};
use hudi::Hudi;
use mianzi::{Group, Shape};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiichiKind {
    Single,
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Heavenly {
    Tenhou,
    Chiihou,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HuleParam {
    pub round_wind: Wind,
    pub seat_wind: Wind,
    pub riichi: Option<RiichiKind>,
    pub ippatsu: bool,
    pub chankan: bool,
    pub rinshan: bool,
    pub last_tile: Option<LastTile>,
    pub heavenly: Option<Heavenly>,
    pub dora: Vec<Tile>,
    pub ura_dora: Option<Vec<Tile>>,
    pub honba: u32,
    pub riichi_sticks: u32,
    pub rule: Rule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ron {
    pub tile: Tile,
    pub from: Relative,
}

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

fn han(n: usize) -> Value {
    Value::Han(u8::try_from(n).unwrap_or(u8::MAX))
}

fn situational_yaku(param: &HuleParam) -> Vec<(Yaku, Value)> {
    let mut yaku = Vec::new();
    match param.riichi {
        Some(RiichiKind::Single) => yaku.push((Yaku::Lizhi, Value::Han(1))),
        Some(RiichiKind::Double) => yaku.push((Yaku::DoubleLizhi, Value::Han(2))),
        None => {}
    }
    if param.ippatsu {
        yaku.push((Yaku::Yifa, Value::Han(1)));
    }
    if let Some(last) = param.last_tile {
        yaku.push((Yaku::Haidi(last), Value::Han(1)));
    }
    if param.rinshan {
        yaku.push((Yaku::Lingshang, Value::Han(1)));
    }
    if param.chankan {
        yaku.push((Yaku::Qianggang, Value::Han(1)));
    }
    yaku
}

fn dora_of(indicator: Tile) -> Option<TileKind> {
    Some(match indicator.kind() {
        TileKind::Number(suit, rank) => TileKind::Number(suit, Rank::new(rank.get() % 9 + 1)?),
        TileKind::Honor(honor) => TileKind::Honor(match honor {
            Honor::East => Honor::South,
            Honor::South => Honor::West,
            Honor::West => Honor::North,
            Honor::North => Honor::East,
            Honor::White => Honor::Green,
            Honor::Green => Honor::Red,
            Honor::Red => Honor::White,
        }),
    })
}

fn count_dora(tiles: &[Tile], indicators: &[Tile]) -> usize {
    indicators
        .iter()
        .filter_map(|i| dora_of(*i))
        .map(|dora| tiles.iter().filter(|t| t.kind() == dora).count())
        .sum()
}

fn dora_yaku(tiles: &[Tile], param: &HuleParam) -> Vec<(Yaku, Value)> {
    let counts = [
        (Yaku::Baopai, count_dora(tiles, &param.dora)),
        (Yaku::Hongpai, tiles.iter().filter(|t| t.is_red()).count()),
        (
            Yaku::Fubaopai,
            param
                .ura_dora
                .as_deref()
                .map_or(0, |ura| count_dora(tiles, ura)),
        ),
    ];
    counts
        .into_iter()
        .filter(|(_, n)| *n > 0)
        .map(|(yaku, n)| (yaku, han(n)))
        .collect()
}

fn has_kezi(groups: &[Group], honor: Honor) -> bool {
    groups.iter().any(
        |g| matches!(g.shape, Shape::Kezi(k) | Shape::Gangzi(k) if k == TileKind::Honor(honor)),
    )
}

fn hand_yaku(groups: &[Group], hudi: Hudi, tsumo: bool, param: &HuleParam) -> Vec<(Yaku, Value)> {
    let mut yaku = Vec::new();
    let one = Value::Han(1);
    if hudi.menqian && tsumo {
        yaku.push((Yaku::Menqianqing, one));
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
            yaku.push((Yaku::Fanpai(kind), one));
        }
    }
    if hudi.pinghu {
        yaku.push((Yaku::Pinghu, one));
    }
    if !groups.iter().any(|g| g.shape.has_yaojiu()) && (param.rule.open_tanyao || hudi.menqian) {
        yaku.push((Yaku::Duanyaojiu, one));
    }
    yaku
}

fn winning_counts(hand: &Hand, ron: Option<Ron>) -> Option<([u8; KIND_COUNT], Tile)> {
    let mut counts = *hand.kind_counts();
    match ron {
        None => Some((counts, hand.drawn_tile()?)),
        Some(_) if hand.has_drawn() => None,
        Some(Ron { tile, .. }) => {
            let kind = tile.kind();
            let in_melds = hand
                .melds()
                .iter()
                .flat_map(|m| m.tiles())
                .filter(|t| t.kind() == kind)
                .count();
            if usize::from(counts[kind.index()]) + in_melds >= 4 {
                return None;
            }
            counts[kind.index()] += 1;
            Some((counts, tile))
        }
    }
}

pub fn hule(hand: &Hand, ron: Option<Ron>, param: &HuleParam) -> Option<HuleResult> {
    let (counts, win) = winning_counts(hand, ron)?;
    let mut tiles = hand.concealed_tiles();
    tiles.extend(hand.melds().iter().flat_map(|m| m.tiles()));
    tiles.extend(ron.map(|r| r.tile));
    let situational = situational_yaku(param);
    let dora = dora_yaku(&tiles, param);

    let mut best: Option<HuleResult> = None;
    for groups in mianzi::hule_mianzi(&counts, hand.melds(), win.kind()) {
        let hudi = hudi::get_hudi(
            &groups,
            win.kind(),
            ron.is_some(),
            param.round_wind,
            param.seat_wind,
            &param.rule,
        );
        let mut yaku = situational.clone();
        yaku.extend(hand_yaku(&groups, hudi, ron.is_none(), param));
        if yaku.is_empty() {
            continue;
        }
        yaku.extend(dora.iter().copied());
        let total = yaku
            .iter()
            .map(|(_, v)| match v {
                Value::Han(n) => *n,
                Value::Yakuman(_) => 0,
            })
            .fold(0u8, u8::saturating_add);
        let base = defen::base_points(total, hudi.fu, &param.rule);
        let defen = defen::get_defen(
            base,
            ron.map(|r| r.from),
            param.seat_wind,
            param.honba,
            param.riichi_sticks,
        );
        let result = HuleResult {
            yaku,
            fu: hudi.fu,
            value: Value::Han(total),
            score: defen.score,
            payments: defen.payments,
        };
        if best.as_ref().is_none_or(|b| result.outranks(b)) {
            best = Some(result);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn param() -> HuleParam {
        HuleParam {
            round_wind: Wind::East,
            seat_wind: Wind::South,
            riichi: None,
            ippatsu: false,
            chankan: false,
            rinshan: false,
            last_tile: None,
            heavenly: None,
            dora: vec![Tile::parse("z1").unwrap()],
            ura_dora: None,
            honba: 0,
            riichi_sticks: 0,
            rule: Rule::default(),
        }
    }

    fn ron(s: &str, from: Relative) -> Option<Ron> {
        Some(Ron {
            tile: Tile::parse(s).unwrap(),
            from,
        })
    }

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    #[test]
    fn winning_without_yaku_is_no_win() {
        let h = hand("m123p456s789m11z33");
        assert_eq!(hule(&h, ron("z3", Relative::Next), &param()), None);
        let mut p = param();
        p.riichi = Some(RiichiKind::Single);
        let r = hule(&h, ron("z3", Relative::Next), &p).unwrap();
        assert_eq!(r.yaku, [(Yaku::Lizhi, Value::Han(1))]);
        assert_eq!((r.fu, r.score), (40, 1300));
    }

    #[test]
    fn tile_count_must_fit_the_win() {
        let p = param();
        assert_eq!(hule(&hand("m234p456s789m66z1"), None, &p), None);
        let full = hand("m234p456s789m66p55p5");
        assert_eq!(hule(&full, ron("p5", Relative::Next), &p), None);
        let fifth = hand("m234s789z11p55556");
        assert_eq!(hule(&fifth, ron("p5", Relative::Next), &p), None);
        let after_meld = hand("m234p456m66p555,s7-89,");
        assert_eq!(hule(&after_meld, None, &p), None);
    }

    #[test]
    fn highest_reading_wins() {
        let h = hand("m22233344p234s66");
        let r = hule(&h, ron("m4", Relative::Prev), &param()).unwrap();
        assert_eq!(
            r.yaku,
            [
                (Yaku::Pinghu, Value::Han(1)),
                (Yaku::Duanyaojiu, Value::Han(1))
            ]
        );
        assert_eq!((r.fu, r.value, r.score), (30, Value::Han(2), 2000));
        assert_eq!(r.payments, Seats::from([-2000, 2000, 0, 0]));
    }

    #[test]
    fn situational_and_dora_yaku() {
        let mut p = param();
        p.riichi = Some(RiichiKind::Double);
        p.ippatsu = true;
        p.last_tile = Some(LastTile::Haitei);
        p.dora = vec![Tile::parse("z4").unwrap(), Tile::parse("m4").unwrap()];
        p.ura_dora = Some(vec![Tile::parse("z7").unwrap()]);
        let r = hule(&hand("m055p456s789z111z5z5"), None, &p).unwrap();
        assert_eq!(
            r.yaku,
            [
                (Yaku::DoubleLizhi, Value::Han(2)),
                (Yaku::Yifa, Value::Han(1)),
                (Yaku::Haidi(LastTile::Haitei), Value::Han(1)),
                (Yaku::Menqianqing, Value::Han(1)),
                (
                    Yaku::Fanpai(FanpaiKind::RoundWind(Wind::East)),
                    Value::Han(1)
                ),
                (Yaku::Baopai, Value::Han(6)),
                (Yaku::Hongpai, Value::Han(1)),
                (Yaku::Fubaopai, Value::Han(2)),
            ]
        );
        assert_eq!(r.value, Value::Han(15));
        assert_eq!(r.payments, Seats::from([-16000, 32000, -8000, -8000]));
    }
}
