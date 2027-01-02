//! 返答の打牌を、手牌とルールに照らして打つ。

use super::{allow_lizhi_with, get_dapai};
use crate::rule::Rule;
use crate::shan::Paishu;
use crate::shoupai::{Dapai, DapaiKind, Shoupai, WaitingZimo, dapai_shoupai};

/// 打てた打牌と、打った後の手牌。
pub(crate) struct DapaiResult {
    dapai: Dapai,
    kind: DapaiKind,
    shoupai: WaitingZimo,
}

impl DapaiResult {
    pub(crate) fn into_parts(self) -> (Dapai, DapaiKind, WaitingZimo) {
        (self.dapai, self.kind, self.shoupai)
    }
}

/// `dapai` が打牌の候補にないか、リーチを宣言できないのに `kind` がリーチなら `None`。
pub(crate) fn try_dapai(
    rule: &Rule,
    shoupai: &Shoupai,
    dapai: Dapai,
    kind: DapaiKind,
    paishu: Paishu,
    defen: i32,
) -> Option<DapaiResult> {
    if !get_dapai(rule, shoupai)?.contains(&dapai) {
        return None;
    }
    if kind == DapaiKind::Lizhi && !allow_lizhi_with(rule, shoupai, dapai, paishu, defen) {
        return None;
    }
    Some(DapaiResult {
        dapai,
        kind,
        shoupai: dapai_shoupai(shoupai.clone(), dapai, kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pai::Pai;
    use crate::rule::Kuikae;
    use crate::shoupai::{DapaiFrom, ShoupaiView};
    use DapaiFrom::{Moqie, Shouqie};
    use DapaiKind::{Lizhi, Normal};

    fn try_on(shoupai: &str, pai: &str, from: DapaiFrom, kind: DapaiKind) -> Option<DapaiResult> {
        let dapai = Dapai {
            pai: Pai::parse(pai).unwrap(),
            from,
        };
        try_dapai(
            &Rule::default(),
            &Shoupai::from_notation(shoupai).unwrap(),
            dapai,
            kind,
            Paishu::new(70).unwrap(),
            25000,
        )
    }

    #[test]
    fn try_dapai_returns_the_shoupai_after_the_discard() {
        for (kind, expected) in [(Normal, "m123p456s789z1122"), (Lizhi, "m123p456s789z1122*")] {
            let result = try_on("m123p456s789z11223", "z3", Moqie, kind).unwrap();
            let (_, _, shoupai) = result.into_parts();
            assert_eq!(shoupai.to_notation(), expected);
        }
    }

    #[test]
    fn try_dapai_takes_a_discard_from_the_hand_after_a_draw_or_a_call() {
        for (shoupai, expected) in [
            ("m123p456s789z11223", "m123p456s789z1123"),
            ("m123p456s789z23,z111=,", "m123p456s789z3,z111="),
        ] {
            let result = try_on(shoupai, "z2", Shouqie, Normal).unwrap();
            let (_, _, shoupai) = result.into_parts();
            assert_eq!(shoupai.to_notation(), expected);
        }
    }

    #[test]
    fn try_dapai_follows_the_kuikae_rule() {
        let rule = Rule {
            kuikae: Kuikae::Suji,
            ..Rule::default()
        };
        let dapai = Dapai {
            pai: Pai::parse("m4").unwrap(),
            from: Shouqie,
        };
        let shoupai = Shoupai::from_notation("m456p456s789z11,m1-23,").unwrap();
        let paishu = Paishu::new(70).unwrap();
        assert!(try_dapai(&rule, &shoupai, dapai, Normal, paishu, 25000).is_some());
    }

    #[test]
    fn try_dapai_rejects_what_cannot_be_discarded() {
        for (shoupai, pai, from, kind) in [
            ("m123p456s789z11223", "m1", Moqie, Normal),
            ("m123p456s789z11223", "z3", Shouqie, Normal),
            ("m123p456s789z23,z111=,", "z2", Moqie, Normal),
            ("m456p456s789z11,m1-23,", "m4", Shouqie, Normal),
            ("m123p456s789z11223*", "z1", Shouqie, Normal),
            ("m123p456s789z11234", "z4", Moqie, Lizhi),
            ("m123p456s789z1122", "z1", Shouqie, Normal),
        ] {
            assert!(
                try_on(shoupai, pai, from, kind).is_none(),
                "{shoupai} {pai} {from:?} {kind:?}"
            );
        }
    }
}
