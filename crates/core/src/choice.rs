//! ルールに従う選択肢。手牌とルールから、いま選べる操作を求める。

use crate::fulou::{Chi, Daiminkan, Kan, Peng, Relative};
use crate::hule::{Deposits, HuleParam, Riichi, RiichiKind, Ron, Win, hule, n_hule_mianzi};
use crate::rule::{RiichiAnkan, Rule};
use crate::seat::Wind;
use crate::shan::TilesLeft;
use crate::shoupai::{
    AfterZimo, Discard, DiscardFrom, DiscardKind, Shoupai, ShoupaiCounts, ShoupaiView, WaitingZimo,
    dapai_shoupai, gang_shoupai,
};
use crate::tile::{Honor, Tile, TileKind};
use crate::xiangting::{tingpai, xiangting};

/// 卓の槓の数。0〜4。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NGang(u8);

impl NGang {
    /// 槓の数の上限。
    pub const MAX: u8 = 4;

    /// `n` から槓の数を作る。`MAX` を超えれば `None`。
    pub fn new(n: u8) -> Option<NGang> {
        (n <= NGang::MAX).then_some(NGang(n))
    }

    /// 槓が1つもない。
    pub(crate) const ZERO: NGang = NGang(0);

    /// 槓を1つ増やす。上限に達していれば panic する。
    pub(crate) fn increment(self) -> NGang {
        assert!(!self.is_max(), "槓は4つまで");
        NGang(self.0 + 1)
    }

    /// 槓の数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    /// 上限に達しているか。
    pub fn is_max(self) -> bool {
        self.0 == NGang::MAX
    }
}

/// ロンできるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NengRong {
    /// ロンできる。
    Yes,
    /// フリテンで、ロンできない。
    Furiten,
}

/// 第一ツモか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Diyizimo {
    /// 誰も副露・カンをしていない、最初の1巡のツモ。
    Yes,
    /// それ以外。
    No,
}

/// 打牌の候補。ツモ牌か副露直後の牌がなければ `None`。
pub fn get_dapai(rule: &Rule, shoupai: &Shoupai) -> Option<Vec<Discard>> {
    match shoupai {
        Shoupai::AfterZimo(shoupai) => Some(shoupai.get_dapai()),
        Shoupai::AfterFulou(shoupai) => Some(shoupai.get_dapai(rule.kuikae)),
        Shoupai::WaitingZimo(_) => None,
    }
}

/// 上家の打牌 `tile` をチーする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_chi_mianzi(
    rule: &Rule,
    shoupai: &Shoupai,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
) -> Option<Vec<Chi>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let chis = shoupai.get_chi_mianzi(tile, from, rule.kuikae);
    Some(if paishu.is_empty() { Vec::new() } else { chis })
}

/// 他家の打牌 `tile` をポンする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_peng_mianzi(
    shoupai: &Shoupai,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
) -> Option<Vec<Peng>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let pengs = shoupai.get_peng_mianzi(tile, from);
    Some(if paishu.is_empty() { Vec::new() } else { pengs })
}

/// 他家の打牌 `tile` を大明槓する候補。ツモ牌か副露直後の牌があれば `None`。
/// 山が尽きているか、槓が上限に達していれば、候補はない。
pub fn get_daiminkan_mianzi(
    shoupai: &Shoupai,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
    n_gang: NGang,
) -> Option<Vec<Daiminkan>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let kans = shoupai.get_daiminkan_mianzi(tile, from);
    Some(if paishu.is_empty() || n_gang.is_max() {
        Vec::new()
    } else {
        kans
    })
}

/// ツモ牌のあとの加槓・暗槓の候補。ツモ牌がない、または副露の直後なら `None`。
/// 山が尽きているか、槓が上限に達していれば、候補はない。リーチ後の暗槓は、`rule.riichi_ankan` に従う。
pub fn get_gang_mianzi(
    rule: &Rule,
    shoupai: &Shoupai,
    paishu: TilesLeft,
    n_gang: NGang,
) -> Option<Vec<Kan>> {
    let Shoupai::AfterZimo(shoupai) = shoupai else {
        return None;
    };
    let kans = shoupai.get_gang_mianzi();
    let Some(&first) = kans.first() else {
        return Some(kans);
    };
    if shoupai.is_riichi() && !allows_riichi_ankan(rule, shoupai, first) {
        return Some(Vec::new());
    }
    Some(if paishu.is_empty() || n_gang.is_max() {
        Vec::new()
    } else {
        kans
    })
}

