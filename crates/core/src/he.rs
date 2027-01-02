//! 河。

use crate::fulou::{FulouMianzi, Relative};
use crate::pai::{Pai, PaiKind};
use crate::shoupai::{Dapai, DapaiKind};

/// 河に捨てられた牌1枚。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeDapai {
    /// 捨てた牌と、手出しかツモ切りか。
    pub dapai: Dapai,
    /// リーチの宣言牌か。
    pub kind: DapaiKind,
    /// 鳴かれた牌なら、鳴いた人から見た、この牌を捨てた人の位置。
    pub called_from: Option<Relative>,
}

/// 河。捨て牌を捨てた順に持つ。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct He {
    pai: Vec<HeDapai>,
}

impl He {
    /// 空の河を作る。
    pub fn new() -> He {
        He::default()
    }

    /// 牌を捨てる。
    pub fn dapai(&mut self, p: Dapai, kind: DapaiKind) {
        self.pai.push(HeDapai {
            dapai: p,
            kind,
            called_from: None,
        });
    }

    /// 直前の捨て牌が鳴かれたことを記録する。河の長さは変わらない。
    /// 河が空、または `fulou` で取られた牌の種類が直前の捨て牌と違えば panic する。
    pub fn fulou(&mut self, fulou: FulouMianzi) {
        let (kind, from) = match fulou {
            FulouMianzi::Chi(chi) => (Pai::from(chi.called()).kind(), Relative::Prev),
            FulouMianzi::Peng(peng) => (peng.pai()[0].kind(), peng.from()),
            FulouMianzi::Daminggang(gang) => (gang.called().kind(), gang.from()),
        };
        let last = self.pai.last_mut().expect("河が空");
        assert_eq!(last.dapai.pai.kind(), kind, "直前の捨て牌と違う牌");
        last.called_from = Some(from);
    }

    /// 牌を捨てたことがあるか。赤5と普通の5は同じ牌として探す。鳴かれた牌も含む。
    pub fn find(&self, pai: Pai) -> bool {
        let kind: PaiKind = pai.kind();
        self.pai.iter().any(|t| t.dapai.pai.kind() == kind)
    }

    /// 捨て牌を、捨てた順に返す。
    pub fn iter(&self) -> std::slice::Iter<'_, HeDapai> {
        self.pai.iter()
    }
}

impl<'a> IntoIterator for &'a He {
    type Item = &'a HeDapai;
    type IntoIter = std::slice::Iter<'a, HeDapai>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fulou::Fulou;
    use crate::shoupai::DapaiFrom;

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    fn dapai_of(s: &str, from: DapaiFrom) -> Dapai {
        Dapai { pai: pai(s), from }
    }

    fn fulou_mianzi(s: &str) -> FulouMianzi {
        match Fulou::parse(s).unwrap() {
            Fulou::Chi(m) => FulouMianzi::Chi(m),
            Fulou::Peng(m) => FulouMianzi::Peng(m),
            Fulou::Daminggang(m) => FulouMianzi::Daminggang(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn he_of(pai: &[(&str, DapaiFrom, DapaiKind)]) -> He {
        let mut he = He::new();
        for &(s, from, kind) in pai {
            he.dapai(dapai_of(s, from), kind);
        }
        he
    }

    /// インスタンス生成時は捨て牌の長さが0であること
    #[test]
    fn a_new_he_is_empty() {
        assert_eq!(He::new().iter().count(), 0);
    }

    /// 打牌後捨て牌の長さが1増えること
    #[test]
    fn dapai_adds_a_tile() {
        let mut he = He::new();
        he.dapai(dapai_of("m1", DapaiFrom::Shouqie), DapaiKind::Normal);
        assert_eq!(he.iter().count(), 1);
    }

    /// ツモ切りを表現できること / リーチを表現できること / ツモ切りリーチを表現できること
    #[test]
    fn dapai_keeps_moqie_and_lizhi() {
        for (from, kind) in [
            (DapaiFrom::Moqie, DapaiKind::Normal),
            (DapaiFrom::Shouqie, DapaiKind::Lizhi),
            (DapaiFrom::Moqie, DapaiKind::Lizhi),
        ] {
            let he = he_of(&[("m1", from, kind)]);
            let last = he.iter().last().unwrap();
            assert_eq!((last.dapai.from, last.kind), (from, kind));
        }
    }

    /// 鳴かれても捨て牌の長さが変わらないこと
    #[test]
    fn fulou_keeps_the_length() {
        let mut he = he_of(&[("m1", DapaiFrom::Moqie, DapaiKind::Normal)]);
        he.fulou(fulou_mianzi("m111+"));
        assert_eq!(he.iter().count(), 1);
    }

    /// 誰から鳴かれたか表現できること
    #[test]
    fn fulou_records_who_it_was_called_from() {
        for (notation, from) in [
            ("m12-3", Relative::Prev),
            ("m222=", Relative::Across),
            ("m2222+", Relative::Next),
        ] {
            let mut he = he_of(&[("m2", DapaiFrom::Shouqie, DapaiKind::Lizhi)]);
            he.fulou(fulou_mianzi(notation));
            let last = he.iter().last().unwrap();
            assert_eq!(last.called_from, Some(from), "{notation}");
            assert_eq!(last.kind, DapaiKind::Lizhi);
        }
    }

    /// 直前の捨て牌と違う牌では鳴けないこと
    #[test]
    #[should_panic(expected = "直前の捨て牌と違う牌")]
    fn fulou_needs_the_last_tile() {
        let mut he = he_of(&[("m1", DapaiFrom::Shouqie, DapaiKind::Normal)]);
        he.fulou(fulou_mianzi("m222="));
    }

    /// 河が空では鳴けないこと
    #[test]
    #[should_panic(expected = "河が空")]
    fn fulou_needs_a_tile() {
        He::new().fulou(fulou_mianzi("m111+"));
    }

    /// 捨てられた牌を探せること / ツモ切りの牌を探せること / リーチ打牌を探せること
    #[test]
    fn find_discarded_tiles() {
        let he = he_of(&[
            ("m1", DapaiFrom::Shouqie, DapaiKind::Normal),
            ("m2", DapaiFrom::Moqie, DapaiKind::Normal),
            ("m3", DapaiFrom::Shouqie, DapaiKind::Lizhi),
        ]);
        for s in ["m1", "m2", "m3"] {
            assert!(he.find(pai(s)), "{s}");
        }
        assert!(!he.find(pai("m4")));
    }

    /// 赤牌を探せること / 入力が正規化されていない場合でも探せること
    #[test]
    fn find_treats_red_five_as_five() {
        let he = he_of(&[("m0", DapaiFrom::Shouqie, DapaiKind::Normal)]);
        assert!(he.find(pai("m5")));
        assert!(he.find(pai("m0")));
        let he = he_of(&[("p5", DapaiFrom::Shouqie, DapaiKind::Normal)]);
        assert!(he.find(pai("p0")));
    }

    /// 鳴かれた牌を探せること
    #[test]
    fn find_called_tiles() {
        let mut he = he_of(&[("m4", DapaiFrom::Moqie, DapaiKind::Normal)]);
        he.fulou(fulou_mianzi("m234-"));
        assert!(he.find(pai("m4")));
    }
}
