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
use crate::hupai::{Damanguan, DamanguanMultiple, Fanshu, HupaiName, Tianhu, Value};
use crate::pai::{NPai, Pai, PaiKind};
use crate::seat::{Feng, Seats};
use crate::shoupai::PaiCounts;
use crate::shoupai::{ShoupaiCounts, ShoupaiView};
pub use hudi::{Fu, HudiItem, HudiList, HudiRow};
use hupai::FanshuList;
use mianzi::Reading;
pub use param::{Hule, HuleParam, HuleParamError, Jicun, Lizhi, LizhiKind, Rong};

/// 和了の判定に渡した手牌・和了の種類・場の条件が、矛盾しているときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleError {
    /// 手牌の枚数が、和了の種類に合わない。
    PaiCount,
    /// 和了牌を足すと、同じ牌が5枚になる。
    FifthPai,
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
            HuleError::PaiCount => "tile count does not fit the win",
            HuleError::FifthPai => "fifth copy of a tile",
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
    Damanguan(Damanguan),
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
    Damanguan(Damanguan),
}

/// 和了の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuleResult {
    /// 成立した役と、それぞれの翻・役満の倍数。通常の和了ではドラ・赤ドラ・裏ドラも含み、役満の和了では役満の役だけを含む。
    pub hupai: Vec<(HupaiName, Value)>,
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
            HuleDetail::Fanshu { fanshu, hudi } => HuleValue::Fanshu {
                fanshu: *fanshu,
                fu: hudi.fu(),
            },
            HuleDetail::Damanguan(count) => HuleValue::Damanguan(*count),
        }
    }
}