fn allows_riichi_ankan(rule: &Rule, shoupai: &AfterZimo, kan: Kan) -> bool {
    match rule.riichi_ankan {
        RiichiAnkan::Forbidden => false,
        RiichiAnkan::KeepShape => {
            hule_mianzi_total(&after_discarding_drawn(shoupai))
                <= hule_mianzi_total(&after_gang(shoupai, kan))
        }
        RiichiAnkan::KeepWaits => {
            let after_gang = after_gang(shoupai, kan);
            if xiangting(&after_gang).get() > 0 {
                return false;
            }
            tingpai(&after_discarding_drawn(shoupai)).len() <= tingpai(&after_gang).len()
        }
    }
}

fn after_discarding_drawn(shoupai: &AfterZimo) -> WaitingZimo {
    let drawn = Discard {
        tile: shoupai.zimo(),
        from: DiscardFrom::Drawn,
    };
    dapai_shoupai(shoupai.clone().into(), drawn, DiscardKind::Normal)
}

fn after_gang(shoupai: &AfterZimo, kan: Kan) -> WaitingZimo {
    gang_shoupai(shoupai.clone(), kan)
}

fn hule_mianzi_total(shoupai: &WaitingZimo) -> usize {
    tingpai(shoupai)
        .iter()
        .map(|tile| n_hule_mianzi(shoupai, tile.kind()))
        .sum()
}

pub(crate) fn is_tenpai(shoupai: &WaitingZimo) -> bool {
    xiangting(shoupai).get() == 0 && !tingpai(shoupai).is_empty()
}

fn after_discarding(shoupai: &Shoupai, discard: Discard) -> Option<WaitingZimo> {
    match shoupai {
        Shoupai::AfterZimo(_) | Shoupai::AfterFulou(_) => {
            Some(dapai_shoupai(shoupai.clone(), discard, DiscardKind::Normal))
        }
        Shoupai::WaitingZimo(_) => None,
    }
}

fn is_tenpai_after(shoupai: &Shoupai, discard: Discard) -> bool {
    after_discarding(shoupai, discard).is_some_and(|after| is_tenpai(&after))
}

fn can_declare_riichi(rule: &Rule, shoupai: &Shoupai, paishu: TilesLeft, defen: i32) -> bool {
    shoupai.has_drawn()
        && !shoupai.is_riichi()
        && shoupai.is_menqian()
        && (rule.riichi_without_draw || paishu.get() >= 4)
        && !(rule.end_on_bust && defen < 1000)
        && xiangting(shoupai).get() <= 0
}

/// リーチを宣言できる打牌の一覧。宣言できなければ空。
/// ツモ牌か副露直後の牌がないとき、リーチ中のとき、門前でないとき、ルールの条件（ツモ番・持ち点）を満たさないとき、聴牌でないときは空。
pub fn allow_lizhi(rule: &Rule, shoupai: &Shoupai, paishu: TilesLeft, defen: i32) -> Vec<Discard> {
    if !can_declare_riichi(rule, shoupai, paishu, defen) {
        return Vec::new();
    }
    get_dapai(rule, shoupai)
        .into_iter()
        .flatten()
        .filter(|&discard| is_tenpai_after(shoupai, discard))
        .collect()
}

/// 打牌 `discard` でリーチを宣言できるか。`discard` が手の内にない牌なら panic する。
pub fn allow_lizhi_with(
    rule: &Rule,
    shoupai: &Shoupai,
    discard: Discard,
    paishu: TilesLeft,
    defen: i32,
) -> bool {
    can_declare_riichi(rule, shoupai, paishu, defen) && is_tenpai_after(shoupai, discard)
}

/// 役の有無を調べるための、ドラ表示牌。役はドラに左右されないが、`HuleParam` が1枚以上を求める。
fn placeholder_indicator() -> Tile {
    Tile::plain(TileKind::Honor(Honor::East))
}

