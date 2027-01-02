//! 向聴数と待ち牌の計算。

use crate::pai::{NPai, Pai, PaiKind};
use crate::shoupai::{ShoupaiView, WaitingZimo};
pub(crate) use shape::XiangtingShape;

/// 向聴数。聴牌になるまでに必要な、牌の入れ替えの最少回数。和了形は -1、聴牌は 0。範囲は -1〜13。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Xiangting(i8);

impl Xiangting {
    const THIRTEEN: Xiangting = Xiangting(13);
    pub(crate) const COMPLETE: Xiangting = Xiangting(-1);
    pub(crate) const TINGPAI: Xiangting = Xiangting(0);

    /// `n` から向聴数を作る。-1〜13 の範囲外なら `None`。
    pub fn new(n: i8) -> Option<Xiangting> {
        (-1..=13).contains(&n).then_some(Xiangting(n))
    }

    /// 向聴数を数値で返す。
    pub fn get(self) -> i8 {
        self.0
    }

    fn lowered(self) -> Xiangting {
        if self == Xiangting::COMPLETE {
            self
        } else {
            Xiangting(self.0 - 1)
        }
    }

    fn lowered_by(self, steps: u8) -> Xiangting {
        (0..steps).fold(self, |xiangting, _| xiangting.lowered())
    }
}

const SUIT_LEN: usize = 9;

#[derive(Clone, Copy, Default)]
struct Groups {
    mianzi: u8,
    dazi: u8,
    guli: u8,
}

impl Groups {
    fn with_mianzi(self) -> Groups {
        Groups {
            mianzi: self.mianzi + 1,
            ..self
        }
    }
}

impl std::ops::Add for Groups {
    type Output = Groups;

