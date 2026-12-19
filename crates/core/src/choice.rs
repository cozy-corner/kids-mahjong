//! ルールに従う選択肢。手牌とルールから、いま選べる操作を求める。

use crate::hand::{AfterZimo, Discard, DiscardFrom, DiscardKind, Hand, WaitingZimo};
use crate::hule::{Deposits, HuleParam, Riichi, RiichiKind, Ron, Win, hule, hule_mianzi_count};
use crate::meld::{Chi, Daiminkan, Kan, Pon, Relative};
use crate::rule::{RiichiAnkan, Rule};
use crate::seat::Wind;
use crate::shan::TilesLeft;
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
pub fn get_dapai(rule: &Rule, hand: &Hand) -> Option<Vec<Discard>> {
    match hand {
        Hand::AfterZimo(hand) => Some(hand.get_dapai()),
        Hand::AfterFulou(hand) => Some(hand.get_dapai(rule.kuikae)),
        Hand::WaitingZimo(_) => None,
    }
}

/// 上家の打牌 `tile` をチーする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_chi_mianzi(
    rule: &Rule,
    hand: &Hand,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
) -> Option<Vec<Chi>> {
    let Hand::WaitingZimo(hand) = hand else {
        return None;
    };
    let chis = hand.get_chi_mianzi(tile, from, rule.kuikae);
    Some(if paishu.is_empty() { Vec::new() } else { chis })
}

/// 他家の打牌 `tile` をポンする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_peng_mianzi(
    hand: &Hand,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
) -> Option<Vec<Pon>> {
    let Hand::WaitingZimo(hand) = hand else {
        return None;
    };
    let pons = hand.get_peng_mianzi(tile, from);
    Some(if paishu.is_empty() { Vec::new() } else { pons })
}

/// 他家の打牌 `tile` を大明槓する候補。ツモ牌か副露直後の牌があれば `None`。
/// 山が尽きているか、槓が上限に達していれば、候補はない。
pub fn get_daiminkan_mianzi(
    hand: &Hand,
    tile: Tile,
    from: Relative,
    paishu: TilesLeft,
    n_gang: NGang,
) -> Option<Vec<Daiminkan>> {
    let Hand::WaitingZimo(hand) = hand else {
        return None;
    };
    let kans = hand.get_daiminkan_mianzi(tile, from);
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
    hand: &Hand,
    paishu: TilesLeft,
    n_gang: NGang,
) -> Option<Vec<Kan>> {
    let Hand::AfterZimo(hand) = hand else {
        return None;
    };
    let kans = hand.get_gang_mianzi();
    let Some(&first) = kans.first() else {
        return Some(kans);
    };
    if hand.is_riichi() && !allows_riichi_ankan(rule, hand, first) {
        return Some(Vec::new());
    }
    Some(if paishu.is_empty() || n_gang.is_max() {
        Vec::new()
    } else {
        kans
    })
}

fn allows_riichi_ankan(rule: &Rule, hand: &AfterZimo, kan: Kan) -> bool {
    match rule.riichi_ankan {
        RiichiAnkan::Forbidden => false,
        RiichiAnkan::KeepShape => {
            hule_mianzi_total(&after_discarding_drawn(hand))
                <= hule_mianzi_total(&after_gang(hand, kan))
        }
        RiichiAnkan::KeepWaits => {
            let after_gang = after_gang(hand, kan);
            if xiangting(&after_gang).get() > 0 {
                return false;
            }
            tingpai(&after_discarding_drawn(hand)).len() <= tingpai(&after_gang).len()
        }
    }
}

fn after_discarding_drawn(hand: &AfterZimo) -> WaitingZimo {
    let drawn = Discard {
        tile: hand.zimo(),
        from: DiscardFrom::Drawn,
    };
    hand.clone().dapai(drawn, DiscardKind::Normal)
}

fn after_gang(hand: &AfterZimo, kan: Kan) -> WaitingZimo {
    hand.clone().gang(kan)
}