/// 和了できるか。和了形で、役があること。ロンは `neng_rong` が `NengRong::Yes` のときだけ。
/// ロンはツモ待ちの手牌でする。`win` が手牌に合わなければ panic する。
pub fn allow_hule(
    rule: &Rule,
    shoupai: &Shoupai,
    win: Win,
    zhuangfeng: Wind,
    menfeng: Wind,
    neng_rong: NengRong,
) -> bool {
    let ron = win.ron();
    if ron.is_some() && neng_rong == NengRong::Furiten {
        return false;
    }
    let complete = match (shoupai, ron) {
        (Shoupai::WaitingZimo(shoupai), Some(Ron { tile, .. })) => {
            Shoupai::from(shoupai.clone().zimo(tile))
        }
        (_, Some(_)) => panic!("ロンはツモ待ちの手牌でする"),
        (shoupai, None) => shoupai.clone(),
    };
    if xiangting(&complete).get() != -1 {
        return false;
    }
    let riichi = shoupai.is_riichi().then(|| Riichi {
        kind: RiichiKind::Single,
        ippatsu: false,
        ura_dora: if rule.ura_dora {
            vec![placeholder_indicator()]
        } else {
            Vec::new()
        },
    });
    let param = HuleParam::new(
        rule.clone(),
        zhuangfeng,
        menfeng,
        vec![placeholder_indicator()],
        riichi,
        Deposits::default(),
    )
    .expect("ドラ表示牌と裏ドラ表示牌の枚数がルールに合う");
    hule(shoupai, win, &param)
        .expect("和了の種類と場の条件が手牌に合う")
        .is_some()
}

/// 九種九牌で流局にできるか。
pub fn allow_pingju(rule: &Rule, shoupai: &Shoupai, diyizimo: Diyizimo) -> bool {
    if diyizimo == Diyizimo::No || !rule.abortive_draws || !matches!(shoupai, Shoupai::AfterZimo(_))
    {
        return false;
    }
    let counts = shoupai.kind_counts();
    TileKind::all()
        .filter(|&kind| kind.is_yaojiu() && counts[kind].get() > 0)
        .count()
        >= 9
}