    fn add(self, other: Groups) -> Groups {
        Groups {
            mianzi: self.mianzi + other.mianzi,
            dazi: self.dazi + other.dazi,
            guli: self.guli + other.guli,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Split {
    a: Groups,
    b: Groups,
}

fn calc_xiangting(mut m: u8, mut d: u8, mut g: u8, has_jiangpai: bool) -> Xiangting {
    let n = if has_jiangpai { 4 } else { 5 };
    if m > 4 {
        d += m - 4;
        m = 4;
    }
    if m + d > 4 {
        g += m + d - 4;
        d = 4 - m;
    }
    if m + d + g > n {
        g = n - m - d;
    }
    if has_jiangpai {
        d += 1;
    }
    Xiangting::THIRTEEN.lowered_by(m * 3 + d * 2 + g)
}

fn dazi(suit: &[u8; SUIT_LEN]) -> Split {
    let mut pai = 0;
    let mut dazi = 0;
    let mut guli = 0;
    for n in 0..SUIT_LEN {
        pai += suit[n];
        if n + 2 < SUIT_LEN && suit[n + 1] == 0 && suit[n + 2] == 0 {
            dazi += pai >> 1;
            guli += pai % 2;
            pai = 0;
        }
    }
    dazi += pai >> 1;
    guli += pai % 2;
    let x = Groups {
        mianzi: 0,
        dazi,
        guli,
    };
    Split { a: x, b: x }
}

fn merge(max: &mut Split, r: Split) {
    if r.a.guli < max.a.guli || r.a.guli == max.a.guli && r.a.dazi < max.a.dazi {
        max.a = r.a;
    }
    if r.b.mianzi > max.b.mianzi || r.b.mianzi == max.b.mianzi && r.b.dazi > max.b.dazi {
        max.b = r.b;
    }
}

fn mianzi(suit: &mut [u8; SUIT_LEN], n: usize) -> Split {
    if n >= SUIT_LEN {
        return dazi(suit);
    }
    let mut max = mianzi(suit, n + 1);

    if n + 2 < SUIT_LEN && suit[n] > 0 && suit[n + 1] > 0 && suit[n + 2] > 0 {
        suit[n] -= 1;
        suit[n + 1] -= 1;
        suit[n + 2] -= 1;
        let mut r = mianzi(suit, n);
        suit[n] += 1;
        suit[n + 1] += 1;
        suit[n + 2] += 1;
        r.a = r.a.with_mianzi();
        r.b = r.b.with_mianzi();
        merge(&mut max, r);
    }

    if suit[n] >= 3 {
        suit[n] -= 3;
        let mut r = mianzi(suit, n + 1);
        suit[n] += 3;
        r.a = r.a.with_mianzi();
        r.b = r.b.with_mianzi();
        merge(&mut max, r);
    }

    max
}

mod shape {
    use super::{Groups, Split, Xiangting, calc_xiangting, mianzi};
    use crate::fulou::NFulou;
    use crate::pai::{NPai, PaiKind, Suit, Zipai};
    use crate::shoupai::{PaiCounts, ShoupaiCounts, ShoupaiView};

    fn mianzi_all(counts: &PaiCounts, n_fulou: NFulou, has_jiangpai: bool) -> Xiangting {
        let mut splits = [Split::default(); 3];
        for (split, suit) in splits.iter_mut().zip(Suit::ALL) {
            *split = mianzi(&mut counts.suit_counts(suit), 0);
        }

        let mut z = Groups::default();
        for zipai in Zipai::ALL {
            match counts[PaiKind::Zipai(zipai)].get() {
                3.. => z.mianzi += 1,
                2 => z.dazi += 1,
                1 => z.guli += 1,
                0 => {}
            }
        }

        let mut min = Xiangting::THIRTEEN;
        for m in [splits[0].a, splits[0].b] {
            for p in [splits[1].a, splits[1].b] {
                for s in [splits[2].a, splits[2].b] {
                    let after_fulou = Groups {
                        mianzi: n_fulou.get(),
                        ..Groups::default()
                    };
                    let x = after_fulou + m + p + s + z;
                    min = min.min(calc_xiangting(x.mianzi, x.dazi, x.guli, has_jiangpai));
                }
            }
        }
        min
    }

    fn yiban(counts: &PaiCounts, n_fulou: NFulou) -> Xiangting {
        let mut min = mianzi_all(counts, n_fulou, false);
        for kind in PaiKind::all() {
            let mut work = *counts;
            if let Some(rest) = work[kind].checked_sub(NPai::TWO) {
                work[kind] = rest;
                min = min.min(mianzi_all(&work, n_fulou, true));
            }
        }
        min
    }

    fn guoshi(counts: &PaiCounts) -> Xiangting {
        let mut kinds = 0;
        let mut has_jiangpai = false;
        for (kind, c) in counts.iter() {
            if kind.is_yaojiu() {
                if c >= NPai::ONE {
                    kinds += 1;
                }
                if c >= NPai::TWO {
                    has_jiangpai = true;
                }
            }
        }
        Xiangting::THIRTEEN.lowered_by(kinds + u8::from(has_jiangpai))
    }

    fn qidui(counts: &PaiCounts) -> Xiangting {
        let mut duizi = 0;
        let mut guli = 0;
        for (_, c) in counts.iter() {
            if c >= NPai::TWO {
                duizi += 1;
            } else if c == NPai::ONE {
                guli += 1;
            }
        }
        duizi = duizi.min(7);
        if duizi + guli > 7 {
            guli = 7 - duizi;
        }
        Xiangting::THIRTEEN.lowered_by(duizi * 2 + guli)
    }

    /// 向聴数を数える形。手の内の牌の枚数は書き換えられるが、副露の数と状態は元の手牌のまま。
    pub(crate) struct XiangtingShape<'a, S> {
        counts: PaiCounts,
        shoupai: &'a S,
    }

    impl<'a, S: ShoupaiView> XiangtingShape<'a, S> {
        pub(crate) fn of(shoupai: &'a S) -> Self {
            XiangtingShape {
                counts: *shoupai.kind_counts(),
                shoupai,
            }
        }

        pub(crate) fn counts(&self) -> &PaiCounts {
            &self.counts
        }

        pub(crate) fn with(&self, edit: impl FnOnce(&mut PaiCounts)) -> Self {
            let mut counts = self.counts;
            edit(&mut counts);
            XiangtingShape { counts, ..*self }
        }

        pub(crate) fn yiban(&self) -> Xiangting {
            self.shoupai
                .adjust_xiangting(yiban(&self.counts, self.shoupai.n_fulou()))
        }

        pub(crate) fn guoshi(&self) -> Option<Xiangting> {
            (self.shoupai.n_fulou().get() == 0).then(|| guoshi(&self.counts))
        }

        pub(crate) fn qidui(&self) -> Option<Xiangting> {
            (self.shoupai.n_fulou().get() == 0).then(|| qidui(&self.counts))
        }

        pub(crate) fn xiangting(&self) -> Xiangting {
            [self.guoshi(), self.qidui()]
                .into_iter()
                .flatten()
                .fold(self.yiban(), Xiangting::min)
        }
    }
}

/// 面子と雀頭で作る一般形の向聴数を返す。
pub fn xiangting_yiban(shoupai: &impl ShoupaiView) -> Xiangting {
    XiangtingShape::of(shoupai).yiban()
}

/// 国士無双の向聴数を返す。副露があれば `None`。
pub fn xiangting_guoshi(shoupai: &impl ShoupaiView) -> Option<Xiangting> {
    XiangtingShape::of(shoupai).guoshi()
}

/// 七対子の向聴数を返す。副露があれば `None`。
pub fn xiangting_qidui(shoupai: &impl ShoupaiView) -> Option<Xiangting> {
    XiangtingShape::of(shoupai).qidui()
}

/// 一般形・国士無双・七対子のうち、最も小さい向聴数を返す。
pub fn xiangting(shoupai: &impl ShoupaiView) -> Xiangting {
    XiangtingShape::of(shoupai).xiangting()
}

/// ツモ待ちの手牌の待ち牌を返す。引くと向聴数が下がる牌の種類を並べる。
pub fn tingpai(shoupai: &WaitingZimo) -> Vec<Pai> {
    let shape = XiangtingShape::of(shoupai);
    let current = shape.xiangting();
    let mut waits = Vec::new();
    for kind in PaiKind::all() {
        let Some(more) = shape.counts()[kind].checked_add(NPai::ONE) else {
            continue;
        };
        if shape.with(|counts| counts[kind] = more).xiangting() < current {
            waits.push(Pai::plain(kind));
        }
    }
    waits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shoupai::Shoupai;
    use crate::shoupai::testing::{self, waiting_zimo};

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    fn sh(n: i8) -> Xiangting {
        Xiangting::new(n).unwrap()
    }

    fn waits(s: &str) -> Vec<String> {
        tingpai(&waiting_zimo(s))
            .iter()
            .map(Pai::to_string)
            .collect()
    }

    #[test]
    fn shanten_range_is_checked() {
        assert!(Xiangting::new(-2).is_none());
        assert!(Xiangting::new(14).is_none());
        assert_eq!(Xiangting::new(-1).unwrap().get(), -1);
        assert_eq!(Xiangting::new(13).unwrap().get(), 13);
    }

    #[test]
    fn lowering_stops_at_a_complete_shoupai() {
        assert_eq!(Xiangting::THIRTEEN.lowered_by(0), Xiangting::THIRTEEN);
        assert_eq!(Xiangting::THIRTEEN.lowered_by(13), Xiangting::TINGPAI);
        assert_eq!(Xiangting::THIRTEEN.lowered_by(14), Xiangting::COMPLETE);
        assert_eq!(Xiangting::COMPLETE.lowered(), Xiangting::COMPLETE);
    }

    #[test]
    fn yiban_cases() {
        let cases = [
            ("", 13),
            ("m123p406s789z1122", 0),
            ("m123p456s789z11222", -1),
            ("m123p456s789z2,z111=", 0),
            ("m12389p456s12789z1", 1),
            ("m12389p456s1289z11", 1),
            ("m133345568z23677", 2),
            ("p234s567,m222=,p0-67", 1),
            ("p222345z1234567", 4),
            ("p2344456z123456", 4),
            ("p11222345z12345", 3),
            ("p2234556788z123", 2),
            ("m11122,p123-,s12-3,z111=,", 0),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_yiban(&shoupai(s)), sh(n), "{s}");
        }
    }

    #[test]
    fn guoshi_cases() {
        let cases = [
            ("", 13),
            ("m23455p345s45678", 13),
            ("m189p12s249z12345", 4),
            ("m119p12s299z12345", 3),
            ("m11p19s19z1234567", 0),
            ("m19p19s19z1234567", 0),
            ("m119p19s19z1234567", -1),
            ("m119p19s19z12345", 1),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_guoshi(&shoupai(s)), Some(sh(n)), "{s}");
        }
        assert_eq!(xiangting_guoshi(&shoupai("m19p19s19z1234,z777=")), None);
    }

