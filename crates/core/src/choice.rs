//! ルールに従う選択肢。手牌とルールから、いま選べる操作を求める。

mod dapai;

pub(crate) use dapai::{DapaiResult, try_dapai};

use crate::fulou::{Chi, Daminggang, Gang, Peng, Relative};
use crate::hule::{Hule, HuleParam, Jicun, Lizhi, LizhiKind, Rong, hule, n_hule_mianzi};
use crate::pai::{Pai, PaiKind, Zipai};
use crate::rule::{LizhiAngang, Rule};
use crate::seat::Feng;
use crate::shan::Paishu;
use crate::shoupai::{
    AfterZimo, Dapai, DapaiKind, Shoupai, ShoupaiCounts, ShoupaiView, WaitingZimo, dapai_shoupai,
    gang_shoupai,
};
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
pub fn get_dapai(rule: &Rule, shoupai: &Shoupai) -> Option<Vec<Dapai>> {
    match shoupai {
        Shoupai::AfterZimo(shoupai) => Some(shoupai.get_dapai()),
        Shoupai::AfterFulou(shoupai) => Some(shoupai.get_dapai(rule.kuikae)),
        Shoupai::WaitingZimo(_) => None,
    }
}

/// 上家の打牌 `pai` をチーする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_chi_mianzi(
    rule: &Rule,
    shoupai: &Shoupai,
    pai: Pai,
    from: Relative,
    paishu: Paishu,
) -> Option<Vec<Chi>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let chis = shoupai.get_chi_mianzi(pai, from, rule.kuikae);
    Some(if paishu.is_empty() { Vec::new() } else { chis })
}

/// 他家の打牌 `pai` をポンする候補。ツモ牌か副露直後の牌があれば `None`。山が尽きていれば、候補はない。
pub fn get_peng_mianzi(
    shoupai: &Shoupai,
    pai: Pai,
    from: Relative,
    paishu: Paishu,
) -> Option<Vec<Peng>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let pengs = shoupai.get_peng_mianzi(pai, from);
    Some(if paishu.is_empty() { Vec::new() } else { pengs })
}

/// 他家の打牌 `pai` を大明槓する候補。ツモ牌か副露直後の牌があれば `None`。
/// 山が尽きているか、槓が上限に達していれば、候補はない。
pub fn get_daminggang_mianzi(
    shoupai: &Shoupai,
    pai: Pai,
    from: Relative,
    paishu: Paishu,
    n_gang: NGang,
) -> Option<Vec<Daminggang>> {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        return None;
    };
    let mianzi = shoupai.get_daminggang_mianzi(pai, from);
    Some(if paishu.is_empty() || n_gang.is_max() {
        Vec::new()
    } else {
        mianzi
    })
}

/// ツモ牌のあとの加槓・暗槓の候補。ツモ牌がない、または副露の直後なら `None`。
/// 山が尽きているか、槓が上限に達していれば、候補はない。リーチ後の暗槓は、`rule.lizhi_angang` に従う。
pub fn get_gang_mianzi(
    rule: &Rule,
    shoupai: &Shoupai,
    paishu: Paishu,
    n_gang: NGang,
) -> Option<Vec<Gang>> {
    let Shoupai::AfterZimo(shoupai) = shoupai else {
        return None;
    };
    let mianzi = shoupai.get_gang_mianzi();
    let Some(&first) = mianzi.first() else {
        return Some(mianzi);
    };
    if shoupai.is_lizhi() && !allows_lizhi_angang(rule, shoupai, first) {
        return Some(Vec::new());
    }
    Some(if paishu.is_empty() || n_gang.is_max() {
        Vec::new()
    } else {
        mianzi
    })
}

fn allows_lizhi_angang(rule: &Rule, shoupai: &AfterZimo, gang: Gang) -> bool {
    match rule.lizhi_angang {
        LizhiAngang::Forbidden => false,
        LizhiAngang::KeepShape => {
            hule_mianzi_total(&after_moqie(shoupai))
                <= hule_mianzi_total(&after_gang(shoupai, gang))
        }
        LizhiAngang::KeepWaits => {
            let after_gang = after_gang(shoupai, gang);
            if xiangting(&after_gang).get() > 0 {
                return false;
            }
            tingpai(&after_moqie(shoupai)).len() <= tingpai(&after_gang).len()
        }
    }
}