fn hule_mianzi_total(hand: &WaitingZimo) -> usize {
    tingpai(hand)
        .iter()
        .map(|tile| hule_mianzi_count(hand, tile.kind()))
        .sum()
}

pub(crate) fn is_tenpai(hand: &WaitingZimo) -> bool {
    xiangting(hand).get() == 0 && !tingpai(hand).is_empty()
}

fn after_discarding(hand: &Hand, discard: Discard) -> Option<WaitingZimo> {
    match hand {
        Hand::AfterZimo(hand) => Some(hand.clone().dapai(discard, DiscardKind::Normal)),
        Hand::AfterFulou(hand) => Some(hand.clone().dapai(discard, DiscardKind::Normal)),
        Hand::WaitingZimo(_) => None,
    }
}

fn is_tenpai_after(hand: &Hand, discard: Discard) -> bool {
    after_discarding(hand, discard).is_some_and(|after| is_tenpai(&after))
}

fn can_declare_riichi(rule: &Rule, hand: &Hand, paishu: TilesLeft, defen: i32) -> bool {
    hand.has_drawn()
        && !hand.is_riichi()
        && hand.is_menqian()
        && (rule.riichi_without_draw || paishu.get() >= 4)
        && !(rule.end_on_bust && defen < 1000)
        && xiangting(hand).get() <= 0
}

/// リーチを宣言できる打牌の一覧。宣言できなければ空。
/// ツモ牌か副露直後の牌がないとき、リーチ中のとき、門前でないとき、ルールの条件（ツモ番・持ち点）を満たさないとき、聴牌でないときは空。
pub fn allow_lizhi(rule: &Rule, hand: &Hand, paishu: TilesLeft, defen: i32) -> Vec<Discard> {
    if !can_declare_riichi(rule, hand, paishu, defen) {
        return Vec::new();
    }
    get_dapai(rule, hand)
        .into_iter()
        .flatten()
        .filter(|&discard| is_tenpai_after(hand, discard))
        .collect()
}

/// 打牌 `discard` でリーチを宣言できるか。`discard` が手の内にない牌なら panic する。
pub fn allow_lizhi_with(
    rule: &Rule,
    hand: &Hand,
    discard: Discard,
    paishu: TilesLeft,
    defen: i32,
) -> bool {
    can_declare_riichi(rule, hand, paishu, defen) && is_tenpai_after(hand, discard)
}

/// 役の有無を調べるための、ドラ表示牌。役はドラに左右されないが、`HuleParam` が1枚以上を求める。
fn placeholder_indicator() -> Tile {
    Tile::plain(TileKind::Honor(Honor::East))
}

