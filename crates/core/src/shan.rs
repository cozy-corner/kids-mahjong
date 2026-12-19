//! 山。

use std::collections::VecDeque;
use std::num::NonZeroUsize;

use crate::rng::Rng;
use crate::rule::Rule;
use crate::tile::{Suit, Tile, TileKind};

const DORA_INDICATOR: usize = 4;
const URA_DORA_INDICATOR: usize = 9;
const MAX_BAOPAI: usize = 5;

/// 山の残り枚数。王牌の14枚は数えない。0〜122。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TilesLeft(u8);

impl TilesLeft {
    /// 山を作った直後の残り枚数。配牌で減る。
    pub const MAX: u8 = 122;

    /// 配牌の直後の残り枚数。
    pub(crate) const AFTER_DEAL: TilesLeft = TilesLeft(TilesLeft::MAX - 4 * 13);

    /// `n` から残り枚数を作る。`MAX` を超えれば `None`。
    pub fn new(n: u8) -> Option<TilesLeft> {
        (n <= TilesLeft::MAX).then_some(TilesLeft(n))
    }

    /// 残り枚数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    /// 山が尽きているか。
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn decrement(self) -> TilesLeft {
        assert!(!self.is_empty(), "山が尽きている");
        TilesLeft(self.0 - 1)
    }
}

/// 山。ツモは後ろから、槓ツモは前から取る。王牌は最後の14枚。
#[derive(Debug, Clone)]
pub struct Shan {
    pai: VecDeque<Tile>,
    paishu: TilesLeft,
    baopai: Vec<Option<Tile>>,
    fubaopai: Option<Vec<Tile>>,
    weikaigang: bool,
    closed: bool,
    kan_dora: bool,
    kan_ura_dora: bool,
}

impl Shan {
    /// `rule` の赤牌の枚数で136枚を用意し、`rng` で切る。
    pub fn new(rule: &Rule, rng: &mut Rng) -> Shan {
        let reds = |suit: Suit| match suit {
            Suit::Man => rule.red_tiles.man(),
            Suit::Pin => rule.red_tiles.pin(),
            Suit::Sou => rule.red_tiles.sou(),
        };
        let mut pool: Vec<Tile> = TileKind::all()
            .flat_map(|kind| (0..4).map(move |i| (kind, i)))
            .map(|(kind, i)| match kind {
                TileKind::Number(suit, rank) if rank.get() == 5 && i < reds(suit).get() => {
                    Tile::red_five(suit)
                }
                _ => Tile::plain(kind),
            })
            .collect();
        let mut pai = VecDeque::with_capacity(pool.len());
        while let Some(len) = NonZeroUsize::new(pool.len()) {
            pai.push_back(pool.remove(rng.below(len)));
        }
        Shan {
            baopai: vec![Some(pai[DORA_INDICATOR])],
            fubaopai: rule.ura_dora.then(|| vec![pai[URA_DORA_INDICATOR]]),
            pai,
            paishu: TilesLeft(TilesLeft::MAX),
            weikaigang: false,
            closed: false,
            kan_dora: rule.kan_dora,
            kan_ura_dora: rule.kan_ura_dora,
        }
    }

    /// ツモる順に牌を並べた山を作る。ドラ表示牌と裏ドラ表示牌は、`Shan::new` と同じ位置から取る。
    #[cfg(test)]
    pub(crate) fn stacked(rule: &Rule, draw_order: Vec<Tile>) -> Shan {
        assert_eq!(draw_order.len(), 136, "山は136枚");
        let pai: VecDeque<Tile> = draw_order.into_iter().rev().collect();
        Shan {
            baopai: vec![Some(pai[DORA_INDICATOR])],
            fubaopai: rule.ura_dora.then(|| vec![pai[URA_DORA_INDICATOR]]),
            pai,
            paishu: TilesLeft(TilesLeft::MAX),
            weikaigang: false,
            closed: false,
            kan_dora: rule.kan_dora,
            kan_ura_dora: rule.kan_ura_dora,
        }
    }

    /// 牌をツモる。山が固定されている、山が尽きている、または開槓の前なら panic する。
    pub fn zimo(&mut self) -> Tile {
        assert!(!self.closed, "山が固定されている");
        assert!(!self.paishu().is_empty(), "山が尽きている");
        assert!(!self.weikaigang, "開槓の前");
        self.paishu = self.paishu.decrement();
        self.pai.pop_back().expect("山に牌がある")
    }

