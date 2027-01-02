use std::fmt;

use crate::fulou::Relative;
use crate::hupai::Tianhu;
use crate::pai::Pai;
use crate::rule::Rule;
use crate::seat::Feng;

const MAX_BAOPAI: usize = 5;

/// ロンの和了。和了牌と、その牌を打った相手。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rong {
    /// 和了牌。
    pub pai: Pai,
    /// 和了牌を打った相手の、和了者から見た位置。
    pub from: Relative,
}

/// 和了の種類。ツモ・ロンの区別に加え、嶺上・海底・河底・搶槓は、この種類で決まる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hule {
    /// ツモ和了。嶺上・海底・天和・地和に当たらないもの。
    Zimo,
    /// 天和・地和。最初のツモでの和了。
    Tianhu(Tianhu),
    /// 嶺上開花。カンの後の補充牌でのツモ和了。
    Lingshang,
    /// 海底摸月。最後の牌でのツモ和了。
    Haidimoyue,
    /// ロン。搶槓・河底に当たらないもの。
    Rong(Rong),
    /// 搶槓。他家の槓の牌でのロン。槓の牌かどうかは検査しない。
    Qianggang(Rong),
    /// 河底撈魚。最後の打牌でのロン。
    Hedilaoyu(Rong),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Completion {
    Zimo,
    Rong,
}

impl Hule {
    pub(crate) fn completion(self) -> Completion {
        match self.rong() {
            Some(_) => Completion::Rong,
            None => Completion::Zimo,
        }
    }

    pub(crate) fn rong(self) -> Option<Rong> {
        match self {
            Hule::Zimo | Hule::Tianhu(_) | Hule::Lingshang | Hule::Haidimoyue => None,
            Hule::Rong(rong) | Hule::Qianggang(rong) | Hule::Hedilaoyu(rong) => Some(rong),
        }
    }
}

/// リーチの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LizhiKind {
    /// リーチ。
    Single,
    /// ダブルリーチ。最初のツモ番での、副露のないリーチ。
    Double,
}

/// リーチの状況。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lizhi {
    /// リーチの種類。
    pub kind: LizhiKind,
    /// 一発（リーチ後、一巡以内で副露・カンがない）か。
    pub yifa: bool,
    /// 裏ドラ表示牌。
    pub fubaopai: Vec<Pai>,
}

/// 場に積まれた点棒。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Jicun {
    /// 積み棒（本場）の数。
    pub changbang: u16,
    /// 供託のリーチ棒の数。
    pub lizhibang: u16,
}

/// 和了の条件を作るときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleParamError {
    /// ドラ表示牌の枚数が、ルールに合わない（カンドラありは1〜5枚、なしは1枚）。
    BaopaiCount,
    /// 裏ドラ表示牌の枚数が、ルールとドラ表示牌の枚数に合わない。
    FubaopaiCount,
    /// ルールで一発がなしなのに、一発がある。
    YifaDisabled,
}

impl fmt::Display for HuleParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HuleParamError::BaopaiCount => "dora indicator count does not fit the rule",
            HuleParamError::FubaopaiCount => "ura dora indicator count does not fit the rule",
            HuleParamError::YifaDisabled => "ippatsu is off in the rule",
        })
    }
}

impl std::error::Error for HuleParamError {}

/// 和了の判定に使う、場の条件。ルール・場風・自風・ドラ表示牌・リーチ・積み棒を持つ。`HuleParam::new` で、ルールに合う値だけを作れる。
#[derive(Debug, Clone, PartialEq)]
pub struct HuleParam {
    pub(super) rule: Rule,
    pub(super) zhuangfeng: Feng,
    pub(super) menfeng: Feng,
    pub(super) baopai: Vec<Pai>,
    pub(super) lizhi: Option<Lizhi>,
    pub(super) jicun: Jicun,
}