/// 和了できるか。和了形で、役があること。ロンは `neng_rong` が `NengRong::Yes` のときだけ。
/// `riichi` は、手牌のリーチと同じ種類を渡す。ロンはツモ待ちの手牌でする。`win` と `riichi` が手牌に合わなければ panic する。
pub fn allow_hule(
    rule: &Rule,
    hand: &Hand,
    win: Win,
    zhuangfeng: Wind,
    menfeng: Wind,
    riichi: Option<RiichiKind>,
    neng_rong: NengRong,
) -> bool {
    let ron = win.ron();
    if ron.is_some() && neng_rong == NengRong::Furiten {
        return false;
    }
    let complete = match (hand, ron) {
        (Hand::WaitingZimo(hand), Some(Ron { tile, .. })) => Hand::from(hand.clone().zimo(tile)),
        (_, Some(_)) => panic!("ロンはツモ待ちの手牌でする"),
        (hand, None) => hand.clone(),
    };
    if xiangting(&complete).get() != -1 {
        return false;
    }
    let riichi = riichi.map(|kind| Riichi {
        kind,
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
    hule(hand, win, &param)
        .expect("和了の種類と場の条件が手牌に合う")
        .is_some()
}

/// 九種九牌で流局にできるか。
pub fn allow_pingju(rule: &Rule, hand: &Hand, diyizimo: Diyizimo) -> bool {
    if diyizimo == Diyizimo::No || !rule.abortive_draws || !matches!(hand, Hand::AfterZimo(_)) {
        return false;
    }
    let counts = hand.kind_counts();
    TileKind::all()
        .filter(|&kind| kind.is_yaojiu() && counts[kind].get() > 0)
        .count()
        >= 9
}

/// ノーテン宣言できるか。最後の打牌のあとの、リーチしていない聴牌の手牌で、ルールがノーテン宣言を認めるとき。
pub fn allow_no_daopai(rule: &Rule, hand: &Hand, paishu: TilesLeft) -> bool {
    if !paishu.is_empty() || !rule.noten_declaration || hand.is_riichi() {
        return false;
    }
    match hand {
        Hand::WaitingZimo(hand) => is_tenpai(hand),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::testing::waiting_zimo;
    use crate::meld::{Call, Meld};
    use crate::rule::Kuikae;
    use crate::yaku::Heavenly;

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn paishu(n: u8) -> TilesLeft {
        TilesLeft::new(n).unwrap()
    }

    fn call(s: &str) -> Call {
        match Meld::parse(s).unwrap() {
            Meld::Chi(m) => Call::Chi(m),
            Meld::Pon(m) => Call::Pon(m),
            Meld::Daiminkan(m) => Call::Daiminkan(m),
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
            .map(|&k| Meld::from(k).to_string())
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
        let h = waiting_zimo("m5678p567,z111=,s789-").fulou(call("m0-67"));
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
        let hand1 = hand("m1234,p456-,z111=,s789-");
        let hand2 = hand("m1123,p456-,z111=,s789-");
        for (level, expected1, expected2) in [
            (Kuikae::Forbidden, vec![], vec![]),
            (Kuikae::Suji, vec!["m1-23"], vec![]),
            (Kuikae::SujiAndGenbutsu, vec!["m1-23"], vec!["m1-23"]),
        ] {
            let rule = kuikae(level);
            let chis = |h: &Hand| {
                melds(&get_chi_mianzi(&rule, h, tile("m1"), Relative::Prev, paishu(1)).unwrap())
            };
            assert_eq!(chis(&hand1), expected1, "{level:?}");
            assert_eq!(chis(&hand2), expected2, "{level:?}");
        }
    }

    /// ハイテイは鳴けない
    #[test]
    fn get_chi_mianzi_needs_tiles_left() {
        let h = hand("m1234,p456-,z111=,s789-");
        let rule = kuikae(Kuikae::SujiAndGenbutsu);
        let chis = get_chi_mianzi(&rule, &h, tile("m1"), Relative::Prev, paishu(0));
        assert_eq!(chis, Some(Vec::new()));
    }

    /// ツモした状態でチーできない
    #[test]
    fn get_chi_mianzi_needs_no_drawn_tile() {
        let h = hand("m123p456s12789z123");
        let chis = get_chi_mianzi(&Rule::default(), &h, tile("s3"), Relative::Prev, paishu(1));
        assert_eq!(chis, None);
    }

    /// 喰い替えのためにポンできないケースはない
    #[test]
    fn get_peng_mianzi_ignores_kuikae() {
        let h = hand("m1112,p456-,z111=,s789-");
        let pons = get_peng_mianzi(&h, tile("m1"), Relative::Next, paishu(1)).unwrap();
        assert_eq!(melds(&pons), ["m111+"]);
    }

    /// ハイテイは鳴けない
    #[test]
    fn get_peng_mianzi_needs_tiles_left() {
        let h = hand("m1112,p456-,z111=,s789-");
        let pons = get_peng_mianzi(&h, tile("m1"), Relative::Next, paishu(0));
        assert_eq!(pons, Some(Vec::new()));
    }

    /// ツモした状態でポンできない
    #[test]
    fn get_peng_mianzi_needs_no_drawn_tile() {
        let h = hand("m123p456s11789z123");
        assert_eq!(
            get_peng_mianzi(&h, tile("s1"), Relative::Prev, paishu(1)),
            None
        );
    }

    /// リーチ後の暗槓なし / リーチ後の牌姿の変わる暗槓なし / リーチ後の待ちの変わる暗槓なし
    #[test]
    fn get_gang_mianzi_after_riichi_follows_the_rule() {
        let hands = [
            hand("m1112p456s789z111z1*"),
            hand("m1112p456s789z111m1*"),
            hand("m23p567s33345666s3*"),
            hand("s1113445678999s1*"),
            hand("m23s77789s7*,s5550,z6666"),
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
            for (h, expected) in hands.iter().zip(expected) {
                let found = get_gang_mianzi(&rule, h, paishu(1), n_gang(0)).unwrap();
                assert_eq!(kans(&found), expected, "{level:?} {}", h.to_notation());
            }
        }
    }

    /// ハイテイはカンできない
    #[test]
    fn get_gang_mianzi_needs_tiles_left() {
        let rule = Rule::default();
        let own = hand("m1112p456s789z111z1");
        assert_eq!(
            get_gang_mianzi(&rule, &own, paishu(0), n_gang(0)),
            Some(Vec::new())
        );
        let other = hand("m1112p456s789z111");
        assert_eq!(
            get_daiminkan_mianzi(&other, tile("z1"), Relative::Across, paishu(0), n_gang(0)),
            Some(Vec::new())
        );
    }

    /// カンが4つ目に達していたら、これ以上カンできない
    #[test]
    fn get_gang_mianzi_stops_at_the_fourth_kan() {
        let rule = Rule::default();
        let own = hand("m1112p456s789z111z1");
        assert_eq!(
            kans(&get_gang_mianzi(&rule, &own, paishu(1), n_gang(3)).unwrap()),
            ["z1111"]
        );
        assert_eq!(
            get_gang_mianzi(&rule, &own, paishu(1), n_gang(4)),
            Some(Vec::new())
        );
        let other = hand("m1112p456s789z111");
        let daiminkan =
            |n| get_daiminkan_mianzi(&other, tile("z1"), Relative::Across, paishu(1), n_gang(n));
        assert_eq!(melds(&daiminkan(3).unwrap()), ["z1111="]);
        assert_eq!(daiminkan(4), Some(Vec::new()));
    }

    fn lizhi(rule: &Rule, notation: &str, paishu: u8, defen: i32) -> Vec<String> {
        names(&allow_lizhi(
            rule,
            &hand(notation),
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
    fn allow_lizhi_rejects_riichi_hands() {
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
        let h = hand("m123p456s789z11223");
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
        let h = hand("m123p456s789z11223");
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
        let h = hand("m123p456s789z11112");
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
            &hand(notation),
            win,
            Wind::East,
            menfeng,
            None,
            neng_rong,
        )
    }

    /// フリテンの場合、ロン和了できない
    /// ロンは、ツモ後の手牌ではできない
    #[test]
    #[should_panic(expected = "ロンはツモ待ちの手牌でする")]
    fn allow_hule_by_ron_needs_a_waiting_hand() {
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
    fn allow_hule_needs_a_complete_hand() {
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

    fn riichi_hule_allowed(rule: &Rule, notation: &str, win: Win, riichi: RiichiKind) -> bool {
        allow_hule(
            rule,
            &hand(notation),
            win,
            Wind::East,
            Wind::South,
            Some(riichi),
            NengRong::Yes,
        )
    }

    /// リーチの役だけで和了できる（ダブルリーチ・裏ドラなしのルールでも）
    #[test]
    fn allow_hule_by_riichi() {
        let win = ron("z3", Relative::Next);
        let no_ura_dora = rule_with(|r| r.ura_dora = false);
        for rule in [Rule::default(), no_ura_dora] {
            for kind in [RiichiKind::Single, RiichiKind::Double] {
                assert!(riichi_hule_allowed(&rule, "m123p456s789z3377*", win, kind));
            }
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
        allow_pingju(rule, &hand(notation), diyizimo)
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
        allow_no_daopai(rule, &hand(notation), paishu(paishu_n))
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
    fn allow_no_daopai_rejects_riichi_hands() {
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