    /// 嶺上牌をツモる。山が固定されている、山が尽きている、開槓の前、または5つ目の槓なら panic する。
    pub fn gangzimo(&mut self) -> Tile {
        assert!(!self.closed, "山が固定されている");
        assert!(!self.paishu().is_empty(), "山が尽きている");
        assert!(!self.weikaigang, "開槓の前");
        assert!(self.baopai.len() < MAX_BAOPAI, "5つ目の槓");
        self.weikaigang = self.kan_dora;
        if !self.weikaigang {
            self.baopai.push(None);
        }
        self.paishu = self.paishu.decrement();
        self.pai.pop_front().expect("山に牌がある")
    }

    /// 槓ドラを開く。山が固定されている、または槓ツモの後でなければ panic する。
    pub fn kaigang(&mut self) {
        assert!(!self.closed, "山が固定されている");
        assert!(self.weikaigang, "開槓する槓ツモがない");
        self.baopai.push(Some(self.pai[DORA_INDICATOR]));
        if self.kan_ura_dora
            && let Some(fubaopai) = &mut self.fubaopai
        {
            fubaopai.push(self.pai[URA_DORA_INDICATOR]);
        }
        self.weikaigang = false;
    }

    /// 山を固定する。以後、ツモ・槓ツモ・開槓はできず、裏ドラが見える。
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// 山の残り枚数。
    pub fn paishu(&self) -> TilesLeft {
        self.paishu
    }

    /// ドラ表示牌。
    pub fn baopai(&self) -> Vec<Tile> {
        self.baopai.iter().flatten().copied().collect()
    }