/// ノーテン宣言できるか。最後の打牌のあとの、リーチしていない聴牌の手牌で、ルールがノーテン宣言を認めるとき。
pub fn allow_no_daopai(rule: &Rule, shoupai: &Shoupai, paishu: TilesLeft) -> bool {
    if !paishu.is_empty() || !rule.noten_declaration || shoupai.is_riichi() {
        return false;
    }
    match shoupai {
        Shoupai::WaitingZimo(shoupai) => is_tenpai(shoupai),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fulou::{Call, Fulou};
    use crate::rule::Kuikae;
    use crate::shoupai::fulou_shoupai;
    use crate::shoupai::testing::waiting_zimo;
    use crate::yaku::Heavenly;

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn paishu(n: u8) -> TilesLeft {
        TilesLeft::new(n).unwrap()
    }

    fn call(s: &str) -> Call {
        match Fulou::parse(s).unwrap() {
            Fulou::Chi(m) => Call::Chi(m),
            Fulou::Peng(m) => Call::Peng(m),
            Fulou::Daiminkan(m) => Call::Daiminkan(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn discard(s: &str) -> Discard {
        Discard {
            tile: tile(s),
            from: DiscardFrom::Hand,
        }
    }

    fn names(discards: &[Discard]) -> Vec<String> {
        discards
            .iter()
            .map(|d| match d.from {
                DiscardFrom::Hand => d.tile.to_string(),
                DiscardFrom::Drawn => format!("{}_", d.tile),
            })
            .collect()
    }

    fn melds<T: std::fmt::Display>(candidates: &[T]) -> Vec<String> {
        candidates.iter().map(T::to_string).collect()
    }

    fn kans(candidates: &[Kan]) -> Vec<String> {
        candidates
            .iter()
            .map(|&k| Fulou::from(k).to_string())
            .collect()
    }

    fn rule_with(f: impl FnOnce(&mut Rule)) -> Rule {
        let mut rule = Rule::default();
        f(&mut rule);
        rule
    }

    fn kuikae(level: Kuikae) -> Rule {
        rule_with(|r| r.kuikae = level)
    }

    fn n_gang(n: u8) -> NGang {
        NGang::new(n).unwrap()
    }

    #[test]
    fn n_gang_stops_at_four() {
        assert!(NGang::new(5).is_none());
        assert!(NGang::new(4).unwrap().is_max());
        assert!(!NGang::new(3).unwrap().is_max());
    }

    /// 喰い替えなし / 現物以外の喰い替えあり / 現物喰い替えもあり
    #[test]
    fn get_dapai_follows_kuikae() {
        let h = fulou_shoupai(waiting_zimo("m5678p567,z111=,s789-"), call("m0-67"));
        for (level, expected) in [
            (Kuikae::Forbidden, vec!["p5", "p6", "p7"]),
            (Kuikae::Suji, vec!["m8", "p5", "p6", "p7"]),
            (Kuikae::SujiAndGenbutsu, vec!["m5", "m8", "p5", "p6", "p7"]),
        ] {
            assert_eq!(names(&get_dapai(&kuikae(level), &h).unwrap()), expected);
        }
    }

    /// 喰い替えなし / 現物以外の喰い替えあり / 現物喰い替えもあり
    #[test]
    fn get_chi_mianzi_follows_kuikae() {
        let shoupai1 = shoupai("m1234,p456-,z111=,s789-");
        let shoupai2 = shoupai("m1123,p456-,z111=,s789-");
        for (level, expected1, expected2) in [
            (Kuikae::Forbidden, vec![], vec![]),
            (Kuikae::Suji, vec!["m1-23"], vec![]),
            (Kuikae::SujiAndGenbutsu, vec!["m1-23"], vec!["m1-23"]),
        ] {
            let rule = kuikae(level);
            let chis = |h: &Shoupai| {
                melds(&get_chi_mianzi(&rule, h, tile("m1"), Relative::Prev, paishu(1)).unwrap())
            };
            assert_eq!(chis(&shoupai1), expected1, "{level:?}");
            assert_eq!(chis(&shoupai2), expected2, "{level:?}");
        }
    }

    /// ハイテイは鳴けない
    #[test]
    fn get_chi_mianzi_needs_tiles_left() {
        let h = shoupai("m1234,p456-,z111=,s789-");
        let rule = kuikae(Kuikae::SujiAndGenbutsu);
        let chis = get_chi_mianzi(&rule, &h, tile("m1"), Relative::Prev, paishu(0));
        assert_eq!(chis, Some(Vec::new()));
    }

    /// ツモした状態でチーできない
    #[test]
    fn get_chi_mianzi_needs_no_drawn_tile() {
        let h = shoupai("m123p456s12789z123");
        let chis = get_chi_mianzi(&Rule::default(), &h, tile("s3"), Relative::Prev, paishu(1));
        assert_eq!(chis, None);
    }

    /// 喰い替えのためにポンできないケースはない
    #[test]
    fn get_peng_mianzi_ignores_kuikae() {
        let h = shoupai("m1112,p456-,z111=,s789-");
        let pengs = get_peng_mianzi(&h, tile("m1"), Relative::Next, paishu(1)).unwrap();
        assert_eq!(melds(&pengs), ["m111+"]);
    }

    /// ハイテイは鳴けない
    #[test]
    fn get_peng_mianzi_needs_tiles_left() {
        let h = shoupai("m1112,p456-,z111=,s789-");
        let pengs = get_peng_mianzi(&h, tile("m1"), Relative::Next, paishu(0));
        assert_eq!(pengs, Some(Vec::new()));
    }

    /// ツモした状態でポンできない
    #[test]
    fn get_peng_mianzi_needs_no_drawn_tile() {
        let h = shoupai("m123p456s11789z123");
        assert_eq!(
            get_peng_mianzi(&h, tile("s1"), Relative::Prev, paishu(1)),
            None
        );
    }

    /// リーチ後の暗槓なし / リーチ後の牌姿の変わる暗槓なし / リーチ後の待ちの変わる暗槓なし
    #[test]
    fn get_gang_mianzi_after_riichi_follows_the_rule() {
        let shoupai = [
            shoupai("m1112p456s789z111z1*"),
            shoupai("m1112p456s789z111m1*"),
            shoupai("m23p567s33345666s3*"),
            shoupai("s1113445678999s1*"),
            shoupai("m23s77789s7*,s5550,z6666"),
        ];
        let expected = [
            (
                RiichiAnkan::Forbidden,
                [vec![], vec![], vec![], vec![], vec![]],
            ),
            (
                RiichiAnkan::KeepShape,
                [vec!["z1111"], vec![], vec![], vec![], vec![]],
            ),
            (
                RiichiAnkan::KeepWaits,
                [vec!["z1111"], vec![], vec!["s3333"], vec!["s1111"], vec![]],
            ),
        ];
        for (level, expected) in expected {
            let rule = rule_with(|r| r.riichi_ankan = level);
            for (h, expected) in shoupai.iter().zip(expected) {
                let found = get_gang_mianzi(&rule, h, paishu(1), n_gang(0)).unwrap();
                assert_eq!(kans(&found), expected, "{level:?} {}", h.to_notation());
            }
        }
    }

    /// ハイテイはカンできない
    #[test]
    fn get_gang_mianzi_needs_tiles_left() {
        let rule = Rule::default();
        let own = shoupai("m1112p456s789z111z1");
        assert_eq!(
            get_gang_mianzi(&rule, &own, paishu(0), n_gang(0)),
            Some(Vec::new())
        );
        let other = shoupai("m1112p456s789z111");
        assert_eq!(
            get_daiminkan_mianzi(&other, tile("z1"), Relative::Across, paishu(0), n_gang(0)),
            Some(Vec::new())
        );
    }

    /// カンが4つ目に達していたら、これ以上カンできない
    #[test]
    fn get_gang_mianzi_stops_at_the_fourth_kan() {
        let rule = Rule::default();
        let own = shoupai("m1112p456s789z111z1");
        assert_eq!(
            kans(&get_gang_mianzi(&rule, &own, paishu(1), n_gang(3)).unwrap()),
            ["z1111"]
        );
        assert_eq!(
            get_gang_mianzi(&rule, &own, paishu(1), n_gang(4)),
            Some(Vec::new())
        );
        let other = shoupai("m1112p456s789z111");
        let daiminkan =
            |n| get_daiminkan_mianzi(&other, tile("z1"), Relative::Across, paishu(1), n_gang(n));
        assert_eq!(melds(&daiminkan(3).unwrap()), ["z1111="]);
        assert_eq!(daiminkan(4), Some(Vec::new()));
    }

    fn lizhi(rule: &Rule, notation: &str, paishu: u8, defen: i32) -> Vec<String> {
        names(&allow_lizhi(
            rule,
            &shoupai(notation),
            self::paishu(paishu),
            defen,
        ))
    }

    /// 打牌できない場合、リーチはできない
    #[test]
    fn allow_lizhi_needs_a_discard() {
        assert!(lizhi(&Rule::default(), "m123p456s789z1122", 70, 25000).is_empty());
    }

    /// すでにリーチしている場合、リーチはできない
    #[test]
    fn allow_lizhi_rejects_riichi_shoupai() {
        assert!(lizhi(&Rule::default(), "m123p456s789z11223*", 70, 25000).is_empty());
    }

    /// メンゼンでない場合、リーチはできない
    #[test]
    fn allow_lizhi_needs_menqian() {
        assert!(lizhi(&Rule::default(), "m123p456s789z23,z111=", 70, 25000).is_empty());
    }

    /// ツモ番がない場合、リーチはできない / ルールが許せばツモ番がなくてもリーチは可能
    #[test]
    fn allow_lizhi_needs_a_draw_left() {
        let h = shoupai("m123p456s789z11223");
        let z3 = Discard {
            tile: tile("z3"),
            from: DiscardFrom::Drawn,
        };
        assert!(!allow_lizhi_with(
            &Rule::default(),
            &h,
            z3,
            paishu(3),
            25000
        ));
        let rule = rule_with(|r| r.riichi_without_draw = true);
        assert!(allow_lizhi_with(&rule, &h, z3, paishu(3), 25000));
    }

    /// 持ち点が1000点に満たない場合、リーチはできない / トビなしなら持ち点が1000点に満たなくてもリーチは可能
    #[test]
    fn allow_lizhi_needs_points_when_bust_ends_the_game() {
        let h = shoupai("m123p456s789z11223");
        let z3 = Discard {
            tile: tile("z3"),
            from: DiscardFrom::Drawn,
        };
        assert!(!allow_lizhi_with(&Rule::default(), &h, z3, paishu(4), 900));
        let rule = rule_with(|r| r.end_on_bust = false);
        assert!(allow_lizhi_with(&rule, &h, z3, paishu(4), 900));
    }

    /// テンパイしていない場合、リーチはできない
    #[test]
    fn allow_lizhi_needs_tenpai() {
        assert!(lizhi(&Rule::default(), "m123p456s789z11234", 70, 25000).is_empty());
    }

    /// 形式テンパイと認められない牌姿でリーチはできない / 指定された打牌でリーチ可能な場合、真を返すこと / 指定された打牌でリーチできない場合、偽を返すこと
    #[test]
    fn allow_lizhi_with_checks_the_given_discard() {
        let h = shoupai("m123p456s789z11112");
        let rule = Rule::default();
        assert!(!allow_lizhi_with(
            &rule,
            &h,
            discard("z2"),
            paishu(70),
            25000
        ));
        assert!(allow_lizhi_with(
            &rule,
            &h,
            discard("z1"),
            paishu(70),
            25000
        ));
    }

    /// 打牌が指定されていない場合、リーチ可能な打牌一覧を返す
    #[test]
    fn allow_lizhi_lists_the_discards() {
        let rule = Rule::default();
        assert_eq!(lizhi(&rule, "m123p456s788z11122", 70, 25000), ["s7", "s8"]);
        assert_eq!(lizhi(&rule, "m123p456s789z11223", 70, 25000), ["z3_"]);
    }

    /// リーチ可能な打牌がない場合、false を返す
    #[test]
    fn allow_lizhi_is_empty_without_a_discard() {
        assert!(lizhi(&Rule::default(), "m11112344449999", 70, 25000).is_empty());
    }

    fn ron(s: &str, from: Relative) -> Win {
        Win::Ron(Ron {
            tile: tile(s),
            from,
        })
    }

    fn hule_allowed(
        rule: &Rule,
        notation: &str,
        win: Win,
        menfeng: Wind,
        neng_rong: NengRong,
    ) -> bool {
        allow_hule(
            rule,
            &shoupai(notation),
            win,
            Wind::East,
            menfeng,
            neng_rong,
        )
    }

    /// フリテンの場合、ロン和了できない
    /// ロンは、ツモ後の手牌ではできない
    #[test]
    #[should_panic(expected = "ロンはツモ待ちの手牌でする")]
    fn allow_hule_by_ron_needs_a_waiting_shoupai() {
        hule_allowed(
            &Rule::default(),
            "m123p456s789z11222",
            ron("z2", Relative::Next),
            Wind::East,
            NengRong::Yes,
        );
    }

    #[test]
    fn allow_hule_rejects_ron_when_furiten() {
        let win = ron("z1", Relative::Across);
        assert!(!hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            win,
            Wind::South,
            NengRong::Furiten
        ));
    }

    /// 和了形になっていない場合、和了できない
    #[test]
    fn allow_hule_needs_a_complete_shoupai() {
        assert!(!hule_allowed(
            &Rule::default(),
            "m123p456z11223,s789-",
            Win::Tsumo,
            Wind::South,
            NengRong::Yes
        ));
    }

    /// 役あり和了形の場合、和了できる / 役なし和了形の場合、和了できない
    #[test]
    fn allow_hule_needs_a_yaku() {
        let win = ron("z3", Relative::Next);
        let rule = Rule::default();
        assert!(hule_allowed(
            &rule,
            "m123p456s789z3377",
            win,
            Wind::West,
            NengRong::Yes
        ));
        assert!(!hule_allowed(
            &rule,
            "m123p456s789z3377",
            win,
            Wind::South,
            NengRong::Yes
        ));
    }

    /// クイタンなしの場合、クイタンでは和了できない
    #[test]
    fn allow_hule_follows_open_tanyao() {
        let win = ron("s6", Relative::Across);
        let rule = rule_with(|r| r.open_tanyao = false);
        assert!(!hule_allowed(
            &rule,
            "m22555p234s78,p777-",
            win,
            Wind::South,
            NengRong::Yes
        ));
    }

    /// ツモ和了
    #[test]
    fn allow_hule_by_tsumo() {
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456s789z33377",
            Win::Tsumo,
            Wind::South,
            NengRong::Furiten
        ));
    }

    /// ロン和了
    #[test]
    fn allow_hule_by_ron() {
        let win = ron("z1", Relative::Across);
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            win,
            Wind::South,
            NengRong::Yes
        ));
    }

    /// 河底（山が尽きたあと）でも、ロン和了できる
    #[test]
    fn allow_hule_by_ron_on_the_last_discard() {
        let win = Win::Houtei(Ron {
            tile: tile("z1"),
            from: Relative::Across,
        });
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            win,
            Wind::South,
            NengRong::Yes
        ));
    }

    fn riichi_hule_allowed(rule: &Rule, notation: &str, win: Win) -> bool {
        allow_hule(
            rule,
            &shoupai(notation),
            win,
            Wind::East,
            Wind::South,
            NengRong::Yes,
        )
    }

    /// リーチの役だけで和了できる（ダブルリーチ・裏ドラなしのルールでも）
    #[test]
    fn allow_hule_by_riichi() {
        let win = ron("z3", Relative::Next);
        let no_ura_dora = rule_with(|r| r.ura_dora = false);
        for rule in [Rule::default(), no_ura_dora] {
            assert!(riichi_hule_allowed(&rule, "m123p456s789z3377*", win));
        }
    }

    /// 嶺上開花・搶槓・天和・地和でも、和了できる
    #[test]
    fn allow_hule_by_special_wins() {
        let rule = Rule::default();
        let cases = [
            ("m123p456s789z77,z3333", Win::Rinshan, Wind::South),
            (
                "m123p456z1122,s789-",
                Win::Chankan(Ron {
                    tile: tile("z1"),
                    from: Relative::Across,
                }),
                Wind::South,
            ),
            (
                "m123p456s789z33377",
                Win::Heavenly(Heavenly::Tenhou),
                Wind::East,
            ),
            (
                "m123p456s789z33377",
                Win::Heavenly(Heavenly::Chiihou),
                Wind::South,
            ),
        ];
        for (notation, win, menfeng) in cases {
            assert!(
                hule_allowed(&rule, notation, win, menfeng, NengRong::Yes),
                "{win:?} {notation}"
            );
        }
    }

    fn pingju(rule: &Rule, notation: &str, diyizimo: Diyizimo) -> bool {
        allow_pingju(rule, &shoupai(notation), diyizimo)
    }

    /// 第一巡でない場合、九種九牌とならない
    #[test]
    fn allow_pingju_needs_the_first_turn() {
        assert!(!pingju(&Rule::default(), "m1234569z1234567", Diyizimo::No));
    }

    /// ツモ後でない場合、九種九牌とならない
    #[test]
    fn allow_pingju_needs_a_drawn_tile() {
        assert!(!pingju(&Rule::default(), "m123459z1234567", Diyizimo::Yes));
    }

    /// 途中流局なし場合、九種九牌とならない
    #[test]
    fn allow_pingju_follows_abortive_draws() {
        let rule = rule_with(|r| r.abortive_draws = false);
        assert!(!pingju(&rule, "m1234569z1234567", Diyizimo::Yes));
    }

    /// 八種九牌は流局にできない / 九種九牌
    #[test]
    fn allow_pingju_needs_nine_kinds() {
        assert!(!pingju(&Rule::default(), "m1234567z1234567", Diyizimo::Yes));
        assert!(pingju(&Rule::default(), "m1234569z1234567", Diyizimo::Yes));
    }

    fn no_daopai(rule: &Rule, notation: &str, paishu_n: u8) -> bool {
        allow_no_daopai(rule, &shoupai(notation), paishu(paishu_n))
    }

    fn declaring() -> Rule {
        rule_with(|r| r.noten_declaration = true)
    }

    /// 最終打牌以外はノーテン宣言できない
    #[test]
    fn allow_no_daopai_needs_the_last_discard() {
        assert!(!no_daopai(&declaring(), "m123p456z1122,s789-", 1));
        assert!(!no_daopai(&declaring(), "m123p456z11223,s789-", 0));
    }

    /// ノーテン宣言ありのルールでない場合、ノーテン宣言できない
    #[test]
    fn allow_no_daopai_follows_the_rule() {
        assert!(!no_daopai(&Rule::default(), "m123p456z1122,s789-", 0));
    }

    /// リーチしている場合、ノーテン宣言できない
    #[test]
    fn allow_no_daopai_rejects_riichi_shoupai() {
        assert!(!no_daopai(&declaring(), "m123p456p789z1122*", 0));
    }

    /// テンパイしていない場合、ノーテン宣言できない
    #[test]
    fn allow_no_daopai_needs_tenpai() {
        assert!(!no_daopai(&declaring(), "m123p456p789z1123", 0));
    }

    /// 形式テンパイと認められない牌姿の場合、ノーテン宣言できない
    #[test]
    fn allow_no_daopai_rejects_formal_tenpai_without_waits() {
        assert!(!no_daopai(&declaring(), "m123p456p789z1111", 0));
    }

    /// ノーテン宣言
    #[test]
    fn allow_no_daopai_declares() {
        assert!(no_daopai(&declaring(), "m123p456z1122,s789-", 0));
    }
}
