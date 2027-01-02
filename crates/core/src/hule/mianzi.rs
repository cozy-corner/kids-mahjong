use super::param::HuleFrom;
use crate::fulou::Fulou;
use crate::pai::{NPai, PaiKind, Rank, Suit, Zipai};
use crate::shoupai::PaiCounts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Jiangpai(PaiKind),
    Shunzi(Suit, Rank),
    Kezi(PaiKind),
    Gangzi(PaiKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wait {
    Danqi,
    Shanpon,
    Ryanmen,
    Kanzhang,
    Bianzhang,
}

impl Shape {
    fn wait(self, hulepai: PaiKind) -> Option<Wait> {
        match (self, hulepai) {
            (Shape::Jiangpai(k), _) if k == hulepai => Some(Wait::Danqi),
            (Shape::Kezi(k), _) if k == hulepai => Some(Wait::Shanpon),
            (Shape::Shunzi(suit, low), PaiKind::Shupai(s, r)) if s == suit => {
                match (low.get(), r.get().checked_sub(low.get())) {
                    (7, Some(0)) | (1, Some(2)) => Some(Wait::Bianzhang),
                    (_, Some(0 | 2)) => Some(Wait::Ryanmen),
                    (_, Some(1)) => Some(Wait::Kanzhang),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(super) fn has_yaojiu(self) -> bool {
        match self {
            Shape::Shunzi(_, low) => matches!(low.get(), 1 | 7),
            Shape::Jiangpai(k) | Shape::Kezi(k) | Shape::Gangzi(k) => k.is_yaojiu(),
        }
    }

    pub(super) fn zipai(self) -> Option<Zipai> {
        match self {
            Shape::Jiangpai(PaiKind::Zipai(h))
            | Shape::Kezi(PaiKind::Zipai(h))
            | Shape::Gangzi(PaiKind::Zipai(h)) => Some(h),
            _ => None,
        }
    }

    pub(super) fn kezi(self) -> Option<PaiKind> {
        match self {
            Shape::Kezi(k) | Shape::Gangzi(k) => Some(k),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Exposure {
    Concealed,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Mianzi {
    pub(super) shape: Shape,
    pub(super) exposure: Exposure,
    pub(super) wait: Option<Wait>,
}

impl Mianzi {
    fn concealed(shape: Shape) -> Mianzi {
        Mianzi {
            shape,
            exposure: Exposure::Concealed,
            wait: None,
        }
    }

    fn open(shape: Shape) -> Mianzi {
        Mianzi {
            shape,
            exposure: Exposure::Open,
            wait: None,
        }
    }

    pub(super) fn is_ankezi(&self, hule_from: HuleFrom) -> bool {
        let completed_by_rong = self.wait.is_some() && hule_from == HuleFrom::Rong;
        self.shape.kezi().is_some() && self.exposure == Exposure::Concealed && !completed_by_rong
    }
}

fn mianzi(suit: Suit, counts: &mut [u8; 9], n: u8) -> Vec<Vec<Shape>> {
    let Some(rank) = Rank::new(n) else {
        return vec![vec![]];
    };
    let i = usize::from(n - 1);
    if counts[i] == 0 {
        return mianzi(suit, counts, n + 1);
    }
    let mut out = Vec::new();
    if i + 2 < counts.len() && counts[i + 1] > 0 && counts[i + 2] > 0 {
        counts[i..i + 3].iter_mut().for_each(|c| *c -= 1);
        for mut rest in mianzi(suit, counts, n) {
            rest.insert(0, Shape::Shunzi(suit, rank));
            out.push(rest);
        }
        counts[i..i + 3].iter_mut().for_each(|c| *c += 1);
    }
    if counts[i] == 3 {
        counts[i] = 0;
        for mut rest in mianzi(suit, counts, n + 1) {
            rest.insert(0, Shape::Kezi(PaiKind::Shupai(suit, rank)));
            out.push(rest);
        }
        counts[i] = 3;
    }
    out
}

fn mianzi_all(counts: &PaiCounts) -> Vec<Vec<Shape>> {
    let mut all = vec![vec![]];
    for suit in Suit::ALL {
        let options = mianzi(suit, &mut counts.suit_counts(suit), 1);
        all = all
            .iter()
            .flat_map(|prefix| {
                options
                    .iter()
                    .map(move |rest| [prefix.as_slice(), rest].concat())
            })
            .collect();
    }
    for zipai in Zipai::ALL {
        let kind = PaiKind::Zipai(zipai);
        match counts[kind].get() {
            0 => {}
            3 => all
                .iter_mut()
                .for_each(|mianzi| mianzi.push(Shape::Kezi(kind))),
            _ => return Vec::new(),
        }
    }
    all
}

fn fulou_mianzi(fulou: &Fulou) -> Mianzi {
    match fulou {
        Fulou::Chi(m) => {
            let (suit, low) = m.lowest();
            Mianzi::open(Shape::Shunzi(suit, low))
        }
        Fulou::Peng(m) => Mianzi::open(Shape::Kezi(m.pai()[0].kind())),
        Fulou::Daminggang(m) => Mianzi::open(Shape::Gangzi(m.called().kind())),
        Fulou::Jiagang(m) => Mianzi::open(Shape::Gangzi(m.added().kind())),
        Fulou::Angang(m) => Mianzi::concealed(Shape::Gangzi(m.pai()[0].kind())),
    }
}

fn add_hulepai(mianzi: &[Mianzi], hulepai: PaiKind) -> Vec<Vec<Mianzi>> {
    let mut out = Vec::new();
    for (i, g) in mianzi.iter().enumerate() {
        if g.exposure == Exposure::Open || (i > 0 && mianzi[i - 1] == *g) {
            continue;
        }
        if let Some(wait) = g.shape.wait(hulepai) {
            let mut with_hulepai = mianzi.to_vec();
            with_hulepai[i].wait = Some(wait);
            out.push(with_hulepai);
        }
    }
    out
}

pub(super) fn hule_mianzi_yiban(
    counts: &PaiCounts,
    fulou: &[Fulou],
    hulepai: PaiKind,
) -> Vec<Vec<Mianzi>> {
    let fulou: Vec<Mianzi> = fulou.iter().map(fulou_mianzi).collect();
    let counts = *counts;
    let mut out = Vec::new();
    for kind in PaiKind::all() {
        let Some(rest) = counts[kind].checked_sub(NPai::TWO) else {
            continue;
        };
        let mut without_jiangpai = counts;
        without_jiangpai[kind] = rest;
        for mm in mianzi_all(&without_jiangpai) {
            let mianzi: Vec<Mianzi> = std::iter::once(Mianzi::concealed(Shape::Jiangpai(kind)))
                .chain(mm.into_iter().map(Mianzi::concealed))
                .chain(fulou.iter().copied())
                .collect();
            out.extend(add_hulepai(&mianzi, hulepai));
        }
    }
    out
}

pub(super) enum Reading {
    Yiban(Vec<Mianzi>),
    Qidui,
}

fn is_qidui(counts: &PaiCounts, fulou: &[Fulou]) -> bool {
    fulou.is_empty()
        && counts
            .iter()
            .all(|(_, n)| n == NPai::ZERO || n == NPai::TWO)
        && counts.iter().filter(|&(_, n)| n == NPai::TWO).count() == 7
}

pub(super) fn hule_mianzi(counts: &PaiCounts, fulou: &[Fulou], hulepai: PaiKind) -> Vec<Reading> {
    let mut out: Vec<Reading> = hule_mianzi_yiban(counts, fulou, hulepai)
        .into_iter()
        .map(Reading::Yiban)
        .collect();
    if is_qidui(counts, fulou) {
        out.push(Reading::Qidui);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pai::Pai;
    use crate::shoupai::Shoupai;
    use crate::shoupai::{ShoupaiCounts, ShoupaiView};

    fn decompose(shoupai: &str, hulepai: &str) -> Vec<Vec<Mianzi>> {
        let shoupai = Shoupai::from_notation(shoupai).unwrap();
        let hulepai = Pai::parse(hulepai).unwrap().kind();
        hule_mianzi_yiban(shoupai.kind_counts(), &shoupai.fulou_list(), hulepai)
    }

    #[test]
    fn each_group_holding_the_hulepai_is_a_reading() {
        assert_eq!(decompose("m22234p456s789z11m2", "m2").len(), 2);
        assert_eq!(decompose("m11222333p789z11m1", "m1").len(), 2);
    }

    #[test]
    fn quads_never_hold_the_hulepai() {
        assert!(decompose("m123p456s789z11,z2222", "z2").is_empty());
        let readings = decompose("m123p456s78z11s9,z2222", "s9");
        assert_eq!(readings.len(), 1);
        assert!(readings[0].iter().any(|g| g.wait.is_some()));
    }

    #[test]
    fn qidui_need_seven_distinct_pairs() {
        let count = |shoupai: &str| {
            let shoupai = Shoupai::from_notation(shoupai).unwrap();
            let r = hule_mianzi(
                shoupai.kind_counts(),
                &shoupai.fulou_list(),
                shoupai.zimo_pai().unwrap().kind(),
            );
            let qidui = r.iter().filter(|r| matches!(r, Reading::Qidui)).count();
            (r.len() - qidui, qidui)
        };
        assert_eq!(count("m223344p556677s88"), (1, 1));
        assert_eq!(count("m2255p88s1166z1155"), (0, 1));
        assert_eq!(count("m2222p88s1166z1155"), (0, 0));
    }

    #[test]
    fn incomplete_shoupai_have_no_reading() {
        assert!(decompose("m123p456s789z12z3", "z3").is_empty());
        assert!(decompose("m123p456s789z1112", "z2").is_empty());
    }

    fn waiting_mianzi(shape: Shape, wait: Option<Wait>) -> Mianzi {
        Mianzi {
            shape,
            exposure: Exposure::Concealed,
            wait,
        }
    }

    fn kind(s: &str) -> PaiKind {
        Pai::parse(s).unwrap().kind()
    }

    fn shunzi(suit: Suit, low: u8) -> Shape {
        Shape::Shunzi(suit, Rank::new(low).unwrap())
    }

    /// 複数の和了形としない(順子優先)
    #[test]
    fn a_run_before_a_triplet_is_not_a_second_reading() {
        assert_eq!(
            decompose("m111123p789999z1z1", "z1"),
            [vec![
                waiting_mianzi(Shape::Jiangpai(kind("z1")), Some(Wait::Danqi)),
                waiting_mianzi(shunzi(Suit::Man, 1), None),
                waiting_mianzi(Shape::Kezi(kind("m1")), None),
                waiting_mianzi(shunzi(Suit::Pin, 7), None),
                waiting_mianzi(Shape::Kezi(kind("p9")), None),
            ]]
        );
    }

    /// 複数の和了形(暗刻を含む形)
    #[test]
    fn a_shoupai_with_triplets_has_a_reading_for_each_pair() {
        let m123 = waiting_mianzi(shunzi(Suit::Man, 1), Some(Wait::Ryanmen));
        let p567 = waiting_mianzi(shunzi(Suit::Pin, 5), None);
        assert_eq!(
            decompose("m23p567s33345666m1", "m1"),
            [
                vec![
                    waiting_mianzi(Shape::Jiangpai(kind("s3")), None),
                    m123,
                    p567,
                    waiting_mianzi(shunzi(Suit::Sou, 3), None),
                    waiting_mianzi(Shape::Kezi(kind("s6")), None),
                ],
                vec![
                    waiting_mianzi(Shape::Jiangpai(kind("s6")), None),
                    m123,
                    p567,
                    waiting_mianzi(Shape::Kezi(kind("s3")), None),
                    waiting_mianzi(shunzi(Suit::Sou, 4), None),
                ],
            ]
        );
    }
}
