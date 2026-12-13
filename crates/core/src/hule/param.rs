use std::fmt;

use crate::meld::Relative;
use crate::rule::Rule;
use crate::seat::Wind;
use crate::tile::Tile;
use crate::yaku::Heavenly;

const MAX_DORA: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ron {
    pub tile: Tile,
    pub from: Relative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Win {
    Tsumo,
    Heavenly(Heavenly),
    Rinshan,
    Haitei,
    Ron(Ron),
    Chankan(Ron),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RiichiKind {
    Single,
    Double,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Riichi {
    pub kind: RiichiKind,
    pub ippatsu: bool,
    pub ura_dora: Vec<Tile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Deposits {
    pub honba: Honba,
    pub riichi_sticks: RiichiSticks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Honba(u16);

impl Honba {
    pub const fn new(n: u16) -> Honba {
        Honba(n)
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RiichiSticks(u16);

impl RiichiSticks {
    pub const fn new(n: u16) -> RiichiSticks {
        RiichiSticks(n)
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuleParamError {
    DoraCount,
    UraDoraCount,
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