fn after_moqie(shoupai: &AfterZimo) -> WaitingZimo {
    shoupai.clone().moqie()
}

fn after_gang(shoupai: &AfterZimo, gang: Gang) -> WaitingZimo {
    gang_shoupai(shoupai.clone(), gang)
}

fn hule_mianzi_total(shoupai: &WaitingZimo) -> usize {
    tingpai(shoupai)
        .iter()
        .map(|pai| n_hule_mianzi(shoupai, pai.kind()))
        .sum()
}

pub(crate) fn is_tingpai(shoupai: &WaitingZimo) -> bool {
    xiangting(shoupai).get() == 0 && !tingpai(shoupai).is_empty()
}

fn after_dapai(shoupai: &Shoupai, dapai: Dapai) -> Option<WaitingZimo> {
    match shoupai {
        Shoupai::AfterZimo(_) | Shoupai::AfterFulou(_) => {
            Some(dapai_shoupai(shoupai.clone(), dapai, DapaiKind::Normal))
        }
        Shoupai::WaitingZimo(_) => None,
    }
}

fn is_tingpai_after(shoupai: &Shoupai, dapai: Dapai) -> bool {
    after_dapai(shoupai, dapai).is_some_and(|after| is_tingpai(&after))
}

fn can_declare_lizhi(rule: &Rule, shoupai: &Shoupai, paishu: Paishu, defen: i32) -> bool {
    shoupai.has_zimo_state()
        && !shoupai.is_lizhi()
        && shoupai.is_menqian()
        && (rule.lizhi_without_draw || paishu.get() >= 4)
        && !(rule.end_on_bust && defen < 1000)
        && xiangting(shoupai).get() <= 0
}

/// リーチを宣言できる打牌の一覧。宣言できなければ空。
/// ツモ牌か副露直後の牌がないとき、リーチ中のとき、門前でないとき、ルールの条件（ツモ番・持ち点）を満たさないとき、聴牌でないときは空。
pub fn allow_lizhi(rule: &Rule, shoupai: &Shoupai, paishu: Paishu, defen: i32) -> Vec<Dapai> {
    if !can_declare_lizhi(rule, shoupai, paishu, defen) {
        return Vec::new();
    }
    get_dapai(rule, shoupai)
        .into_iter()
        .flatten()
        .filter(|&dapai| is_tingpai_after(shoupai, dapai))
        .collect()
}

/// 打牌 `dapai` でリーチを宣言できるか。`dapai` が手牌に合わなければ panic する。
pub fn allow_lizhi_with(
    rule: &Rule,
    shoupai: &Shoupai,
    dapai: Dapai,
    paishu: Paishu,
    defen: i32,
) -> bool {
    can_declare_lizhi(rule, shoupai, paishu, defen) && is_tingpai_after(shoupai, dapai)
}

/// 役の有無を調べるための、ドラ表示牌。役はドラに左右されないが、`HuleParam` が1枚以上を求める。
fn placeholder_baopai() -> Pai {
    Pai::plain(PaiKind::Zipai(Zipai::East))
}

/// 和了できるか。和了形で、役があること。ロンは `neng_rong` が `NengRong::Yes` のときだけ。
/// ロンはツモ待ちの手牌でする。`hule_kind` が手牌に合わなければ panic する。
pub fn allow_hule(
    rule: &Rule,
    shoupai: &Shoupai,
    hule_kind: Hule,
    zhuangfeng: Feng,
    menfeng: Feng,
    neng_rong: NengRong,
) -> bool {
    let rong = hule_kind.rong();
    if rong.is_some() && neng_rong == NengRong::Furiten {
        return false;
    }
    let complete = match (shoupai, rong) {
        (Shoupai::WaitingZimo(shoupai), Some(Rong { pai, .. })) => {
            Shoupai::from(shoupai.clone().zimo(pai))
        }
        (_, Some(_)) => panic!("ロンはツモ待ちの手牌でする"),
        (shoupai, None) => shoupai.clone(),
    };
    if xiangting(&complete).get() != -1 {
        return false;
    }
    let lizhi = shoupai.is_lizhi().then(|| Lizhi {
        kind: LizhiKind::Single,
        yifa: false,
        fubaopai: if rule.fubaopai {
            vec![placeholder_baopai()]
        } else {
            Vec::new()
        },
    });
    let param = HuleParam::new(
        rule.clone(),
        zhuangfeng,
        menfeng,
        vec![placeholder_baopai()],
        lizhi,
        Jicun::default(),
    )
    .expect("ドラ表示牌と裏ドラ表示牌の枚数がルールに合う");
    hule(shoupai, hule_kind, &param)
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
    PaiKind::all()
        .filter(|&kind| kind.is_yaojiu() && counts[kind].get() > 0)
        .count()
        >= 9
}