    #[test]
    fn qidui_cases() {
        let cases = [
            ("", 13),
            ("m19p19s19z1234567", 6),
            ("m1188p288s05z1111", 2),
            ("m1188p2388s05z111", 1),
            ("m1188p288s055z111", 2),
            ("m1188p288s05z1177", 0),
            ("m1188p288s05z1177p2", -1),
            ("m1188s05z1122", 3),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_qidui(&shoupai(s)), Some(sh(n)), "{s}");
        }
        assert_eq!(xiangting_qidui(&shoupai("m1188p288s05z2,z111=")), None);
    }

    #[test]
    fn minimum_of_all_forms() {
        assert_eq!(xiangting(&shoupai("m123p406s789z1122")), sh(0));
        assert_eq!(xiangting(&shoupai("m19p19s19z1234567")), sh(0));
        assert_eq!(xiangting(&shoupai("m1188p288s05z1177")), sh(0));
        assert_eq!(xiangting(&shoupai("m123p456s789z2,z111=")), sh(0));
    }

    #[test]
    fn a_complete_shoupai_right_after_fulou_is_tingpai() {
        assert_eq!(xiangting(&shoupai("m123p456s789z22,z111=,")), sh(0));
        assert_eq!(
            xiangting(&testing::after_fulou("m123p456s789z22,z111=,")),
            sh(0)
        );
    }

    #[test]
    fn tingpai_cases() {
        assert_eq!(waits("m123p456s789z1234"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(waits("m123p456z1234,s789-"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(
            waits("m19p19s19z1234567"),
            [
                "m1", "m9", "p1", "p9", "s1", "s9", "z1", "z2", "z3", "z4", "z5", "z6", "z7"
            ]
        );
        assert_eq!(waits("m1234444p456s789"), ["m1"]);
        assert_eq!(waits("m13p456s789z11,m2222"), ["m2"]);
        assert_eq!(
            waits("m11155p2278s66z17"),
            ["m5", "p2", "p6", "p7", "p8", "p9", "s6", "z1", "z7"]
        );
    }
}
