//! 和了の判定と、役・符・点数の計算。

mod damanguan;
mod defen;
mod hudi;
mod hupai;
mod mianzi;
mod param;

use std::cmp::Ordering;
use std::fmt;

use crate::fulou::Fulou;
use crate::seat::{Seats, Wind};
use crate::shoupai::TileCounts;
use crate::shoupai::{ShoupaiCounts, ShoupaiView};
use crate::tile::{NPai, Tile, TileKind};
use crate::yaku::{DamanguanCount, DamanguanMultiple, Fanshu, Tianhu, Value, Yaku};
use damanguan::Damanguan;
pub use hudi::{Fu, HudiItem, HudiList, HudiRow};
use hupai::FanshuList;
use mianzi::Reading;
pub use param::{HuleParam, HuleParamError, Jicun, Lizhi, LizhiKind, Rong, Win};

/// 和了の判定に渡した手牌・和了の種類・場の条件が、矛盾しているときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleError {
    /// 手牌の枚数が、和了の種類に合わない。
    TileCount,
    /// 和了牌を足すと、同じ牌が5枚になる。
    FifthTile,
    /// 手牌のリーチと、場の条件のリーチが一致しない。
    LizhiMismatch,
    /// 嶺上開花なのに、手牌にカンがない。
    LingshangWithoutGang,
    /// 嶺上開花なのに、一発がある。
    YifaOnLingshang,
    /// 天和・地和の和了が、席に合わない（天和は親だけ、地和は子だけ）。
    TianhuSeat,
    /// 天和・地和なのに、リーチ・副露・2枚以上のドラ表示牌のいずれかがあり、最初のツモが中断されている。
    TianhuInterrupted,
}

impl fmt::Display for HuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HuleError::TileCount => "tile count does not fit the win",
            HuleError::FifthTile => "fifth copy of a tile",
            HuleError::LizhiMismatch => "riichi differs between hand and parameters",
            HuleError::LingshangWithoutGang => "rinshan win without a kan",
            HuleError::YifaOnLingshang => "ippatsu on a rinshan win",
            HuleError::TianhuSeat => "heavenly win does not fit the seat",
            HuleError::TianhuInterrupted => {
                "heavenly win with riichi, a meld or more than one dora indicator"
            }
        })
    }
}

impl std::error::Error for HuleError {}

/// 和了の価値。翻と符で決まる通常の和了か、符を持たない役満か。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HuleValue {
    /// 翻と符で決まる和了。
    Fanshu {
        /// 合計の翻。
        fanshu: Fanshu,
        /// 符。
        fu: Fu,
    },
    /// 役満。値は、複合役満を認めるルールでは役満の倍数の合計、認めないルールでは単一の役満。
    Damanguan(DamanguanCount),
}

/// 和了の価値の根拠。符の内訳は、翻と符で決まる和了だけが持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HuleDetail {
    /// 翻と符で決まる和了。
    Fanshu {
        /// 合計の翻。
        fanshu: Fanshu,
        /// 符の内訳。
        hudi: HudiList,
    },
    /// 役満。
    Damanguan(DamanguanCount),
}

/// 和了の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuleResult {
    /// 成立した役と、それぞれの翻・役満の倍数。通常の和了ではドラ・赤ドラ・裏ドラも含み、役満の和了では役満の役だけを含む。
    pub yaku: Vec<(Yaku, Value)>,
    /// 翻と符の内訳、または役満の倍数。
    pub detail: HuleDetail,
    /// 和了者が受け取る基本の点数。積み棒・供託を含まない。
    pub defen: i32,
    /// 席ごとの点数の増減。和了者は受け取り（積み棒・供託を含む）、支払う席は負の値になる。
    pub fenpei: Seats<i32>,
}

impl HuleResult {
    /// 和了の価値（翻と符、または役満の倍数）。
    pub fn value(&self) -> HuleValue {
        match &self.detail {
            HuleDetail::Fanshu { fanshu: han, hudi } => HuleValue::Fanshu {
                fanshu: *han,
                fu: hudi.fu(),
            },
            HuleDetail::Damanguan(count) => HuleValue::Damanguan(*count),
        }
    }
}

fn outranks((score, value): (i32, HuleValue), (other_score, other): (i32, HuleValue)) -> bool {
    match score.cmp(&other_score) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match (value, other) {
            (HuleValue::Damanguan(_), HuleValue::Fanshu { .. }) => true,
            (HuleValue::Fanshu { .. }, HuleValue::Damanguan(_)) => false,
            (HuleValue::Damanguan(_), HuleValue::Damanguan(_)) => true,
            (HuleValue::Fanshu { fanshu: a, fu: f }, HuleValue::Fanshu { fanshu: b, fu: g }) => {
                (a, f) > (b, g)
            }
        },
    }
}

const DAMANGUAN_BOUND: &str = "yakuman count is at most 20: 10 yakuman kinds, each at most double";
const FANSHU_BOUND: &str = "han total fits in u32";

fn add_fanshu(total: Fanshu, more: impl IntoIterator<Item = Fanshu>) -> Fanshu {
    more.into_iter()
        .fold(total, |total, n| total.checked_add(n).expect(FANSHU_BOUND))
}

