//! 返答の打牌を、手牌とルールに照らして打つ。

use super::{allow_lizhi_with, get_dapai};
use crate::rule::Rule;
use crate::shan::TilesLeft;
use crate::shoupai::{Discard, DiscardKind, Shoupai, WaitingZimo, dapai_shoupai};

/// 打てた打牌と、打った後の手牌。
pub(crate) struct DapaiResult {
    discard: Discard,
    kind: DiscardKind,
    shoupai: WaitingZimo,
}

impl DapaiResult {
    pub(crate) fn into_parts(self) -> (Discard, DiscardKind, WaitingZimo) {
        (self.discard, self.kind, self.shoupai)
    }
}

/// `discard` が打牌の候補にないか、リーチを宣言できないのに `kind` がリーチなら `None`。
pub(crate) fn try_dapai(
    rule: &Rule,
    shoupai: &Shoupai,
    discard: Discard,
    kind: DiscardKind,
    paishu: TilesLeft,
    defen: i32,
) -> Option<DapaiResult> {
    if !get_dapai(rule, shoupai)?.contains(&discard) {
        return None;
    }
    if kind == DiscardKind::Lizhi && !allow_lizhi_with(rule, shoupai, discard, paishu, defen) {
        return None;
    }
    Some(DapaiResult {
        discard,
        kind,
        shoupai: dapai_shoupai(shoupai.clone(), discard, kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::Kuikae;
    use crate::shoupai::{DiscardFrom, ShoupaiView};
    use crate::tile::Tile;
    use DiscardFrom::{Drawn, Hand};
    use DiscardKind::{Lizhi, Normal};

    fn try_on(
        shoupai: &str,
        tile: &str,
        from: DiscardFrom,
        kind: DiscardKind,
    ) -> Option<DapaiResult> {
        let discard = Discard {
            tile: Tile::parse(tile).unwrap(),
            from,
        };
        try_dapai(
            &Rule::default(),
            &Shoupai::from_notation(shoupai).unwrap(),
            discard,
            kind,
            TilesLeft::new(70).unwrap(),
            25000,
        )
    }

    #[test]
    fn try_dapai_returns_the_shoupai_after_the_discard() {
        for (kind, expected) in [(Normal, "m123p456s789z1122"), (Lizhi, "m123p456s789z1122*")] {
            let result = try_on("m123p456s789z11223", "z3", Drawn, kind).unwrap();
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
            let result = try_on(shoupai, "z2", Hand, Normal).unwrap();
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
        let discard = Discard {
            tile: Tile::parse("m4").unwrap(),
            from: Hand,
        };
        let shoupai = Shoupai::from_notation("m456p456s789z11,m1-23,").unwrap();
        let paishu = TilesLeft::new(70).unwrap();
        assert!(try_dapai(&rule, &shoupai, discard, Normal, paishu, 25000).is_some());
    }

    #[test]
    fn try_dapai_rejects_what_cannot_be_discarded() {
        for (shoupai, tile, from, kind) in [
            ("m123p456s789z11223", "m1", Drawn, Normal),
            ("m123p456s789z11223", "z3", Hand, Normal),
            ("m123p456s789z23,z111=,", "z2", Drawn, Normal),
            ("m456p456s789z11,m1-23,", "m4", Hand, Normal),
            ("m123p456s789z11223*", "z1", Hand, Normal),
            ("m123p456s789z11234", "z4", Drawn, Lizhi),
            ("m123p456s789z1122", "z1", Hand, Normal),
        ] {
            assert!(
                try_on(shoupai, tile, from, kind).is_none(),
                "{shoupai} {tile} {from:?} {kind:?}"
            );
        }
    }
}