fn outranks((defen, value): (i32, HuleValue), (other_defen, other): (i32, HuleValue)) -> bool {
    match defen.cmp(&other_defen) {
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

fn sum_fanshu(fanshu: impl IntoIterator<Item = Fanshu>) -> Option<Fanshu> {
    let mut fanshu = fanshu.into_iter();
    let first = fanshu.next()?;
    Some(add_fanshu(first, fanshu))
}

fn is_gang(fulou: &Fulou) -> bool {
    matches!(
        fulou,
        Fulou::Daminggang(_) | Fulou::Jiagang(_) | Fulou::Angang(_)
    )
}

fn check_situation(
    shoupai: &impl ShoupaiView,
    hule_kind: Hule,
    param: &HuleParam,
) -> Result<(), HuleError> {
    if param.lizhi.is_some() != shoupai.is_lizhi() {
        return Err(HuleError::LizhiMismatch);
    }
    if param.lizhi.as_ref().is_some_and(|r| r.yifa) && hule_kind == Hule::Lingshang {
        return Err(HuleError::YifaOnLingshang);
    }
    if hule_kind == Hule::Lingshang && !shoupai.fulou_list().iter().any(is_gang) {
        return Err(HuleError::LingshangWithoutGang);
    }
    if let Hule::Tianhu(tianhu) = hule_kind {
        if (tianhu == Tianhu::Tianhu) != (param.menfeng == Feng::East) {
            return Err(HuleError::TianhuSeat);
        }
        if param.lizhi.is_some() || !shoupai.fulou_list().is_empty() || param.baopai.len() > 1 {
            return Err(HuleError::TianhuInterrupted);
        }
    }
    Ok(())
}

fn hule_counts(shoupai: &impl ShoupaiView, hule_kind: Hule) -> Result<(PaiCounts, Pai), HuleError> {
    let mut counts = *shoupai.kind_counts();
    let Some(Rong { pai, .. }) = hule_kind.rong() else {
        let zimo = shoupai.zimo_pai().ok_or(HuleError::PaiCount)?;
        return Ok((counts, zimo));
    };
    if !shoupai.awaits_pai() {
        return Err(HuleError::PaiCount);
    }
    let kind = pai.kind();
    let in_fulou = shoupai
        .fulou_list()
        .iter()
        .flat_map(|m| m.pai())
        .filter(|t| t.kind() == kind)
        .count();
    if usize::from(counts[kind].get()) + in_fulou >= 4 {
        return Err(HuleError::FifthPai);
    }
    counts[kind] = counts[kind]
        .checked_add(NPai::ONE)
        .ok_or(HuleError::FifthPai)?;
    Ok((counts, pai))
}

/// 手牌が和了しているかを判定し、複数の解釈のうち最も点の高いものを返す。
/// 手牌・和了の種類・場の条件が矛盾していれば `Err`。正しい手牌だが和了でない（役がない場合を含む）ときは `Ok(None)`。
pub fn hule(
    shoupai: &impl ShoupaiView,
    hule_kind: Hule,
    param: &HuleParam,
) -> Result<Option<HuleResult>, HuleError> {
    check_situation(shoupai, hule_kind, param)?;
    let (counts, hulepai) = hule_counts(shoupai, hule_kind)?;
    let rong = hule_kind.rong();
    let mut pai = shoupai.bingpai_pai();
    pai.extend(shoupai.fulou_list().iter().flat_map(|m| m.pai()));
    pai.extend(rong.map(|r| r.pai));
    let situational = hupai::pre_hupai(param, hule_kind);
    let baopai = hupai::post_hupai(&pai, param);
    let pai_set = hupai::PaiSet::new(&pai);

    let fulou = shoupai.fulou_list();
    let readings = mianzi::hule_mianzi(&counts, &fulou, hulepai.kind());
    let shape = damanguan::shape_damanguan(&counts, &fulou, hulepai.kind());
    let results = readings
        .iter()
        .filter_map(
            |reading| match damanguan::damanguan(reading, &pai_set, hule_kind) {
                Some(damanguan) => Some(damanguan_result(damanguan, &fulou, hule_kind, param)),
                None => regular_result(
                    reading,
                    &situational,
                    &baopai,
                    &pai_set,
                    (shoupai, hulepai),
                    hule_kind,
                    param,
                ),
            },
        )
        .chain(shape.map(|shape| {
            let damanguan = damanguan::Damanguan::with_shape(hule_kind, shape);
            damanguan_result(damanguan, &fulou, hule_kind, param)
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
    baopai: &FanshuList,
    pai_set: &hupai::PaiSet,
    (shoupai, hulepai): (&impl ShoupaiView, Pai),
    hule_kind: Hule,
    param: &HuleParam,
) -> Option<HuleResult> {
    let rong = hule_kind.rong();
    let (hand_hupai, hudi) = match reading {
        Reading::Yiban(mianzi) => {
            let (hudi, parts) = hudi::get_hudi(
                mianzi,
                hule_kind.completion(),
                param.zhuangfeng,
                param.menfeng,
                &param.rule,
            );
            let hupai = hupai::yiban_hupai(mianzi, hudi, pai_set, hule_kind.completion(), param);
            let list = hudi::hudi_list(
                hudi.fu,
                &parts,
                mianzi,
                shoupai,
                hulepai,
                hule_kind.completion(),
            );
            (hupai, list)
        }
        Reading::Qidui => (
            hupai::qidui_hupai(pai_set, hule_kind.completion()),
            HudiList::qiduizi(),
        ),
    };
    let mut hupai = situational.clone();
    hupai.extend(hand_hupai);
    let total = add_fanshu(
        sum_fanshu(hupai.iter().map(|&(_, n)| n))?,
        baopai.iter().map(|&(_, n)| n),
    );
    hupai.extend(baopai.iter().copied());
    let defen = defen::get_defen(
        defen::Base::Fanshu {
            fanshu: total,
            fu: hudi.fu(),
        },
        &param.rule,
        rong.map(|r| r.from),
        param.menfeng,
        param.jicun,
    );
    Some(HuleResult {
        hupai: hupai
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
    damanguan: damanguan::Damanguan,
    fulou: &[Fulou],
    hule_kind: Hule,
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
    let first = (damanguan.first.0, count(damanguan.first.1));
    let rest: Vec<_> = damanguan
        .rest
        .into_iter()
        .map(|(y, n)| (y, count(n)))
        .collect();
    let total = if rule.damanguan_compound {
        rest.iter()
            .fold(Damanguan::from(first.1), |total, &(_, n)| {
                total.checked_add(n).expect(DAMANGUAN_BOUND)
            })
    } else {
        Damanguan::from(DamanguanMultiple::Single)
    };
    let hupai: Vec<_> = std::iter::once(first).chain(rest).collect();
    let baojia = hupai
        .iter()
        .filter(|_| rule.damanguan_baojia)
        .find_map(|&(y, n)| {
            let from = damanguan::baojia(fulou, y)?;
            Some(defen::Baojia {
                baojia: param.menfeng.shift(from),
                count: n,
            })
        });
    let defen = defen::get_defen(
        defen::Base::Damanguan { total, baojia },
        rule,
        hule_kind.rong().map(|r| r.from),
        param.menfeng,
        param.jicun,
    );
    HuleResult {
        hupai: hupai
            .into_iter()
            .map(|(y, n)| (y, Value::Damanguan(n)))
            .collect(),
        detail: HuleDetail::Damanguan(total),
        defen: defen.defen,
        fenpei: defen.fenpei,
    }
}

/// 手牌に `hulepai` を足した和了形の、面子の分け方の数。一般形・七対子・国士無双・九蓮宝燈を数える。`hulepai` を足すと同じ牌が5枚になるなら0。
pub(crate) fn n_hule_mianzi(shoupai: &impl ShoupaiView, hulepai: PaiKind) -> usize {
    let mut counts = *shoupai.kind_counts();
    let Some(more) = counts[hulepai].checked_add(NPai::ONE) else {
        return 0;
    };
    counts[hulepai] = more;
    let fulou = shoupai.fulou_list();
    let shape = damanguan::shape_damanguan(&counts, &fulou, hulepai);
    mianzi::hule_mianzi(&counts, &fulou, hulepai).len() + usize::from(shape.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fulou::Relative;
    use crate::hupai::{FanpaiKind, Haidi, Sanyuanpai};
    use crate::rule::Rule;
    use crate::seat::Feng;
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiCounts;

    pub(super) type HanTable = &'static [(HupaiName, u8)];

    fn fanshu(n: u8) -> Value {
        Value::Fanshu(Fanshu::new(n.into()).unwrap())
    }

    fn total(fanshu: u8, fu: u8) -> HuleValue {
        HuleValue::Fanshu {
            fanshu: Fanshu::new(fanshu.into()).unwrap(),
            fu: Fu::new(fu).unwrap(),
        }
    }

    fn pai(s: &[&str]) -> Vec<Pai> {
        s.iter().map(|t| Pai::parse(t).unwrap()).collect()
    }

    fn param_with(baopai: &[&str], lizhi: Option<Lizhi>) -> HuleParam {
        HuleParam::new(
            Rule::default(),
            Feng::East,
            Feng::South,
            pai(baopai),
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
            fubaopai: pai(ura),
        })
    }

    fn rong(s: &str, from: Relative) -> Rong {
        Rong {
            pai: Pai::parse(s).unwrap(),
            from,
        }
    }

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    type Row = (HudiItem, u8, String, Option<usize>);

    fn rows(h: &str, hule_kind: Hule) -> Vec<Row> {
        let result = hule(&shoupai(h), hule_kind, &param()).unwrap().unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        let sum: u32 = hudi.rows().iter().map(|r| u32::from(r.fu())).sum();
        assert_eq!(u32::from(hudi.total()), sum);
        hudi.rows()
            .iter()
            .map(|r| {
                let pai: Vec<_> = r.pai().iter().map(|t| t.to_string()).collect();
                (r.item(), r.fu(), pai.join(" "), r.hulepai())
            })
            .collect()
    }

    fn row(item: HudiItem, fu: u8, pai: &str, winning: Option<usize>) -> Row {
        (item, fu, pai.to_string(), winning)
    }

    fn rows_on_rong(h: &str, pai: &str) -> Vec<Row> {
        rows(h, Hule::Rong(rong(pai, Relative::Next)))
    }

    #[test]
    fn a_closed_ron_lists_every_source_of_fu() {
        use HudiItem::*;
        assert_eq!(
            rows_on_rong("m46p234s789z66777", "m0"),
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
            rows_on_rong("m055p234s78z66777", "s9"),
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
            rows("m23p456s789m567z44m1", Hule::Zimo),
            [row(HudiItem::Fudi, 20, "", None)]
        );
    }

    #[test]
    fn a_single_wait_on_a_value_pair_makes_two_rows() {
        use HudiItem::*;
        assert_eq!(
            rows("m123567p456s789z11", Hule::Zimo),
            [
                row(Fudi, 20, "", None),
                row(Zimo, 2, "", None),
                row(Zhuangfeng, 2, "z1 z1", None),
                row(Danqi, 2, "z1 z1", Some(1)),
            ]
        );
    }

    #[test]
    fn a_menfeng_pair_is_named_by_its_feng() {
        use HudiItem::*;
        assert_eq!(
            rows("m123567p456s789z22", Hule::Zimo),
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
            rows_on_rong("m34p456s678p88,m567-", "m2"),
            [row(Fudi, 20, "", None)]
        );
    }

    #[test]
    fn a_triplet_completed_by_ron_counts_as_open() {
        use HudiItem::*;
        assert_eq!(
            rows_on_rong("m234s678s33z66,p222=", "z6"),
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
            rows_on_rong("m12p456s789z44,z7777", "m3"),
            [
                row(Fudi, 20, "", None),
                row(MenqianRong, 10, "", None),
                row(Ankezi, 32, "z7 z7 z7 z7", None),
                row(Bianzhang, 2, "m1 m2 m3", Some(2)),
            ]
        );
    }

    #[test]
    fn the_hulepai_is_marked_only_in_the_wait() {
        use HudiItem::*;
        // 嵌張と双碰がどちらも50符の同点で、先に見つかる嵌張の読みが残る。
        assert_eq!(
            rows_on_rong("m46m555s789z66777", "m5"),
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
            rows("m2255p88s1166z115z5", Hule::Zimo),
            [row(HudiItem::Qiduizi, 25, "", None)]
        );
    }

    #[test]
    fn a_double_feng_pair_of_four_fu_is_split_by_feng() {
        use HudiItem::*;
        for (double_feng_jiangpai_two_fu, fu) in [(false, 4), (true, 2)] {
            let rule = Rule {
                double_feng_jiangpai_two_fu,
                ..Rule::default()
            };
            let param = HuleParam::new(
                rule,
                Feng::East,
                Feng::East,
                pai(&["z2"]),
                None,
                Jicun::default(),
            )
            .unwrap();
            let result = hule(&shoupai("m123p456s789m45z11m6"), Hule::Zimo, &param)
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
            rows_on_rong("m23p456s789z66,z7777-", "m4"),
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
            rows_on_rong("m23p99s789z777,p550=", "m4"),
            [
                row(Fudi, 20, "", None),
                row(Ankezi, 8, "z7 z7 z7", None),
                row(FulouKezi, 2, "p0 p5 p5", None),
            ]
        );
    }

    #[test]
    fn a_zimo_five_does_not_take_the_red_five_away() {
        use HudiItem::*;
        assert_eq!(
            rows("m40556p234s789z66m5", Hule::Zimo),
            [
                row(Fudi, 20, "", None),
                row(Zimo, 2, "", None),
                row(Ankezi, 4, "m0 m5 m5", None),
                row(Jiangpai, 2, "z6 z6", None),
                row(Kanzhang, 2, "m4 m5 m6", Some(1)),
            ]
        );
    }

    fn hupai_of(h: &str, hule_kind: Hule, param: &HuleParam) -> Vec<(HupaiName, Value)> {
        hule(&shoupai(h), hule_kind, param).unwrap().unwrap().hupai
    }

    #[test]
    fn hule_without_hupai_is_no_hule() {
        let hule_kind = Hule::Rong(rong("z3", Relative::Next));
        assert_eq!(
            hule(&shoupai("m123p456s789m11z33"), hule_kind, &param()),
            Ok(None)
        );
        let p = param_with(&["z1"], lizhi(LizhiKind::Single, false, &["p9"]));
        let r = hule(&shoupai("m123p456s789m11z33*"), hule_kind, &p)
            .unwrap()
            .unwrap();
        assert_eq!(r.hupai, [(HupaiName::Lizhi, fanshu(1))]);
        assert_eq!((r.value(), r.defen), (total(1, 40), 1300));
    }

    #[test]
    fn tile_count_must_fit_the_hule() {
        let p = param();
        let rong_p5 = Hule::Rong(rong("p5", Relative::Next));
        let cases = [
            ("m234p456s789m66z1", Hule::Zimo),
            ("m234p456s789m66p55p5", rong_p5),
            ("m234p456s789z1", rong_p5),
            ("m234p456m66p555,s7-89,", Hule::Zimo),
        ];
        for (h, hule_kind) in cases {
            assert_eq!(
                hule(&shoupai(h), hule_kind, &p),
                Err(HuleError::PaiCount),
                "{h}"
            );
        }
        assert_eq!(
            hule(&shoupai("m234s789z11p55556"), rong_p5, &p),
            Err(HuleError::FifthPai)
        );
    }

    #[test]
    fn fulou_tiles_count_toward_the_fifth_tile() {
        let h = shoupai("m234s789z11p45,p555=");
        let p = param();
        assert_eq!(
            hule(&h, Hule::Rong(rong("p5", Relative::Next)), &p),
            Err(HuleError::FifthPai)
        );
        assert!(hule(&h, Hule::Rong(rong("p3", Relative::Next)), &p).is_ok());
    }

    #[test]
    fn open_tanyao_follows_the_rule() {
        let h = shoupai("m2366p345678,s2-34");
        let hule_kind = Hule::Rong(rong("m4", Relative::Next));
        let r = hule(&h, hule_kind, &param()).unwrap().unwrap();
        assert_eq!(r.hupai, [(HupaiName::Duanyaojiu, fanshu(1))]);
        let closed_only = HuleParam {
            rule: Rule {
                open_duanyao: false,
                ..Rule::default()
            },
            ..param()
        };
        assert_eq!(hule(&h, hule_kind, &closed_only), Ok(None));
    }

    #[test]
    fn only_the_rows_of_fulou_carry_their_fulou() {
        let hule_kind = Hule::Rong(rong("m1", Relative::Across));
        let result = hule(&shoupai("m23z55,p222=,z7777,s333-"), hule_kind, &param())
            .unwrap()
            .unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        let fulou: Vec<_> = hudi
            .rows()
            .iter()
            .map(|r| (r.item(), r.fulou().map(|m| m.to_string())))
            .filter(|(_, m)| m.is_some())
            .collect();
        assert_eq!(
            fulou,
            [
                (HudiItem::FulouKezi, Some("p222=".to_string())),
                (HudiItem::Ankezi, Some("z7777".to_string())),
                (HudiItem::FulouKezi, Some("s333-".to_string())),
            ]
        );
    }

    #[test]
    fn an_open_ron_without_fu_counts_thirty_from_a_total_of_twenty() {
        let hule_kind = Hule::Rong(rong("m2", Relative::Across));
        let result = hule(&shoupai("m34p456s678p88,m567-"), hule_kind, &param())
            .unwrap()
            .unwrap();
        let HuleDetail::Fanshu { hudi, .. } = result.detail else {
            panic!("役満");
        };
        assert_eq!((hudi.total(), hudi.fu().get()), (20, 30));
    }

    #[test]
    fn triplet_rows_say_whether_the_tile_is_a_terminal_or_honor() {
        let hule_kind = Hule::Rong(rong("z6", Relative::Across));
        let result = hule(&shoupai("m234s678s33z66,p222="), hule_kind, &param())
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
        let damanguan = HuleValue::Damanguan(Damanguan::from(DamanguanMultiple::Single));
        let r = |defen, fanshu, fu| (defen, total(fanshu, fu));
        assert!(outranks(r(8000, 2, 30), r(7700, 4, 30)));
        assert!(!outranks(r(7700, 4, 30), r(8000, 2, 30)));
        assert!(outranks(r(8000, 4, 30), r(8000, 3, 70)));
        assert!(outranks(r(8000, 4, 40), r(8000, 4, 30)));
        assert!(!outranks(r(8000, 4, 30), r(8000, 4, 30)));
        assert!(outranks((8000, damanguan), r(8000, 4, 30)));
        assert!(!outranks(r(8000, 4, 30), (8000, damanguan)));
        assert!(outranks((32000, damanguan), (32000, damanguan)));
    }

    #[test]
    fn situation_must_fit_the_shoupai() {
        let ura = ["p9"];
        let single = param_with(&["z1"], lizhi(LizhiKind::Single, false, &ura));
        let yifa = param_with(&["z1"], lizhi(LizhiKind::Single, true, &ura));
        let m4 = Hule::Rong(rong("m4", Relative::Next));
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
                Hule::Lingshang,
                &param(),
                HuleError::LingshangWithoutGang,
            ),
            (
                "m234p456s78z11s9*,z3333",
                Hule::Lingshang,
                &yifa,
                HuleError::YifaOnLingshang,
            ),
        ];
        for (h, hule_kind, p, err) in cases {
            assert_eq!(hule(&shoupai(h), hule_kind, p), Err(err), "{h}");
        }
    }

    #[test]
    fn hule_situations_give_their_hupai() {
        let p = param();
        assert_eq!(
            hupai_of("m234p456s78z11s9,z3333", Hule::Lingshang, &p),
            [
                (HupaiName::Lingshang, fanshu(1)),
                (HupaiName::Menqianqing, fanshu(1))
            ]
        );
        let m4 = rong("m4", Relative::Next);
        assert_eq!(
            hupai_of("m23p456s789m11z333", Hule::Qianggang(m4), &p),
            [(HupaiName::Qianggang, fanshu(1))]
        );
        assert_eq!(
            hupai_of("m23p456s789m11z333", Hule::Hedilaoyu(m4), &p),
            [(HupaiName::Haidi(Haidi::Hedilaoyu), fanshu(1))]
        );
        assert_eq!(
            hule(&shoupai("m23p456s789m11z333"), Hule::Rong(m4), &p),
            Ok(None)
        );
    }

    #[test]
    fn highest_reading_wins() {
        let h = shoupai("m22233344p234s66");
        let r = hule(&h, Hule::Rong(rong("m4", Relative::Prev)), &param())
            .unwrap()
            .unwrap();
        assert_eq!(
            r.hupai,
            [
                (HupaiName::Pinghu, fanshu(1)),
                (HupaiName::Duanyaojiu, fanshu(1)),
                (HupaiName::Yibeikou, fanshu(1))
            ]
        );
        assert_eq!((r.value(), r.defen), (total(3, 30), 3900));
        assert_eq!(r.fenpei, Seats::from([-3900, 3900, 0, 0]));
    }

    #[test]
    fn higher_reading_wins_among_hupai() {
        const RED: HupaiName =
            HupaiName::Fanpai(FanpaiKind::Sanyuanpai(crate::hupai::Sanyuanpai::Red));
        let cases: [(&str, &str, HanTable, u8, i32); 6] = [
            (
                "m223344p556677s8",
                "s8",
                &[(HupaiName::Duanyaojiu, 1), (HupaiName::Erbeikou, 3)],
                40,
                8000,
            ),
            (
                "m2234455p234s234",
                "m3",
                &[
                    (HupaiName::Duanyaojiu, 1),
                    (HupaiName::Yibeikou, 1),
                    (HupaiName::Sansetongshun, 2),
                ],
                40,
                8000,
            ),
            (
                "m111222333p8999",
                "p7",
                &[(HupaiName::Yibeikou, 1), (HupaiName::Chunquandaiyaojiu, 3)],
                40,
                8000,
            ),
            ("m12334p567z11z777", "m2", &[(RED, 1)], 50, 1600),
            (
                "m111222333p7899",
                "p9",
                &[
                    (HupaiName::Pinghu, 1),
                    (HupaiName::Yibeikou, 1),
                    (HupaiName::Chunquandaiyaojiu, 3),
                ],
                30,
                8000,
            ),
            (
                "s1112223335578",
                "s9",
                &[(HupaiName::Sananke, 2), (HupaiName::Qingyise, 6)],
                50,
                16000,
            ),
        ];
        for (h, pai, hupai, fu, defen) in cases {
            let r = hule(
                &shoupai(h),
                Hule::Rong(rong(pai, Relative::Across)),
                &param(),
            )
            .unwrap()
            .unwrap();
            let sum = hupai.iter().map(|(_, n)| n).sum();
            let hupai: Vec<_> = hupai.iter().map(|&(y, n)| (y, fanshu(n))).collect();
            assert_eq!(r.hupai, hupai, "{h}");
            assert_eq!((r.value(), r.defen), (total(sum, fu), defen), "{h}");
            assert_eq!(r.fenpei, Seats::from([0, defen, 0, -defen]), "{h}");
        }
    }

    #[test]
    fn qidui_have_25_fu() {
        let p = param_with(&["p9"], None);
        let hule_kind = Hule::Rong(rong("s8", Relative::Across));
        let r = hule(&shoupai("m115599p2233s8z22"), hule_kind, &p)
            .unwrap()
            .unwrap();
        assert_eq!((r.value(), r.defen), (total(2, 25), 1600));
        let r = hule(&shoupai("m2255p88s1166z3355"), Hule::Zimo, &p)
            .unwrap()
            .unwrap();
        assert_eq!((r.value(), r.defen), (total(3, 25), 3200));
    }

    #[test]
    fn situational_and_dora_hupai() {
        let p = param_with(&["z4", "m4"], lizhi(LizhiKind::Double, true, &["z7", "p1"]));
        let r = hule(&shoupai("m055p456s789z111z5z5*"), Hule::Haidimoyue, &p)
            .unwrap()
            .unwrap();
        assert_eq!(
            r.hupai,
            [
                (HupaiName::DoubleLizhi, fanshu(2)),
                (HupaiName::Yifa, fanshu(1)),
                (HupaiName::Haidi(Haidi::Haidimoyue), fanshu(1)),
                (HupaiName::Menqianqing, fanshu(1)),
                (
                    HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::East)),
                    fanshu(1)
                ),
                (HupaiName::Baopai, fanshu(6)),
                (HupaiName::Hongpai, fanshu(1)),
                (HupaiName::Fubaopai, fanshu(2)),
            ]
        );
        assert_eq!(r.value(), total(15, 40));
        assert_eq!(r.fenpei, Seats::from([-16000, 32000, -8000, -8000]));
    }

    fn n_mianzi(shoupai: &str, hulepai: &str) -> usize {
        let shoupai = Shoupai::from_notation(shoupai).unwrap();
        n_hule_mianzi(&shoupai, Pai::parse(hulepai).unwrap().kind())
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
        let hulepai = Pai::parse("m5").unwrap().kind();
        let mut counts = *shoupai.kind_counts();
        counts[hulepai] = counts[hulepai].checked_add(NPai::ONE).unwrap();
        assert_eq!(
            mianzi::hule_mianzi_yiban(&counts, &shoupai.fulou_list(), hulepai).len(),
            1
        );
        assert_eq!(n_hule_mianzi(&shoupai, hulepai), 2);
    }

    fn seats_param(rule: Rule, round: Feng, seat: Feng, baopai: &str) -> HuleParam {
        HuleParam::new(rule, round, seat, pai(&[baopai]), None, Jicun::default()).unwrap()
    }

    fn assert_scored(
        h: &str,
        hule_kind: Hule,
        param: &HuleParam,
        hupai: &[(HupaiName, u8)],
        value: (u8, u8),
        defen: i32,
        fenpei: [i32; 4],
    ) {
        let r = hule(&shoupai(h), hule_kind, param).unwrap().unwrap();
        let hupai: Vec<_> = hupai.iter().map(|&(y, n)| (y, fanshu(n))).collect();
        assert_eq!(r.hupai, hupai);
        assert_eq!((r.value(), r.defen), (total(value.0, value.1), defen));
        assert_eq!(r.fenpei, Seats::from(fenpei));
    }

    /// 点計算: 80符 1翻 親 ロン → 3900
    #[test]
    fn fu80_han1_dealer_ron() {
        assert_scored(
            "m22s888p34,z222+2,z4444",
            Hule::Rong(rong("p5", Relative::Across)),
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[(HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1)],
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
            Hule::Rong(rong("p5", Relative::Prev)),
            &seats_param(Rule::default(), Feng::South, Feng::South, "m6"),
            &[
                (HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1),
                (HupaiName::Fanpai(FanpaiKind::Menfeng(Feng::South)), 1),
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
            Hule::Zimo,
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[
                (HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1),
                (HupaiName::Fanpai(FanpaiKind::Menfeng(Feng::East)), 1),
                (HupaiName::Hunquandaiyaojiu, 1),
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
            Hule::Rong(rong("s9", Relative::Across)),
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[(HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1)],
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
            Hule::Rong(rong("s9", Relative::Prev)),
            &seats_param(Rule::default(), Feng::South, Feng::South, "m6"),
            &[
                (HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1),
                (HupaiName::Fanpai(FanpaiKind::Menfeng(Feng::South)), 1),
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
            Hule::Zimo,
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[
                (HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1),
                (
                    HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)),
                    1,
                ),
                (
                    HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Green)),
                    1,
                ),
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
            Hule::Rong(rong("s8", Relative::Across)),
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[(HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1)],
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
            Hule::Rong(rong("s8", Relative::Prev)),
            &seats_param(Rule::default(), Feng::South, Feng::South, "m6"),
            &[
                (HupaiName::Fanpai(FanpaiKind::Zhuangfeng(Feng::South)), 1),
                (HupaiName::Fanpai(FanpaiKind::Menfeng(Feng::South)), 1),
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
            Hule::Zimo,
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[(HupaiName::Menqianqing, 1), (HupaiName::Sananke, 2)],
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
            Hule::Rong(rong("z7", Relative::Across)),
            &seats_param(Rule::default(), Feng::East, Feng::East, "m6"),
            &[(
                HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Red)),
                1,
            )],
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
            Hule::Rong(rong("z7", Relative::Prev)),
            &seats_param(Rule::default(), Feng::South, Feng::South, "m6"),
            &[
                (
                    HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)),
                    1,
                ),
                (
                    HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::Red)),
                    1,
                ),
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
            Hule::Zimo,
            &seats_param(Rule::default(), Feng::South, Feng::East, "m6"),
            &[
                (
                    HupaiName::Fanpai(FanpaiKind::Sanyuanpai(Sanyuanpai::White)),
                    1,
                ),
                (HupaiName::Sangangzi, 2),
            ],
            (3, 110),
            12000,
            [12000, -4000, -4000, -4000],
        );
    }

    /// 門前ならOK
    #[test]
    fn closed_tanyao_is_a_hupai_without_open_tanyao() {
        assert_scored(
            "m22555p234777s78",
            Hule::Rong(rong("s6", Relative::Across)),
            &seats_param(
                Rule {
                    open_duanyao: false,
                    ..Rule::default()
                },
                Feng::East,
                Feng::South,
                "m6",
            ),
            &[(HupaiName::Duanyaojiu, 1)],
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
            Hule::Zimo,
            &seats_param(
                Rule {
                    round_up_mangan: true,
                    ..Rule::default()
                },
                Feng::South,
                Feng::East,
                "m6",
            ),
            &[
                (HupaiName::Menqianqing, 1),
                (HupaiName::Fanpai(FanpaiKind::Menfeng(Feng::East)), 1),
                (HupaiName::Yibeikou, 1),
            ],
            (3, 30),
            6000,
            [6000, -2000, -2000, -2000],
        );
    }

    /// 和了役: 喰い平和(役なし)
    #[test]
    fn an_open_pinfu_is_no_hule() {
        let param = seats_param(Rule::default(), Feng::East, Feng::South, "m6");
        let hule_kind = Hule::Rong(rong("p9", Relative::Across));
        assert_eq!(
            hule(&shoupai("z33m234456p78,s1-23"), hule_kind, &param),
            Ok(None)
        );
    }

    /// ドラ: ドラのみでの和了は不可
    #[test]
    fn dora_alone_is_no_hule() {
        let param = seats_param(Rule::default(), Feng::East, Feng::South, "m2");
        let hule_kind = Hule::Rong(rong("s3", Relative::Across));
        assert_eq!(
            hule(&shoupai("m344556s24678z66"), hule_kind, &param),
            Ok(None)
        );
    }
}