fn sum_fanshu(han: impl IntoIterator<Item = Fanshu>) -> Option<Fanshu> {
    let mut han = han.into_iter();
    let first = han.next()?;
    Some(add_fanshu(first, han))
}

fn is_gang(fulou: &Fulou) -> bool {
    matches!(
        fulou,
        Fulou::Daiminkan(_) | Fulou::Kakan(_) | Fulou::Ankan(_)
    )
}

fn check_situation(
    shoupai: &impl ShoupaiView,
    win: Win,
    param: &HuleParam,
) -> Result<(), HuleError> {
    if param.lizhi.is_some() != shoupai.is_lizhi() {
        return Err(HuleError::LizhiMismatch);
    }
    if param.lizhi.as_ref().is_some_and(|r| r.yifa) && win == Win::Lingshang {
        return Err(HuleError::YifaOnLingshang);
    }
    if win == Win::Lingshang && !shoupai.melds().iter().any(is_gang) {
        return Err(HuleError::LingshangWithoutGang);
    }
    if let Win::Tianhu(heavenly) = win {
        if (heavenly == Tianhu::Tenhou) != (param.menfeng == Wind::East) {
            return Err(HuleError::TianhuSeat);
        }
        if param.lizhi.is_some() || !shoupai.melds().is_empty() || param.baopai.len() > 1 {
            return Err(HuleError::TianhuInterrupted);
        }
    }
    Ok(())
}

fn winning_counts(shoupai: &impl ShoupaiView, win: Win) -> Result<(TileCounts, Tile), HuleError> {
    let mut counts = *shoupai.kind_counts();
    let Some(Rong { tile, .. }) = win.rong() else {
        let drawn = shoupai.drawn_tile().ok_or(HuleError::TileCount)?;
        return Ok((counts, drawn));
    };
    if !shoupai.awaits_tile() {
        return Err(HuleError::TileCount);
    }
    let kind = tile.kind();
    let in_melds = shoupai
        .melds()
        .iter()
        .flat_map(|m| m.tiles())
        .filter(|t| t.kind() == kind)
        .count();
    if usize::from(counts[kind].get()) + in_melds >= 4 {
        return Err(HuleError::FifthTile);
    }
    counts[kind] = counts[kind]
        .checked_add(NPai::ONE)
        .ok_or(HuleError::FifthTile)?;
    Ok((counts, tile))
}

/// 手牌が和了しているかを判定し、複数の解釈のうち最も点の高いものを返す。
/// 手牌・和了の種類・場の条件が矛盾していれば `Err`。正しい手牌だが和了でない（役がない場合を含む）ときは `Ok(None)`。
pub fn hule(
    shoupai: &impl ShoupaiView,
    win: Win,
    param: &HuleParam,
) -> Result<Option<HuleResult>, HuleError> {
    check_situation(shoupai, win, param)?;
    let (counts, win_tile) = winning_counts(shoupai, win)?;
    let ron = win.rong();
    let mut tiles = shoupai.concealed_tiles();
    tiles.extend(shoupai.melds().iter().flat_map(|m| m.tiles()));
    tiles.extend(ron.map(|r| r.tile));
    let situational = hupai::pre_hupai(param, win);
    let dora = hupai::post_hupai(&tiles, param);
    let tile_set = hupai::TileSet::new(&tiles);

    let melds = shoupai.melds();
    let readings = mianzi::hule_mianzi(&counts, &melds, win_tile.kind());
    let shape = damanguan::shape_damanguan(&counts, &melds, win_tile.kind());
    let results = readings
        .iter()
        .filter_map(
            |reading| match damanguan::damanguan(reading, &tile_set, win) {
                Some(yakuman) => Some(damanguan_result(yakuman, &melds, win, param)),
                None => regular_result(
                    reading,
                    &situational,
                    &dora,
                    &tile_set,
                    (shoupai, win_tile),
                    win,
                    param,
                ),
            },
        )
        .chain(shape.map(|shape| {
            let yakuman = Damanguan::with_shape(win, shape);
            damanguan_result(yakuman, &melds, win, param)
        }));
    let mut best: Option<HuleResult> = None;
    for result in results {
        if best
            .as_ref()
            .is_none_or(|b| outranks((result.defen, result.value()), (b.defen, b.value())))
        {
            best = Some(result);
        }
    }
    Ok(best)
}

