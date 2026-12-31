use std::fmt;

use crate::mianzi::Relative;
use crate::rule::Rule;
use crate::seat::Wind;
use crate::tile::Tile;
use crate::yaku::Heavenly;

const MAX_DORA: usize = 5;

/// ロンの和了。和了牌と、その牌を打った相手。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ron {
    /// 和了牌。
    pub tile: Tile,
    /// 和了牌を打った相手の、和了者から見た位置。
    pub from: Relative,
}

/// 和了の種類。ツモ・ロンの区別に加え、嶺上・海底・河底・搶槓は、この種類で決まる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Win {
    /// ツモ和了。嶺上・海底・天和・地和に当たらないもの。
    Tsumo,
    /// 天和・地和。最初のツモでの和了。
    Heavenly(Heavenly),
    /// 嶺上開花。カンの後の補充牌でのツモ和了。
    Rinshan,
    /// 海底摸月。最後の牌でのツモ和了。
    Haitei,
    /// ロン。搶槓・河底に当たらないもの。
    Ron(Ron),
    /// 搶槓。他家の槓の牌でのロン。槓の牌かどうかは検査しない。
    Chankan(Ron),
    /// 河底撈魚。最後の打牌でのロン。
    Houtei(Ron),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Completion {
    Tsumo,
    Ron,
}

impl Win {
    pub(crate) fn completion(self) -> Completion {
        match self.ron() {
            Some(_) => Completion::Ron,
            None => Completion::Tsumo,
        }
    }

    pub(crate) fn ron(self) -> Option<Ron> {
        match self {
            Win::Tsumo | Win::Heavenly(_) | Win::Rinshan | Win::Haitei => None,
            Win::Ron(ron) | Win::Chankan(ron) | Win::Houtei(ron) => Some(ron),
        }
    }
}

/// リーチの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiichiKind {
    /// リーチ。
    Single,
    /// ダブルリーチ。最初のツモ番での、副露のないリーチ。
    Double,
}

/// リーチの状況。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Riichi {
    /// リーチの種類。
    pub kind: RiichiKind,
    /// 一発（リーチ後、一巡以内で副露・カンがない）か。
    pub ippatsu: bool,
    /// 裏ドラ表示牌。
    pub ura_dora: Vec<Tile>,
}

/// 場に積まれた点棒。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Deposits {
    /// 積み棒（本場）の数。
    pub honba: u16,
    /// 供託のリーチ棒の数。
    pub riichi_sticks: u16,
}

/// 和了の条件を作るときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleParamError {
    /// ドラ表示牌の枚数が、ルールに合わない（カンドラありは1〜5枚、なしは1枚）。
    DoraCount,
    /// 裏ドラ表示牌の枚数が、ルールとドラ表示牌の枚数に合わない。
    UraDoraCount,
    /// ルールで一発がなしなのに、一発がある。
    IppatsuDisabled,
}

impl fmt::Display for HuleParamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HuleParamError::DoraCount => "dora indicator count does not fit the rule",
            HuleParamError::UraDoraCount => "ura dora indicator count does not fit the rule",
            HuleParamError::IppatsuDisabled => "ippatsu is off in the rule",
        })
    }
}

impl std::error::Error for HuleParamError {}

/// 和了の判定に使う、場の条件。ルール・場風・自風・ドラ表示牌・リーチ・積み棒を持つ。`HuleParam::new` で、ルールに合う値だけを作れる。
#[derive(Debug, Clone, PartialEq)]
pub struct HuleParam {
    pub(super) rule: Rule,
    pub(super) round_wind: Wind,
    pub(super) seat_wind: Wind,
    pub(super) dora: Vec<Tile>,
    pub(super) riichi: Option<Riichi>,
    pub(super) deposits: Deposits,
}