/// ノーテン宣言できるか。最後の打牌のあとの、リーチしていない聴牌の手牌で、ルールがノーテン宣言を認めるとき。
pub fn allow_no_daopai(rule: &Rule, shoupai: &Shoupai, paishu: Paishu) -> bool {
    if !paishu.is_empty() || !rule.noten_declaration || shoupai.is_lizhi() {
        return false;
    }
    match shoupai {
        Shoupai::WaitingZimo(shoupai) => is_tingpai(shoupai),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fulou::{Fulou, FulouMianzi};
    use crate::hupai::Tianhu;
    use crate::rule::Kuikae;
    use crate::shoupai::DapaiFrom;
    use crate::shoupai::fulou_shoupai;
    use crate::shoupai::testing::waiting_zimo;

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    fn paishu(n: u8) -> Paishu {
        Paishu::new(n).unwrap()
    }

    fn fulou_mianzi(s: &str) -> FulouMianzi {
        match Fulou::parse(s).unwrap() {
            Fulou::Chi(m) => FulouMianzi::Chi(m),
            Fulou::Peng(m) => FulouMianzi::Peng(m),
            Fulou::Daminggang(m) => FulouMianzi::Daminggang(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn dapai_of(s: &str) -> Dapai {
        Dapai {
            pai: pai(s),
            from: DapaiFrom::Shouqie,
        }
    }

    fn names(dapai: &[Dapai]) -> Vec<String> {
        dapai
            .iter()
            .map(|d| match d.from {
                DapaiFrom::Shouqie => d.pai.to_string(),
                DapaiFrom::Moqie => format!("{}_", d.pai),
            })
            .collect()
    }

    fn mianzi<T: std::fmt::Display>(candidates: &[T]) -> Vec<String> {
        candidates.iter().map(T::to_string).collect()
    }

    fn gangs(candidates: &[Gang]) -> Vec<String> {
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
        let h = fulou_shoupai(waiting_zimo("m5678p567,z111=,s789-"), fulou_mianzi("m0-67"));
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
                mianzi(&get_chi_mianzi(&rule, h, pai("m1"), Relative::Prev, paishu(1)).unwrap())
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
        let chis = get_chi_mianzi(&rule, &h, pai("m1"), Relative::Prev, paishu(0));
        assert_eq!(chis, Some(Vec::new()));
    }

    /// ツモした状態でチーできない
    #[test]
    fn get_chi_mianzi_needs_no_zimo_pai() {
        let h = shoupai("m123p456s12789z123");
        let chis = get_chi_mianzi(&Rule::default(), &h, pai("s3"), Relative::Prev, paishu(1));
        assert_eq!(chis, None);
    }

    /// 喰い替えのためにポンできないケースはない
    #[test]
    fn get_peng_mianzi_ignores_kuikae() {
        let h = shoupai("m1112,p456-,z111=,s789-");
        let pengs = get_peng_mianzi(&h, pai("m1"), Relative::Next, paishu(1)).unwrap();
        assert_eq!(mianzi(&pengs), ["m111+"]);
    }

    /// ハイテイは鳴けない
    #[test]
    fn get_peng_mianzi_needs_tiles_left() {
        let h = shoupai("m1112,p456-,z111=,s789-");
        let pengs = get_peng_mianzi(&h, pai("m1"), Relative::Next, paishu(0));
        assert_eq!(pengs, Some(Vec::new()));
    }

    /// ツモした状態でポンできない
    #[test]
    fn get_peng_mianzi_needs_no_zimo_pai() {
        let h = shoupai("m123p456s11789z123");
        assert_eq!(
            get_peng_mianzi(&h, pai("s1"), Relative::Prev, paishu(1)),
            None
        );
    }

    /// リーチ後の暗槓なし / リーチ後の牌姿の変わる暗槓なし / リーチ後の待ちの変わる暗槓なし
    #[test]
    fn get_gang_mianzi_after_lizhi_follows_the_rule() {
        let cases = [
            shoupai("m1112p456s789z111z1*"),
            shoupai("m1112p456s789z111m1*"),
            shoupai("m23p567s33345666s3*"),
            shoupai("s1113445678999s1*"),
            shoupai("m23s77789s7*,s5550,z6666"),
        ];
        let expected = [
            (
                LizhiAngang::Forbidden,
                [vec![], vec![], vec![], vec![], vec![]],
            ),
            (
                LizhiAngang::KeepShape,
                [vec!["z1111"], vec![], vec![], vec![], vec![]],
            ),
            (
                LizhiAngang::KeepWaits,
                [vec!["z1111"], vec![], vec!["s3333"], vec!["s1111"], vec![]],
            ),
        ];
        for (level, expected) in expected {
            let rule = rule_with(|r| r.lizhi_angang = level);
            for (h, expected) in cases.iter().zip(expected) {
                let found = get_gang_mianzi(&rule, h, paishu(1), n_gang(0)).unwrap();
                assert_eq!(gangs(&found), expected, "{level:?} {}", h.to_notation());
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
            get_daminggang_mianzi(&other, pai("z1"), Relative::Across, paishu(0), n_gang(0)),
            Some(Vec::new())
        );
    }

    /// カンが4つ目に達していたら、これ以上カンできない
    #[test]
    fn get_gang_mianzi_stops_at_the_fourth_gang() {
        let rule = Rule::default();
        let own = shoupai("m1112p456s789z111z1");
        assert_eq!(
            gangs(&get_gang_mianzi(&rule, &own, paishu(1), n_gang(3)).unwrap()),
            ["z1111"]
        );
        assert_eq!(
            get_gang_mianzi(&rule, &own, paishu(1), n_gang(4)),
            Some(Vec::new())
        );
        let other = shoupai("m1112p456s789z111");
        let daminggang =
            |n| get_daminggang_mianzi(&other, pai("z1"), Relative::Across, paishu(1), n_gang(n));
        assert_eq!(mianzi(&daminggang(3).unwrap()), ["z1111="]);
        assert_eq!(daminggang(4), Some(Vec::new()));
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
    fn allow_lizhi_rejects_lizhi_shoupai() {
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
        let z3 = Dapai {
            pai: pai("z3"),
            from: DapaiFrom::Moqie,
        };
        assert!(!allow_lizhi_with(
            &Rule::default(),
            &h,
            z3,
            paishu(3),
            25000
        ));
        let rule = rule_with(|r| r.lizhi_without_draw = true);
        assert!(allow_lizhi_with(&rule, &h, z3, paishu(3), 25000));
    }

    /// 持ち点が1000点に満たない場合、リーチはできない / トビなしなら持ち点が1000点に満たなくてもリーチは可能
    #[test]
    fn allow_lizhi_needs_points_when_bust_ends_the_game() {
        let h = shoupai("m123p456s789z11223");
        let z3 = Dapai {
            pai: pai("z3"),
            from: DapaiFrom::Moqie,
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
            Dapai {
                pai: pai("z2"),
                from: DapaiFrom::Moqie
            },
            paishu(70),
            25000
        ));
        assert!(allow_lizhi_with(
            &rule,
            &h,
            dapai_of("z1"),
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

    fn rong(s: &str, from: Relative) -> Hule {
        Hule::Rong(Rong { pai: pai(s), from })
    }

    fn hule_allowed(
        rule: &Rule,
        notation: &str,
        hule_kind: Hule,
        menfeng: Feng,
        neng_rong: NengRong,
    ) -> bool {
        allow_hule(
            rule,
            &shoupai(notation),
            hule_kind,
            Feng::East,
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
            rong("z2", Relative::Next),
            Feng::East,
            NengRong::Yes,
        );
    }

    #[test]
    fn allow_hule_rejects_ron_when_furiten() {
        let hule_kind = rong("z1", Relative::Across);
        assert!(!hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            hule_kind,
            Feng::South,
            NengRong::Furiten
        ));
    }

    /// 和了形になっていない場合、和了できない
    #[test]
    fn allow_hule_needs_a_complete_shoupai() {
        assert!(!hule_allowed(
            &Rule::default(),
            "m123p456z11223,s789-",
            Hule::Zimo,
            Feng::South,
            NengRong::Yes
        ));
    }

    /// 役あり和了形の場合、和了できる / 役なし和了形の場合、和了できない
    #[test]
    fn allow_hule_needs_a_hupai() {
        let hule_kind = rong("z3", Relative::Next);
        let rule = Rule::default();
        assert!(hule_allowed(
            &rule,
            "m123p456s789z3377",
            hule_kind,
            Feng::West,
            NengRong::Yes
        ));
        assert!(!hule_allowed(
            &rule,
            "m123p456s789z3377",
            hule_kind,
            Feng::South,
            NengRong::Yes
        ));
    }

    /// クイタンなしの場合、クイタンでは和了できない
    #[test]
    fn allow_hule_follows_open_tanyao() {
        let hule_kind = rong("s6", Relative::Across);
        let rule = rule_with(|r| r.open_duanyao = false);
        assert!(!hule_allowed(
            &rule,
            "m22555p234s78,p777-",
            hule_kind,
            Feng::South,
            NengRong::Yes
        ));
    }

    /// ツモ和了
    #[test]
    fn allow_hule_by_tsumo() {
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456s789z33377",
            Hule::Zimo,
            Feng::South,
            NengRong::Furiten
        ));
    }

    /// ロン和了
    #[test]
    fn allow_hule_by_ron() {
        let hule_kind = rong("z1", Relative::Across);
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            hule_kind,
            Feng::South,
            NengRong::Yes
        ));
    }

    /// 河底（山が尽きたあと）でも、ロン和了できる
    #[test]
    fn allow_hule_by_ron_on_the_last_discard() {
        let hule_kind = Hule::Hedilaoyu(Rong {
            pai: pai("z1"),
            from: Relative::Across,
        });
        assert!(hule_allowed(
            &Rule::default(),
            "m123p456z1122,s789-",
            hule_kind,
            Feng::South,
            NengRong::Yes
        ));
    }

    fn lizhi_hule_allowed(rule: &Rule, notation: &str, hule_kind: Hule) -> bool {
        allow_hule(
            rule,
            &shoupai(notation),
            hule_kind,
            Feng::East,
            Feng::South,
            NengRong::Yes,
        )
    }

    /// リーチの役だけで和了できる（ダブルリーチ・裏ドラなしのルールでも）
    #[test]
    fn allow_hule_by_lizhi() {
        let hule_kind = rong("z3", Relative::Next);
        let no_fubaopai = rule_with(|r| r.fubaopai = false);
        for rule in [Rule::default(), no_fubaopai] {
            assert!(lizhi_hule_allowed(&rule, "m123p456s789z3377*", hule_kind));
        }
    }

    /// 嶺上開花・搶槓・天和・地和でも、和了できる
    #[test]
    fn allow_hule_by_special_situations() {
        let rule = Rule::default();
        let cases = [
            ("m123p456s789z77,z3333", Hule::Lingshang, Feng::South),
            (
                "m123p456z1122,s789-",
                Hule::Qianggang(Rong {
                    pai: pai("z1"),
                    from: Relative::Across,
                }),
                Feng::South,
            ),
            (
                "m123p456s789z33377",
                Hule::Tianhu(Tianhu::Tianhu),
                Feng::East,
            ),
            (
                "m123p456s789z33377",
                Hule::Tianhu(Tianhu::Dihu),
                Feng::South,
            ),
        ];
        for (notation, hule_kind, menfeng) in cases {
            assert!(
                hule_allowed(&rule, notation, hule_kind, menfeng, NengRong::Yes),
                "{hule_kind:?} {notation}"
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
    fn allow_pingju_needs_a_zimo_pai() {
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
    fn allow_no_daopai_rejects_lizhi_shoupai() {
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