fn regular_result(
    reading: &Reading,
    situational: &FanshuList,
    dora: &FanshuList,
    tile_set: &hupai::TileSet,
    (shoupai, win_tile): (&impl ShoupaiView, Tile),
    win: Win,
    param: &HuleParam,
) -> Option<HuleResult> {
    let ron = win.rong();
    let (hand_yaku, hudi) = match reading {
        Reading::Yiban(groups) => {
            let (hudi, parts) = hudi::get_hudi(
                groups,
                win.completion(),
                param.zhuangfeng,
                param.menfeng,
                &param.rule,
            );
            let yaku = hupai::yiban_hupai(groups, hudi, tile_set, win.completion(), param);
            let list =
                hudi::hudi_list(hudi.fu, &parts, groups, shoupai, win_tile, win.completion());
            (yaku, list)
        }
        Reading::Qidui => (
            hupai::qidui_hupai(tile_set, win.completion()),
            HudiList::qiduizi(),
        ),
    };
    let mut yaku = situational.clone();
    yaku.extend(hand_yaku);
    let total = add_fanshu(
        sum_fanshu(yaku.iter().map(|&(_, n)| n))?,
        dora.iter().map(|&(_, n)| n),
    );
    yaku.extend(dora.iter().copied());
    let defen = defen::get_defen(
        defen::Base::Fanshu {
            fanshu: total,
            fu: hudi.fu(),
        },
        &param.rule,
        ron.map(|r| r.from),
        param.menfeng,
        param.jicun,
    );
    Some(HuleResult {
        yaku: yaku
            .into_iter()
            .map(|(y, n)| (y, Value::Fanshu(n)))
            .collect(),
        detail: HuleDetail::Fanshu {
            fanshu: total,
            hudi,
        },
        defen: defen.defen,
        fenpei: defen.fenpei,
    })
}

fn damanguan_result(
    yakuman: Damanguan,
    melds: &[Fulou],
    win: Win,
    param: &HuleParam,
) -> HuleResult {
    let rule = &param.rule;
    let count = |n| {
        if rule.double_damanguan {
            n
        } else {
            DamanguanMultiple::Single
        }
    };
    let first = (yakuman.first.0, count(yakuman.first.1));
    let rest: Vec<_> = yakuman
        .rest
        .into_iter()
        .map(|(y, n)| (y, count(n)))
        .collect();
    let total = if rule.damanguan_compound {
        rest.iter()
            .fold(DamanguanCount::from(first.1), |total, &(_, n)| {
                total.checked_add(n).expect(DAMANGUAN_BOUND)
            })
    } else {
        DamanguanCount::from(DamanguanMultiple::Single)
    };
    let yaku: Vec<_> = std::iter::once(first).chain(rest).collect();
    let pao = yaku
        .iter()
        .filter(|_| rule.damanguan_baojia)
        .find_map(|&(y, n)| {
            let from = damanguan::baojia(melds, y)?;
            Some(defen::Pao {
                seat: param.menfeng.shift(from),
                count: n,
            })
        });
    let defen = defen::get_defen(
        defen::Base::Damanguan { total, baojia: pao },
        rule,
        win.rong().map(|r| r.from),
        param.menfeng,
        param.jicun,
    );
    HuleResult {
        yaku: yaku
            .into_iter()
            .map(|(y, n)| (y, Value::Damanguan(n)))
            .collect(),
        detail: HuleDetail::Damanguan(total),
        defen: defen.defen,
        fenpei: defen.fenpei,
    }
}