impl HuleParam {
    /// 場の条件を作る。`baopai` はドラ表示牌、`lizhi` はリーチしていないときは `None`。
    /// ドラ表示牌・裏ドラ表示牌の枚数がルールに合わなければ `BaopaiCount`・`FubaopaiCount`、ルールで一発がなしなのに一発があれば `YifaDisabled` を返す。
    pub fn new(
        rule: Rule,
        zhuangfeng: Feng,
        menfeng: Feng,
        baopai: Vec<Pai>,
        lizhi: Option<Lizhi>,
        jicun: Jicun,
    ) -> Result<HuleParam, HuleParamError> {
        let max_baopai = if rule.gang_baopai { MAX_BAOPAI } else { 1 };
        if !(1..=max_baopai).contains(&baopai.len()) {
            return Err(HuleParamError::BaopaiCount);
        }
        if let Some(r) = &lizhi {
            let n_ura = match (rule.fubaopai, rule.gang_fubaopai) {
                (false, _) => 0,
                (true, true) => baopai.len(),
                (true, false) => 1,
            };
            if r.fubaopai.len() != n_ura {
                return Err(HuleParamError::FubaopaiCount);
            }
            if r.yifa && !rule.yifa {
                return Err(HuleParamError::YifaDisabled);
            }
        }
        Ok(HuleParam {
            rule,
            zhuangfeng,
            menfeng,
            baopai,
            lizhi,
            jicun,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pai(s: &[&str]) -> Vec<Pai> {
        s.iter().map(|t| Pai::parse(t).unwrap()).collect()
    }

    fn lizhi(ura: &[&str], yifa: bool) -> Option<Lizhi> {
        Some(Lizhi {
            kind: LizhiKind::Single,
            yifa,
            fubaopai: pai(ura),
        })
    }

    fn new(rule: Rule, baopai: &[&str], lizhi: Option<Lizhi>) -> Result<HuleParam, HuleParamError> {
        HuleParam::new(
            rule,
            Feng::East,
            Feng::South,
            pai(baopai),
            lizhi,
            Jicun::default(),
        )
    }

    #[test]
    fn dora_count_follows_the_rule() {
        let rule = Rule::default();
        assert_eq!(
            new(rule.clone(), &[], None),
            Err(HuleParamError::BaopaiCount)
        );
        let six = ["m1", "m2", "m3", "m4", "m5", "m6"];
        assert_eq!(
            new(rule.clone(), &six, None),
            Err(HuleParamError::BaopaiCount)
        );
        assert!(new(rule.clone(), &six[..5], None).is_ok());
        let no_gang_baopai = Rule {
            gang_baopai: false,
            ..rule
        };
        assert_eq!(
            new(no_gang_baopai, &six[..2], None),
            Err(HuleParamError::BaopaiCount)
        );
    }

    #[test]
    fn ura_dora_count_follows_the_rule() {
        let rule = Rule::default();
        let baopai = ["m1", "m2"];
        assert!(new(rule.clone(), &baopai, lizhi(&["p1", "p2"], false)).is_ok());
        assert_eq!(
            new(rule.clone(), &baopai, lizhi(&["p1"], false)),
            Err(HuleParamError::FubaopaiCount)
        );
        let no_gang_fubaopai = Rule {
            gang_fubaopai: false,
            ..rule.clone()
        };
        assert!(new(no_gang_fubaopai, &baopai, lizhi(&["p1"], false)).is_ok());
        let no_ura = Rule {
            fubaopai: false,
            ..rule
        };
        assert!(new(no_ura.clone(), &baopai, lizhi(&[], false)).is_ok());
        assert_eq!(
            new(no_ura, &baopai, lizhi(&["p1"], false)),
            Err(HuleParamError::FubaopaiCount)
        );
    }

    #[test]
    fn yifa_follows_the_rule() {
        let rule = Rule {
            yifa: false,
            ..Rule::default()
        };
        assert_eq!(
            new(rule.clone(), &["m1"], lizhi(&["p1"], true)),
            Err(HuleParamError::YifaDisabled)
        );
        assert!(new(rule, &["m1"], lizhi(&["p1"], false)).is_ok());
    }
}