impl HuleParam {
    /// 場の条件を作る。`dora` はドラ表示牌、`riichi` はリーチしていないときは `None`。
    /// ドラ表示牌・裏ドラ表示牌の枚数がルールに合わなければ `DoraCount`・`UraDoraCount`、ルールで一発がなしなのに一発があれば `IppatsuDisabled` を返す。
    pub fn new(
        rule: Rule,
        round_wind: Wind,
        seat_wind: Wind,
        dora: Vec<Tile>,
        riichi: Option<Riichi>,
        deposits: Deposits,
    ) -> Result<HuleParam, HuleParamError> {
        let max_dora = if rule.kan_dora { MAX_DORA } else { 1 };
        if !(1..=max_dora).contains(&dora.len()) {
            return Err(HuleParamError::DoraCount);
        }
        if let Some(r) = &riichi {
            let ura_count = match (rule.ura_dora, rule.kan_ura_dora) {
                (false, _) => 0,
                (true, true) => dora.len(),
                (true, false) => 1,
            };
            if r.ura_dora.len() != ura_count {
                return Err(HuleParamError::UraDoraCount);
            }
            if r.ippatsu && !rule.ippatsu {
                return Err(HuleParamError::IppatsuDisabled);
            }
        }
        Ok(HuleParam {
            rule,
            round_wind,
            seat_wind,
            dora,
            riichi,
            deposits,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiles(s: &[&str]) -> Vec<Tile> {
        s.iter().map(|t| Tile::parse(t).unwrap()).collect()
    }

    fn riichi(ura: &[&str], ippatsu: bool) -> Option<Riichi> {
        Some(Riichi {
            kind: RiichiKind::Single,
            ippatsu,
            ura_dora: tiles(ura),
        })
    }

    fn new(rule: Rule, dora: &[&str], riichi: Option<Riichi>) -> Result<HuleParam, HuleParamError> {
        HuleParam::new(
            rule,
            Wind::East,
            Wind::South,
            tiles(dora),
            riichi,
            Deposits::default(),
        )
    }

    #[test]
    fn dora_count_follows_the_rule() {
        let rule = Rule::default();
        assert_eq!(new(rule.clone(), &[], None), Err(HuleParamError::DoraCount));
        let six = ["m1", "m2", "m3", "m4", "m5", "m6"];
        assert_eq!(
            new(rule.clone(), &six, None),
            Err(HuleParamError::DoraCount)
        );
        assert!(new(rule.clone(), &six[..5], None).is_ok());
        let no_kan_dora = Rule {
            kan_dora: false,
            ..rule
        };
        assert_eq!(
            new(no_kan_dora, &six[..2], None),
            Err(HuleParamError::DoraCount)
        );
    }

    #[test]
    fn ura_dora_count_follows_the_rule() {
        let rule = Rule::default();
        let dora = ["m1", "m2"];
        assert!(new(rule.clone(), &dora, riichi(&["p1", "p2"], false)).is_ok());
        assert_eq!(
            new(rule.clone(), &dora, riichi(&["p1"], false)),
            Err(HuleParamError::UraDoraCount)
        );
        let no_kan_ura = Rule {
            kan_ura_dora: false,
            ..rule.clone()
        };
        assert!(new(no_kan_ura, &dora, riichi(&["p1"], false)).is_ok());
        let no_ura = Rule {
            ura_dora: false,
            ..rule
        };
        assert!(new(no_ura.clone(), &dora, riichi(&[], false)).is_ok());
        assert_eq!(
            new(no_ura, &dora, riichi(&["p1"], false)),
            Err(HuleParamError::UraDoraCount)
        );
    }

    #[test]
    fn ippatsu_follows_the_rule() {
        let rule = Rule {
            ippatsu: false,
            ..Rule::default()
        };
        assert_eq!(
            new(rule.clone(), &["m1"], riichi(&["p1"], true)),
            Err(HuleParamError::IppatsuDisabled)
        );
        assert!(new(rule, &["m1"], riichi(&["p1"], false)).is_ok());
    }
}