/// 手牌に `win` を足した和了形の、面子の分け方の数。一般形・七対子・国士無双・九蓮宝燈を数える。`win` を足すと同じ牌が5枚になるなら0。
pub(crate) fn n_hule_mianzi(shoupai: &impl ShoupaiView, win: TileKind) -> usize {
    let mut counts = *shoupai.kind_counts();
    let Some(more) = counts[win].checked_add(NPai::ONE) else {
        return 0;
    };
    counts[win] = more;
    let melds = shoupai.melds();
    let shape = damanguan::shape_damanguan(&counts, &melds, win);
    mianzi::hule_mianzi(&counts, &melds, win).len() + usize::from(shape.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fulou::Relative;
    use crate::rule::Rule;
    use crate::seat::Wind;
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiCounts;
    use crate::yaku::{FanpaiKind, Haidi, Sanyuanpai};

    pub(super) type HanTable = &'static [(Yaku, u8)];

    fn han(n: u8) -> Value {
        Value::Fanshu(Fanshu::new(n.into()).unwrap())
    }

    fn total(han: u8, fu: u8) -> HuleValue {
        HuleValue::Fanshu {
            fanshu: Fanshu::new(han.into()).unwrap(),
            fu: Fu::new(fu).unwrap(),
        }
    }

    fn tiles(s: &[&str]) -> Vec<Tile> {
        s.iter().map(|t| Tile::parse(t).unwrap()).collect()
    }

    fn param_with(dora: &[&str], lizhi: Option<Lizhi>) -> HuleParam {
        HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::South,
            tiles(dora),
            lizhi,
            Jicun::default(),
        )
        .unwrap()
    }

    fn param() -> HuleParam {
        param_with(&["z1"], None)
    }

    fn lizhi(kind: LizhiKind, yifa: bool, ura: &[&str]) -> Option<Lizhi> {
        Some(Lizhi {
            kind,
            yifa,
            fubaopai: tiles(ura),
        })
    }

    fn ron(s: &str, from: Relative) -> Rong {
        Rong {
            tile: Tile::parse(s).unwrap(),
            from,
        }
    }

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    type Row = (HudiItem, u8, String, Option<usize>);

    fn rows(h: &str, win: Win) -> Vec<Row> {
        let result = hule(&shoupai(h), win, &param()).unwrap().unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        let sum: u32 = hudi.rows().iter().map(|r| u32::from(r.fu())).sum();
        assert_eq!(u32::from(hudi.total()), sum);
        hudi.rows()
            .iter()
            .map(|r| {
                let tiles: Vec<_> = r.tiles().iter().map(|t| t.to_string()).collect();
                (r.item(), r.fu(), tiles.join(" "), r.hulepai())
            })
            .collect()
    }

    fn row(item: HudiItem, fu: u8, tiles: &str, winning: Option<usize>) -> Row {
        (item, fu, tiles.to_string(), winning)
    }

    fn rows_on_ron(h: &str, tile: &str) -> Vec<Row> {
        rows(h, Win::Rong(ron(tile, Relative::Next)))
    }

    #[test]
    fn a_closed_ron_lists_every_source_of_fu() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m46p234s789z66777", "m0"),
            [
                row(Fudi, 20, "", None),
                row(MenqianRong, 10, "", None),
                row(Ankezi, 8, "z7 z7 z7", None),
                row(Jiangpai, 2, "z6 z6", None),
                row(Kanzhang, 2, "m4 m0 m6", Some(1)),
            ]
        );
    }

    #[test]
    fn red_fives_stay_in_their_group() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m055p234s78z66777", "s9"),
            [
                row(Fudi, 20, "", None),
                row(MenqianRong, 10, "", None),
                row(Ankezi, 4, "m0 m5 m5", None),
                row(Ankezi, 8, "z7 z7 z7", None),
                row(Jiangpai, 2, "z6 z6", None),
            ]
        );
    }

    #[test]
    fn a_pinfu_tsumo_has_only_the_base() {
        assert_eq!(
            rows("m23p456s789m567z44m1", Win::Zimo),
            [row(HudiItem::Fudi, 20, "", None)]
        );
    }

    #[test]
    fn a_single_wait_on_a_value_pair_makes_two_rows() {
        use HudiItem::*;
        assert_eq!(
            rows("m123567p456s789z11", Win::Zimo),
            [
                row(Fudi, 20, "", None),
                row(Zimo, 2, "", None),
                row(Zhuangfeng, 2, "z1 z1", None),
                row(Danqi, 2, "z1 z1", Some(1)),
            ]
        );
    }

    #[test]
    fn a_menfeng_pair_is_named_by_its_wind() {
        use HudiItem::*;
        assert_eq!(
            rows("m123567p456s789z22", Win::Zimo),
            [
                row(Fudi, 20, "", None),
                row(Zimo, 2, "", None),
                row(Menfeng, 2, "z2 z2", None),
                row(Danqi, 2, "z2 z2", Some(1)),
            ]
        );
    }

    #[test]
    fn an_open_ron_without_fu_is_raised_to_thirty() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m34p456s678p88,m567-", "m2"),
            [row(Fudi, 20, "", None)]
        );
    }

    #[test]
    fn a_triplet_completed_by_ron_counts_as_open() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m234s678s33z66,p222=", "z6"),
            [
                row(Fudi, 20, "", None),
                row(RongKezi, 4, "z6 z6 z6", Some(2)),
                row(FulouKezi, 2, "p2 p2 p2", None),
            ]
        );
    }

    #[test]
    fn a_concealed_quad_and_an_edge_wait() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m12p456s789z44,z7777", "m3"),
            [
                row(Fudi, 20, "", None),
                row(MenqianRong, 10, "", None),
                row(Ankezi, 32, "z7 z7 z7 z7", None),
                row(Bianzhang, 2, "m1 m2 m3", Some(2)),
            ]
        );
    }

    #[test]
    fn the_winning_tile_is_marked_only_in_the_wait() {
        use HudiItem::*;
        // 嵌張と双碰がどちらも50符の同点で、先に見つかる嵌張の読みが残る。
        assert_eq!(
            rows_on_ron("m46m555s789z66777", "m5"),
            [
                row(Fudi, 20, "", None),
                row(MenqianRong, 10, "", None),
                row(Ankezi, 4, "m5 m5 m5", None),
                row(Ankezi, 8, "z7 z7 z7", None),
                row(Jiangpai, 2, "z6 z6", None),
                row(Kanzhang, 2, "m4 m5 m6", Some(1)),
            ]
        );
    }

    #[test]
    fn qidui_are_one_row() {
        assert_eq!(
            rows("m2255p88s1166z115z5", Win::Zimo),
            [row(HudiItem::Qiduizi, 25, "", None)]
        );
    }

    #[test]
    fn a_double_wind_pair_of_four_fu_is_split_by_wind() {
        use HudiItem::*;
        for (double_wind_pair_two_fu, fu) in [(false, 4), (true, 2)] {
            let rule = Rule {
                double_wind_jiangpai_two_fu: double_wind_pair_two_fu,
                ..Rule::default()
            };
            let param = HuleParam::new(
                rule,
                Wind::East,
                Wind::East,
                tiles(&["z2"]),
                None,
                Jicun::default(),
            )
            .unwrap();
            let result = hule(&shoupai("m123p456s789m45z11m6"), Win::Zimo, &param)
                .unwrap()
                .unwrap();
            let HuleDetail::Fanshu { hudi, .. } = result.detail else {
                panic!("役満");
            };
            let rows: Vec<_> = hudi.rows().iter().map(|r| (r.item(), r.fu())).collect();
            let mut expected = vec![(Fudi, 20), (Zimo, 2)];
            if fu == 4 {
                expected.extend([(Zhuangfeng, 2), (Menfeng, 2)]);
            } else {
                expected.push((Jiangpai, fu));
            }
            assert_eq!(rows, expected);
        }
    }

    #[test]
    fn an_open_quad_is_listed_as_open() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m23p456s789z66,z7777-", "m4"),
            [
                row(Fudi, 20, "", None),
                row(FulouKezi, 16, "z7 z7 z7 z7", None),
                row(Jiangpai, 2, "z6 z6", None),
            ]
        );
    }

    #[test]
    fn a_called_red_five_comes_first_in_its_triplet() {
        use HudiItem::*;
        assert_eq!(
            rows_on_ron("m23p99s789z777,p550=", "m4"),
            [
                row(Fudi, 20, "", None),
                row(Ankezi, 8, "z7 z7 z7", None),
                row(FulouKezi, 2, "p0 p5 p5", None),
            ]
        );
    }

    #[test]
    fn a_drawn_five_does_not_take_the_red_five_away() {
        use HudiItem::*;
        assert_eq!(
            rows("m40556p234s789z66m5", Win::Zimo),
            [
                row(Fudi, 20, "", None),
                row(Zimo, 2, "", None),
                row(Ankezi, 4, "m0 m5 m5", None),
                row(Jiangpai, 2, "z6 z6", None),
                row(Kanzhang, 2, "m4 m5 m6", Some(1)),
            ]
        );
    }

    fn yaku_of(h: &str, win: Win, param: &HuleParam) -> Vec<(Yaku, Value)> {
        hule(&shoupai(h), win, param).unwrap().unwrap().yaku
    }

    #[test]
    fn winning_without_yaku_is_no_win() {
        let win = Win::Rong(ron("z3", Relative::Next));
        assert_eq!(
            hule(&shoupai("m123p456s789m11z33"), win, &param()),
            Ok(None)
        );
        let p = param_with(&["z1"], lizhi(LizhiKind::Single, false, &["p9"]));
        let r = hule(&shoupai("m123p456s789m11z33*"), win, &p)
            .unwrap()
            .unwrap();
        assert_eq!(r.yaku, [(Yaku::Lizhi, han(1))]);
        assert_eq!((r.value(), r.defen), (total(1, 40), 1300));
    }

    #[test]
    fn tile_count_must_fit_the_win() {
        let p = param();
        let ron_p5 = Win::Rong(ron("p5", Relative::Next));
        let cases = [
            ("m234p456s789m66z1", Win::Zimo),
            ("m234p456s789m66p55p5", ron_p5),
            ("m234p456s789z1", ron_p5),
            ("m234p456m66p555,s7-89,", Win::Zimo),
        ];
        for (h, win) in cases {
            assert_eq!(hule(&shoupai(h), win, &p), Err(HuleError::TileCount), "{h}");
        }
        assert_eq!(
            hule(&shoupai("m234s789z11p55556"), ron_p5, &p),
            Err(HuleError::FifthTile)
        );
    }

    #[test]
    fn fulou_tiles_count_toward_the_fifth_tile() {
        let h = shoupai("m234s789z11p45,p555=");
        let p = param();
        assert_eq!(
            hule(&h, Win::Rong(ron("p5", Relative::Next)), &p),
            Err(HuleError::FifthTile)
        );
        assert!(hule(&h, Win::Rong(ron("p3", Relative::Next)), &p).is_ok());
    }

    #[test]
    fn open_tanyao_follows_the_rule() {
        let h = shoupai("m2366p345678,s2-34");
        let win = Win::Rong(ron("m4", Relative::Next));
        let r = hule(&h, win, &param()).unwrap().unwrap();
        assert_eq!(r.yaku, [(Yaku::Duanyaojiu, han(1))]);
        let closed_only = HuleParam {
            rule: Rule {
                open_duanyao: false,
                ..Rule::default()
            },
            ..param()
        };
        assert_eq!(hule(&h, win, &closed_only), Ok(None));
    }

    #[test]
    fn only_the_rows_of_melds_carry_their_fulou() {
        let win = Win::Rong(ron("m1", Relative::Across));
        let result = hule(&shoupai("m23z55,p222=,z7777,s333-"), win, &param())
            .unwrap()
            .unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        let melds: Vec<_> = hudi
            .rows()
            .iter()
            .map(|r| (r.item(), r.fulou().map(|m| m.to_string())))
            .filter(|(_, m)| m.is_some())
            .collect();
        assert_eq!(
            melds,
            [
                (HudiItem::FulouKezi, Some("p222=".to_string())),
                (HudiItem::Ankezi, Some("z7777".to_string())),
                (HudiItem::FulouKezi, Some("s333-".to_string())),
            ]
        );
    }

    #[test]
    fn an_open_ron_without_fu_counts_thirty_from_a_total_of_twenty() {
        let win = Win::Rong(ron("m2", Relative::Across));
        let result = hule(&shoupai("m34p456s678p88,m567-"), win, &param())
            .unwrap()
            .unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        assert_eq!((hudi.total(), hudi.fu().get()), (20, 30));
    }

    #[test]
    fn triplet_rows_say_whether_the_tile_is_a_terminal_or_honor() {
        let win = Win::Rong(ron("z6", Relative::Across));
        let result = hule(&shoupai("m234s678s33z66,p222="), win, &param())
            .unwrap()
            .unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        let marks: Vec<_> = hudi.rows().iter().map(|r| (r.item(), r.yaojiu())).collect();
        assert_eq!(
            marks,
            [
                (HudiItem::Fudi, false),
                (HudiItem::RongKezi, true),
                (HudiItem::FulouKezi, false),
            ]
        );
    }

    #[test]
    fn outranks_compares_score_then_value_then_fu() {
        let yakuman = HuleValue::Damanguan(DamanguanCount::from(DamanguanMultiple::Single));
        let r = |score, han, fu| (score, total(han, fu));
        assert!(outranks(r(8000, 2, 30), r(7700, 4, 30)));
        assert!(!outranks(r(7700, 4, 30), r(8000, 2, 30)));
        assert!(outranks(r(8000, 4, 30), r(8000, 3, 70)));
        assert!(outranks(r(8000, 4, 40), r(8000, 4, 30)));
        assert!(!outranks(r(8000, 4, 30), r(8000, 4, 30)));
        assert!(outranks((8000, yakuman), r(8000, 4, 30)));
        assert!(!outranks(r(8000, 4, 30), (8000, yakuman)));
        assert!(outranks((32000, yakuman), (32000, yakuman)));
    }

    #[test]
    fn situation_must_fit_the_shoupai() {
        let ura = ["p9"];
        let single = param_with(&["z1"], lizhi(LizhiKind::Single, false, &ura));
        let yifa = param_with(&["z1"], lizhi(LizhiKind::Single, true, &ura));
        let m4 = Win::Rong(ron("m4", Relative::Next));
        let cases = [
            ("m23p456s789m11z333", m4, &single, HuleError::LizhiMismatch),
            (
                "m23p456s789m11z333*",
                m4,
                &param(),
                HuleError::LizhiMismatch,
            ),
            (
                "m234p456s789m66p55p5",
                Win::Lingshang,
                &param(),
                HuleError::LingshangWithoutGang,
            ),
            (
                "m234p456s78z11s9*,z3333",
                Win::Lingshang,
                &yifa,
                HuleError::YifaOnLingshang,
            ),
        ];
        for (h, win, p, err) in cases {
            assert_eq!(hule(&shoupai(h), win, p), Err(err), "{h}");
        }
    }

    #[test]
    fn win_situations_give_their_yaku() {
        let p = param();
        assert_eq!(
            yaku_of("m234p456s78z11s9,z3333", Win::Lingshang, &p),
            [(Yaku::Lingshang, han(1)), (Yaku::Menqianqing, han(1))]
        );
        let m4 = ron("m4", Relative::Next);
        assert_eq!(
            yaku_of("m23p456s789m11z333", Win::Qianggang(m4), &p),
            [(Yaku::Qianggang, han(1))]
        );
        assert_eq!(
            yaku_of("m23p456s789m11z333", Win::Houtei(m4), &p),
            [(Yaku::Haidi(Haidi::Houtei), han(1))]
        );
        assert_eq!(
            hule(&shoupai("m23p456s789m11z333"), Win::Rong(m4), &p),
            Ok(None)
        );
    }

    #[test]
    fn highest_reading_wins() {
        let h = shoupai("m22233344p234s66");
        let r = hule(&h, Win::Rong(ron("m4", Relative::Prev)), &param())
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
        assert_eq!((r.value(), r.defen), (total(3, 30), 3900));
        assert_eq!(r.fenpei, Seats::from([-3900, 3900, 0, 0]));
    }

    #[test]
    fn higher_reading_wins_among_yaku() {
        const RED: Yaku = Yaku::Fanpai(FanpaiKind::Sanyuanpai(crate::yaku::Sanyuanpai::Red));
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
            let r = hule(
                &shoupai(h),
                Win::Rong(ron(tile, Relative::Across)),
                &param(),
            )
            .unwrap()
            .unwrap();
            let sum = yaku.iter().map(|(_, n)| n).sum();
            let yaku: Vec<_> = yaku.iter().map(|&(y, n)| (y, han(n))).collect();
            assert_eq!(r.yaku, yaku, "{h}");
            assert_eq!((r.value(), r.defen), (total(sum, fu), score), "{h}");
            assert_eq!(r.fenpei, Seats::from([0, score, 0, -score]), "{h}");
        }
    }

    #[test]
    fn qidui_have_25_fu() {
        let p = param_with(&["p9"], None);
        let win = Win::Rong(ron("s8", Relative::Across));
        let r = hule(&shoupai("m115599p2233s8z22"), win, &p)
            .unwrap()
            .unwrap();
        assert_eq!((r.value(), r.defen), (total(2, 25), 1600));
        let r = hule(&shoupai("m2255p88s1166z3355"), Win::Zimo, &p)
            .unwrap()
            .unwrap();
        assert_eq!((r.value(), r.defen), (total(3, 25), 3200));
    }

    #[test]
    fn situational_and_dora_yaku() {
        let p = param_with(&["z4", "m4"], lizhi(LizhiKind::Double, true, &["z7", "p1"]));
        let r = hule(&shoupai("m055p456s789z111z5z5*"), Win::Haitei, &p)
            .unwrap()
            .unwrap();
        assert_eq!(
            r.yaku,
            [
                (Yaku::DoubleLizhi, han(2)),
                (Yaku::Yifa, han(1)),
                (Yaku::Haidi(Haidi::Haitei), han(1)),
                (Yaku::Menqianqing, han(1)),
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::East)), han(1)),
                (Yaku::Baopai, han(6)),
                (Yaku::Hongpai, han(1)),
                (Yaku::Fubaopai, han(2)),
            ]
        );
        assert_eq!(r.value(), total(15, 40));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));
    }

    fn n_mianzi(shoupai: &str, win: &str) -> usize {
        let shoupai = Shoupai::from_notation(shoupai).unwrap();
        n_hule_mianzi(&shoupai, Tile::parse(win).unwrap().kind())
    }

    #[test]
    fn n_hule_mianzi_counts_yiban_readings() {
        assert_eq!(n_mianzi("m22234p456s789z11", "m2"), 2);
    }

    #[test]
    fn n_hule_mianzi_is_zero_for_a_fifth_tile() {
        assert_eq!(n_mianzi("m1111p456s789z112", "m1"), 0);
    }

    #[test]
    fn n_hule_mianzi_counts_qidui() {
        assert_eq!(n_mianzi("m1122p3344s5566z1", "z1"), 1);
    }

    #[test]
    fn n_hule_mianzi_counts_guoshi() {
        assert_eq!(n_mianzi("m19p19s19z1234567", "m1"), 1);
    }

    #[test]
    fn n_hule_mianzi_counts_chuuren_on_top_of_yiban_readings() {
        let shoupai = Shoupai::from_notation("m1112345678999").unwrap();
        let win = Tile::parse("m5").unwrap().kind();
        let mut counts = *shoupai.kind_counts();
        counts[win] = counts[win].checked_add(NPai::ONE).unwrap();
        assert_eq!(
            mianzi::hule_mianzi_yiban(&counts, &shoupai.melds(), win).len(),
            1
        );
        assert_eq!(n_hule_mianzi(&shoupai, win), 2);
    }

    fn seats_param(rule: Rule, round: Wind, seat: Wind, dora: &str) -> HuleParam {
        HuleParam::new(rule, round, seat, tiles(&[dora]), None, Jicun::default()).unwrap()
    }

    fn assert_scored(
        h: &str,
        win: Win,
        param: &HuleParam,
        yaku: &[(Yaku, u8)],
        value: (u8, u8),
        score: i32,
        fenpei: [i32; 4],
    ) {
        let r = hule(&shoupai(h), win, param).unwrap().unwrap();
        let yaku: Vec<_> = yaku.iter().map(|&(y, n)| (y, han(n))).collect();
        assert_eq!(r.yaku, yaku);
        assert_eq!((r.value(), r.defen), (total(value.0, value.1), score));
        assert_eq!(r.fenpei, Seats::from(fenpei));
    }

    /// 点計算: 80符 1翻 親 ロン → 3900
    #[test]
    fn fu80_han1_dealer_ron() {
        assert_scored(
            "m22s888p34,z222+2,z4444",
            Win::Rong(ron("p5", Relative::Across)),
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[(Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1)],
            (1, 80),
            3900,
            [3900, 0, -3900, 0],
        );
    }

    /// 点計算: 80符 2翻 子 ロン → 5200
    #[test]
    fn fu80_han2_non_dealer_ron() {
        assert_scored(
            "m22s888p34,z222+2,z4444",
            Win::Rong(ron("p5", Relative::Prev)),
            &seats_param(Rule::default(), Wind::South, Wind::South, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1),
                (Yaku::Fanpai(FanpaiKind::Menfeng(Wind::South)), 1),
            ],
            (2, 80),
            5200,
            [-5200, 5200, 0, 0],
        );
    }

    /// 点計算: 80符 3翻 親 ツモ → 4000∀
    #[test]
    fn fu80_han3_dealer_tsumo() {
        assert_scored(
            "m11p999s123,z222+2,z1111",
            Win::Zimo,
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1),
                (Yaku::Fanpai(FanpaiKind::Menfeng(Wind::East)), 1),
                (Yaku::Hunquandaiyaojiu, 1),
            ],
            (3, 80),
            12000,
            [12000, -4000, -4000, -4000],
        );
    }

    /// 点計算: 90符 1翻 親 ロン → 4400
    #[test]
    fn fu90_han1_dealer_ron() {
        assert_scored(
            "p88m123s99,s6666,z2222",
            Win::Rong(ron("s9", Relative::Across)),
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[(Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1)],
            (1, 90),
            4400,
            [4400, 0, -4400, 0],
        );
    }

    /// 点計算: 90符 2翻 子 ロン → 5800
    #[test]
    fn fu90_han2_non_dealer_ron() {
        assert_scored(
            "p88m123s99,s6666,z2222",
            Win::Rong(ron("s9", Relative::Prev)),
            &seats_param(Rule::default(), Wind::South, Wind::South, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1),
                (Yaku::Fanpai(FanpaiKind::Menfeng(Wind::South)), 1),
            ],
            (2, 90),
            5800,
            [-5800, 5800, 0, 0],
        );
    }

    /// 点計算: 90符 3翻 親 ツモ → 4000∀
    #[test]
    fn fu90_han3_dealer_tsumo() {
        assert_scored(
            "m22s345,z5555,z2222,z666-",
            Win::Zimo,
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1),
                (Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)), 1),
                (Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Green)), 1),
            ],
            (3, 90),
            12000,
            [12000, -4000, -4000, -4000],
        );
    }

    /// 点計算: 100符 1翻 親 ロン → 4800
    #[test]
    fn fu100_han1_dealer_ron() {
        assert_scored(
            "m22p345s67,z2222,s9999",
            Win::Rong(ron("s8", Relative::Across)),
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[(Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1)],
            (1, 100),
            4800,
            [4800, 0, -4800, 0],
        );
    }

    /// 点計算: 100符 2翻 子 ロン → 6400
    #[test]
    fn fu100_han2_non_dealer_ron() {
        assert_scored(
            "m22p345s67,z2222,s9999",
            Win::Rong(ron("s8", Relative::Prev)),
            &seats_param(Rule::default(), Wind::South, Wind::South, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Zhuangfeng(Wind::South)), 1),
                (Yaku::Fanpai(FanpaiKind::Menfeng(Wind::South)), 1),
            ],
            (2, 100),
            6400,
            [-6400, 6400, 0, 0],
        );
    }

    /// 点計算: 100符 3翻 親 ツモ → 4000∀
    #[test]
    fn fu100_han3_dealer_tsumo() {
        assert_scored(
            "z11m999p243,s1111,s9999",
            Win::Zimo,
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[(Yaku::Menqianqing, 1), (Yaku::Sananke, 2)],
            (3, 100),
            12000,
            [12000, -4000, -4000, -4000],
        );
    }

    /// 点計算: 110符 1翻 親 ロン → 5300
    #[test]
    fn fu110_han1_dealer_ron() {
        assert_scored(
            "m234z1177,p1111,s9999",
            Win::Rong(ron("z7", Relative::Across)),
            &seats_param(Rule::default(), Wind::East, Wind::East, "m6"),
            &[(Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Red)), 1)],
            (1, 110),
            5300,
            [5300, 0, -5300, 0],
        );
    }

    /// 点計算: 110符 2翻 子 ロン → 7100
    #[test]
    fn fu110_han2_non_dealer_ron() {
        assert_scored(
            "m234z2277,p1111,z5555",
            Win::Rong(ron("z7", Relative::Prev)),
            &seats_param(Rule::default(), Wind::South, Wind::South, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)), 1),
                (Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Red)), 1),
            ],
            (2, 110),
            7100,
            [-7100, 7100, 0, 0],
        );
    }

    /// 点計算: 110符 3翻 親 ツモ → 4000∀
    #[test]
    fn fu110_han3_dealer_tsumo() {
        assert_scored(
            "m243z11,p1111,s9999,z555+5",
            Win::Zimo,
            &seats_param(Rule::default(), Wind::South, Wind::East, "m6"),
            &[
                (Yaku::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)), 1),
                (Yaku::Sangangzi, 2),
            ],
            (3, 110),
            12000,
            [12000, -4000, -4000, -4000],
        );
    }

    /// 門前ならOK
    #[test]
    fn closed_tanyao_is_a_yaku_without_open_tanyao() {
        assert_scored(
            "m22555p234777s78",
            Win::Rong(ron("s6", Relative::Across)),
            &seats_param(
                Rule {
                    open_duanyao: false,
                    ..Rule::default()
                },
                Wind::East,
                Wind::South,
                "m6",
            ),
            &[(Yaku::Duanyaojiu, 1)],
            (1, 40),
            1300,
            [0, 1300, 0, -1300],
        );
    }

    /// 30符 3翻 親 ツモ → 2000∀ (切り上げなし)
    #[test]
    fn fu30_han3_is_not_rounded_up_to_mangan() {
        assert_scored(
            "m22z111p445566s789",
            Win::Zimo,
            &seats_param(
                Rule {
                    round_up_mangan: true,
                    ..Rule::default()
                },
                Wind::South,
                Wind::East,
                "m6",
            ),
            &[
                (Yaku::Menqianqing, 1),
                (Yaku::Fanpai(FanpaiKind::Menfeng(Wind::East)), 1),
                (Yaku::Yibeikou, 1),
            ],
            (3, 30),
            6000,
            [6000, -2000, -2000, -2000],
        );
    }

    /// 和了役: 喰い平和(役なし)
    #[test]
    fn an_open_pinfu_is_no_win() {
        let param = seats_param(Rule::default(), Wind::East, Wind::South, "m6");
        let win = Win::Rong(ron("p9", Relative::Across));
        assert_eq!(hule(&shoupai("z33m234456p78,s1-23"), win, &param), Ok(None));
    }

    /// ドラ: ドラのみでの和了は不可
    #[test]
    fn dora_alone_is_no_win() {
        let param = seats_param(Rule::default(), Wind::East, Wind::South, "m2");
        let win = Win::Rong(ron("s3", Relative::Across));
        assert_eq!(hule(&shoupai("m344556s24678z66"), win, &param), Ok(None));
    }
}