    /// 裏ドラ表示牌。山が固定された後で、裏ドラがあるときだけ `Some`。
    pub fn fubaopai(&self) -> Option<&[Tile]> {
        if self.closed {
            self.fubaopai.as_deref()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Seed;
    use crate::rule::RedTiles;
    use crate::tile::TileCount;

    fn shan_with(rule: &Rule) -> Shan {
        Shan::new(rule, &mut Rng::new(Seed(0)))
    }

    fn shan() -> Shan {
        shan_with(&Rule::default())
    }

    fn sorted(shan: &Shan) -> String {
        let mut tiles: Vec<String> = shan.pai.iter().map(Tile::to_string).collect();
        tiles.sort();
        tiles.join(",")
    }

    fn counts(m: u8, p: u8, s: u8) -> RedTiles {
        let count = |n| TileCount::new(n).unwrap();
        RedTiles::new(count(m), count(p), count(s))
    }

    /// 赤牌なしでインスタンスが生成できること
    #[test]
    fn a_shan_without_red_tiles() {
        let rule = Rule {
            red_tiles: counts(0, 0, 0),
            ..Rule::default()
        };
        let expected = "m1,m1,m1,m1,m2,m2,m2,m2,m3,m3,m3,m3,m4,m4,m4,m4,m5,m5,m5,m5,\
            m6,m6,m6,m6,m7,m7,m7,m7,m8,m8,m8,m8,m9,m9,m9,m9,\
            p1,p1,p1,p1,p2,p2,p2,p2,p3,p3,p3,p3,p4,p4,p4,p4,p5,p5,p5,p5,\
            p6,p6,p6,p6,p7,p7,p7,p7,p8,p8,p8,p8,p9,p9,p9,p9,\
            s1,s1,s1,s1,s2,s2,s2,s2,s3,s3,s3,s3,s4,s4,s4,s4,s5,s5,s5,s5,\
            s6,s6,s6,s6,s7,s7,s7,s7,s8,s8,s8,s8,s9,s9,s9,s9,\
            z1,z1,z1,z1,z2,z2,z2,z2,z3,z3,z3,z3,z4,z4,z4,z4,\
            z5,z5,z5,z5,z6,z6,z6,z6,z7,z7,z7,z7";
        assert_eq!(sorted(&shan_with(&rule)), expected);
    }

    /// 赤牌ありでインスタンスが生成できること
    #[test]
    fn a_shan_with_red_tiles() {
        let rule = Rule {
            red_tiles: counts(1, 2, 3),
            ..Rule::default()
        };
        let expected = "m0,m1,m1,m1,m1,m2,m2,m2,m2,m3,m3,m3,m3,m4,m4,m4,m4,m5,m5,m5,\
            m6,m6,m6,m6,m7,m7,m7,m7,m8,m8,m8,m8,m9,m9,m9,m9,\
            p0,p0,p1,p1,p1,p1,p2,p2,p2,p2,p3,p3,p3,p3,p4,p4,p4,p4,p5,p5,\
            p6,p6,p6,p6,p7,p7,p7,p7,p8,p8,p8,p8,p9,p9,p9,p9,\
            s0,s0,s0,s1,s1,s1,s1,s2,s2,s2,s2,s3,s3,s3,s3,s4,s4,s4,s4,s5,\
            s6,s6,s6,s6,s7,s7,s7,s7,s8,s8,s8,s8,s9,s9,s9,s9,\
            z1,z1,z1,z1,z2,z2,z2,z2,z3,z3,z3,z3,z4,z4,z4,z4,\
            z5,z5,z5,z5,z6,z6,z6,z6,z7,z7,z7,z7";
        assert_eq!(sorted(&shan_with(&rule)), expected);
    }

    /// 同じ種は同じ山、違う種は違う山になること
    #[test]
    fn the_seed_decides_the_shan() {
        let make = |seed| Shan::new(&Rule::default(), &mut Rng::new(Seed(seed)));
        assert_eq!(make(1).pai, make(1).pai);
        assert_ne!(make(1).pai, make(2).pai);
    }

    /// 牌山生成直後の残牌数は122
    #[test]
    fn a_new_shan_has_122_tiles_left() {
        assert_eq!(shan().paishu().get(), 122);
        assert_eq!(TilesLeft::MAX, 122);
    }

    /// 残り枚数は0〜122の範囲だけを表すこと
    #[test]
    fn tiles_left_is_range_checked() {
        assert!(TilesLeft::new(123).is_none());
        assert!(TilesLeft::new(122).is_some());
        assert!(TilesLeft::new(0).unwrap().is_empty());
        assert!(!TilesLeft::new(1).unwrap().is_empty());
    }

    /// 牌山生成直後のドラは1枚
    #[test]
    fn a_new_shan_has_one_dora_indicator() {
        assert_eq!(shan().baopai().len(), 1);
    }

    /// 牌山生成直後は None を返す / 牌山固定後は裏ドラを返す / 裏ドラなしの場合は牌山固定後も None を返す
    #[test]
    fn fubaopai_is_visible_after_close() {
        assert!(shan().fubaopai().is_none());
        let mut w = shan();
        w.close();
        assert_eq!(w.fubaopai().unwrap().len(), 1);
        let mut w = shan_with(&Rule {
            ura_dora: false,
            ..Rule::default()
        });
        w.close();
        assert!(w.fubaopai().is_none());
    }

    /// 牌山生成直後にツモれること / ツモ後に残牌数が減ること
    #[test]
    fn zimo_takes_a_tile() {
        let mut w = shan();
        let before = w.paishu().get();
        w.zimo();
        assert_eq!(w.paishu().get(), before - 1);
    }

    /// 王牌はツモれないこと
    #[test]
    #[should_panic(expected = "山が尽きている")]
    fn zimo_leaves_the_dead_wall() {
        let mut w = shan();
        while !w.paishu().is_empty() {
            w.zimo();
        }
        w.zimo();
    }

    /// 牌山固定後はツモれないこと
    #[test]
    #[should_panic(expected = "山が固定されている")]
    fn zimo_after_close() {
        let mut w = shan();
        w.close();
        w.zimo();
    }

    /// 牌山生成直後に槓ツモできること / 槓ツモ後に残牌数が減ること
    #[test]
    fn gangzimo_takes_a_tile() {
        let mut w = shan();
        let before = w.paishu().get();
        w.gangzimo();
        assert_eq!(w.paishu().get(), before - 1);
    }

    /// 槓ツモ直後はツモれないこと
    #[test]
    #[should_panic(expected = "開槓の前")]
    fn zimo_after_gangzimo() {
        let mut w = shan();
        w.gangzimo();
        w.zimo();
    }

    /// 槓ツモ直後に続けて槓ツモできないこと
    #[test]
    #[should_panic(expected = "開槓の前")]
    fn gangzimo_after_gangzimo() {
        let mut w = shan();
        w.gangzimo();
        w.gangzimo();
    }

    /// ハイテイで槓ツモできないこと
    #[test]
    #[should_panic(expected = "山が尽きている")]
    fn gangzimo_at_the_last_tile() {
        let mut w = shan();
        while !w.paishu().is_empty() {
            w.zimo();
        }
        w.gangzimo();
    }

    /// 牌山固定後は槓ツモできないこと
    #[test]
    #[should_panic(expected = "山が固定されている")]
    fn gangzimo_after_close() {
        let mut w = shan();
        w.close();
        w.gangzimo();
    }

    /// 5つ目の槓ツモができないこと
    #[test]
    #[should_panic(expected = "5つ目の槓")]
    fn a_fifth_gangzimo() {
        let mut w = shan();
        for _ in 0..4 {
            w.gangzimo();
            w.kaigang();
        }
        w.gangzimo();
    }

    /// カンドラなしでも5つ目の槓ツモができないこと
    #[test]
    #[should_panic(expected = "5つ目の槓")]
    fn a_fifth_gangzimo_without_kan_dora() {
        let mut w = shan_with(&Rule {
            kan_dora: false,
            ..Rule::default()
        });
        for _ in 0..4 {
            w.gangzimo();
        }
        assert_eq!(w.baopai().len(), 1);
        w.gangzimo();
    }

    /// 牌山生成直後に開槓できないこと
    #[test]
    #[should_panic(expected = "開槓する槓ツモがない")]
    fn kaigang_without_gangzimo() {
        shan().kaigang();
    }

    /// 開槓によりドラが増えること
    #[test]
    fn kaigang_adds_a_dora_indicator() {
        let mut w = shan();
        w.gangzimo();
        w.kaigang();
        assert_eq!(w.baopai().len(), 2);
    }

    /// 開槓により裏ドラが増えること
    #[test]
    fn kaigang_adds_an_ura_dora_indicator() {
        let mut w = shan();
        w.gangzimo();
        w.kaigang();
        w.close();
        assert_eq!(w.fubaopai().unwrap().len(), 2);
    }

    /// 開槓後はツモできること / 開槓後は槓ツモできること
    #[test]
    fn zimo_and_gangzimo_after_kaigang() {
        let mut w = shan();
        w.gangzimo();
        w.kaigang();
        w.zimo();
        w.gangzimo();
    }

    /// 牌山固定後は開槓できないこと
    #[test]
    #[should_panic(expected = "山が固定されている")]
    fn kaigang_after_close() {
        let mut w = shan();
        w.gangzimo();
        w.close();
        w.kaigang();
    }

    /// カンドラなしの場合は開槓できないこと
    #[test]
    #[should_panic(expected = "開槓する槓ツモがない")]
    fn kaigang_without_kan_dora() {
        let mut w = shan_with(&Rule {
            kan_dora: false,
            ..Rule::default()
        });
        w.gangzimo();
        w.kaigang();
    }

    /// カン裏なしの場合は開槓で裏ドラが増えないこと
    #[test]
    fn kaigang_without_kan_ura_dora() {
        let mut w = shan_with(&Rule {
            kan_ura_dora: false,
            ..Rule::default()
        });
        w.gangzimo();
        w.kaigang();
        w.close();
        assert_eq!(w.fubaopai().unwrap().len(), 1);
    }

    /// 裏ドラなしの場合は開槓で裏ドラ発生しないこと
    #[test]
    fn kaigang_without_ura_dora() {
        let mut w = shan_with(&Rule {
            ura_dora: false,
            ..Rule::default()
        });
        w.gangzimo();
        w.kaigang();
        w.close();
        assert!(w.fubaopai().is_none());
    }

    /// ツモは山の後ろから、槓ツモは前から取ること
    #[test]
    fn zimo_takes_from_the_back_and_gangzimo_from_the_front() {
        let mut w = shan();
        let back = *w.pai.back().unwrap();
        assert_eq!(w.zimo(), back);
        let front = *w.pai.front().unwrap();
        assert_eq!(w.gangzimo(), front);
    }

    /// ドラ表示牌は山の5枚目、裏ドラ表示牌は10枚目で、開槓のときも、槓ツモで前から1枚減った山の同じ位置から取ること
    #[test]
    fn indicators_come_from_fixed_positions() {
        let mut w = shan();
        let (dora, ura_dora) = (w.pai[4], w.pai[9]);
        assert_eq!(w.baopai(), [dora]);
        w.gangzimo();
        let (kan_dora, kan_ura_dora) = (w.pai[4], w.pai[9]);
        w.kaigang();
        assert_eq!(w.baopai(), [dora, kan_dora]);
        w.close();
        assert_eq!(w.fubaopai().unwrap(), [ura_dora, kan_ura_dora]);
    }
}
