//! 河（電脳麻将の `He`）。

use crate::hand::{Discard, DiscardKind};
use crate::meld::{Call, Relative};
use crate::tile::{Tile, TileKind};

/// 河に並ぶ捨て牌1枚。電脳麻将の `He` の要素 `m1_*-` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiverTile {
    /// 捨てた牌と、手出しかツモ切りか（`_`）。
    pub discard: Discard,
    /// リーチの宣言牌か（`*`）。
    pub kind: DiscardKind,
    /// 鳴かれた牌なら、鳴いた人から見た、この牌を捨てた人の位置（`+`・`=`・`-`）。
    pub called_from: Option<Relative>,
}

/// 河。捨て牌を捨てた順に持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct River {
    tiles: Vec<RiverTile>,
}

impl River {
    /// 空の河を作る。
    pub fn new() -> River {
        River::default()
    }

    /// 牌を捨てる。
    pub fn dapai(&mut self, discard: Discard, kind: DiscardKind) {
        self.tiles.push(RiverTile {
            discard,
            kind,
            called_from: None,
        });
    }

    /// 直前の捨て牌が鳴かれたことを記録する。河の長さは変わらない。
    /// 河が空、または `call` で取られた牌の種類が直前の捨て牌と違えば panic する。
    pub fn fulou(&mut self, call: Call) {
        let (kind, from) = match call {
            Call::Chi(chi) => (Tile::from(chi.called()).kind(), Relative::Prev),
            Call::Pon(pon) => (pon.tiles()[0].kind(), pon.from()),
            Call::Daiminkan(kan) => (kan.called().kind(), kan.from()),
        };
        let last = self.tiles.last_mut().expect("河が空");
        assert_eq!(last.discard.tile.kind(), kind, "直前の捨て牌と違う牌");
        last.called_from = Some(from);
    }

    /// 牌を捨てたことがあるか。赤5と普通の5は同じ牌として探す。鳴かれた牌も含む。
    pub fn find(&self, tile: Tile) -> bool {
        let kind: TileKind = tile.kind();
        self.tiles.iter().any(|t| t.discard.tile.kind() == kind)
    }

    /// 捨て牌を、捨てた順に返す。
    pub fn iter(&self) -> std::slice::Iter<'_, RiverTile> {
        self.tiles.iter()
    }
}

impl<'a> IntoIterator for &'a River {
    type Item = &'a RiverTile;
    type IntoIter = std::slice::Iter<'a, RiverTile>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::DiscardFrom;
    use crate::meld::Meld;

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn discard(s: &str, from: DiscardFrom) -> Discard {
        Discard {
            tile: tile(s),
            from,
        }
    }

    fn call(s: &str) -> Call {
        match Meld::parse(s).unwrap() {
            Meld::Chi(m) => Call::Chi(m),
            Meld::Pon(m) => Call::Pon(m),
            Meld::Daiminkan(m) => Call::Daiminkan(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn river_of(tiles: &[(&str, DiscardFrom, DiscardKind)]) -> River {
        let mut river = River::new();
        for &(s, from, kind) in tiles {
            river.dapai(discard(s, from), kind);
        }
        river
    }

    /// インスタンス生成時は捨て牌の長さが0であること
    #[test]
    fn a_new_river_is_empty() {
        assert_eq!(River::new().iter().count(), 0);
    }

    /// 打牌後捨て牌の長さが1増えること
    #[test]
    fn dapai_adds_a_tile() {
        let mut river = River::new();
        river.dapai(discard("m1", DiscardFrom::Hand), DiscardKind::Normal);
        assert_eq!(river.iter().count(), 1);
    }

    /// ツモ切りを表現できること / リーチを表現できること / ツモ切りリーチを表現できること
    #[test]
    fn dapai_keeps_tsumogiri_and_riichi() {
        for (from, kind) in [
            (DiscardFrom::Drawn, DiscardKind::Normal),
            (DiscardFrom::Hand, DiscardKind::Riichi),
            (DiscardFrom::Drawn, DiscardKind::Riichi),
        ] {
            let river = river_of(&[("m1", from, kind)]);
            let last = river.iter().last().unwrap();
            assert_eq!((last.discard.from, last.kind), (from, kind));
        }
    }

    /// 鳴かれても捨て牌の長さが変わらないこと
    #[test]
    fn fulou_keeps_the_length() {
        let mut river = river_of(&[("m1", DiscardFrom::Drawn, DiscardKind::Normal)]);
        river.fulou(call("m111+"));
        assert_eq!(river.iter().count(), 1);
    }

    /// 誰から鳴かれたか表現できること
    #[test]
    fn fulou_records_who_it_was_called_from() {
        for (notation, from) in [
            ("m12-3", Relative::Prev),
            ("m222=", Relative::Across),
            ("m2222+", Relative::Next),
        ] {
            let mut river = river_of(&[("m2", DiscardFrom::Hand, DiscardKind::Riichi)]);
            river.fulou(call(notation));
            let last = river.iter().last().unwrap();
            assert_eq!(last.called_from, Some(from), "{notation}");
            assert_eq!(last.kind, DiscardKind::Riichi);
        }
    }

    /// 直前の捨て牌と違う牌では鳴けないこと
    #[test]
    #[should_panic(expected = "直前の捨て牌と違う牌")]
    fn fulou_needs_the_last_tile() {
        let mut river = river_of(&[("m1", DiscardFrom::Hand, DiscardKind::Normal)]);
        river.fulou(call("m222="));
    }

    /// 河が空では鳴けないこと
    #[test]
    #[should_panic(expected = "河が空")]
    fn fulou_needs_a_tile() {
        River::new().fulou(call("m111+"));
    }

    /// 捨てられた牌を探せること / ツモ切りの牌を探せること / リーチ打牌を探せること
    #[test]
    fn find_discarded_tiles() {
        let river = river_of(&[
            ("m1", DiscardFrom::Hand, DiscardKind::Normal),
            ("m2", DiscardFrom::Drawn, DiscardKind::Normal),
            ("m3", DiscardFrom::Hand, DiscardKind::Riichi),
        ]);
        for s in ["m1", "m2", "m3"] {
            assert!(river.find(tile(s)), "{s}");
        }
        assert!(!river.find(tile("m4")));
    }

    /// 赤牌を探せること / 入力が正規化されていない場合でも探せること
    #[test]
    fn find_treats_red_five_as_five() {
        let river = river_of(&[("m0", DiscardFrom::Hand, DiscardKind::Normal)]);
        assert!(river.find(tile("m5")));
        assert!(river.find(tile("m0")));
        let river = river_of(&[("p5", DiscardFrom::Hand, DiscardKind::Normal)]);
        assert!(river.find(tile("p0")));
    }

    /// 鳴かれた牌を探せること
    #[test]
    fn find_called_tiles() {
        let mut river = river_of(&[("m4", DiscardFrom::Drawn, DiscardKind::Normal)]);
        river.fulou(call("m234-"));
        assert!(river.find(tile("m4")));
    }
}
