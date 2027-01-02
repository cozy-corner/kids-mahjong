//! 手牌の型と、その表記の読み書き。

use crate::fulou::{
    Angang, Chi, Daminggang, Fulou, FulouMianzi, Gang, Jiagang, NFulou, Peng, Relative,
};
use crate::pai::{N_KIND, NPai, Pai, PaiKind, ParseError, Rank, Shupai, Suit, ZIPAI_LETTER, Zipai};
use crate::rule::Kuikae;
use crate::xiangting::Xiangting;
use std::ops::{Index, IndexMut};

const FULL_SHOUPAI: usize = 14;

/// 打牌の出どころ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DapaiFrom {
    /// 手の内から出す（手出し）。
    Shouqie,
    /// ツモ牌をそのまま出す（ツモ切り）。
    Moqie,
}

/// 打牌。切る牌と、手出しかツモ切りかを持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Dapai {
    /// 切る牌。
    pub pai: Pai,
    /// 手出しかツモ切りか。
    pub from: DapaiFrom,
}

/// ツモ後の打牌。ツモ切りはツモ牌を出すので、牌を持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ZimoDapai {
    /// 手出し。
    Shouqie(Pai),
    /// ツモ切り。
    Moqie,
}

impl ZimoDapai {
    /// 打牌を通知の値から読む。ツモ牌でない牌のツモ切りは panic する。
    fn from_dapai(dapai: Dapai, zimo: Pai) -> ZimoDapai {
        match dapai.from {
            DapaiFrom::Shouqie => ZimoDapai::Shouqie(dapai.pai),
            DapaiFrom::Moqie => {
                assert_eq!(dapai.pai, zimo, "ツモ牌でない牌はツモ切りできない");
                ZimoDapai::Moqie
            }
        }
    }

    /// 打つ牌。1枚しかないツモ牌の手出しは panic する。
    fn pai(self, bingpai: &Bingpai, zimo: Pai) -> Pai {
        match self {
            ZimoDapai::Shouqie(pai) => {
                assert!(
                    pai != zimo || bingpai.pai().iter().filter(|&&t| t == pai).count() > 1,
                    "ツモ牌は手出しできない"
                );
                pai
            }
            ZimoDapai::Moqie => zimo,
        }
    }
}

/// 打牌がリーチの宣言を伴うか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DapaiKind {
    /// 通常の打牌。
    Normal,
    /// リーチを宣言する打牌。
    Lizhi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PaiCounts([NPai; N_KIND]);

impl PaiCounts {
    pub(crate) fn new() -> PaiCounts {
        PaiCounts([NPai::ZERO; N_KIND])
    }

    pub(crate) fn slot(kind: PaiKind) -> usize {
        let suit_start = |suit: Suit| match suit {
            Suit::Man => 0,
            Suit::Pin => Rank::ALL.len(),
            Suit::Sou => Rank::ALL.len() * 2,
        };
        match kind {
            PaiKind::Shupai(suit, rank) => suit_start(suit) + usize::from(rank.get()) - 1,
            PaiKind::Zipai(zipai) => {
                Rank::ALL.len() * Suit::ALL.len()
                    + match zipai {
                        Zipai::East => 0,
                        Zipai::South => 1,
                        Zipai::West => 2,
                        Zipai::North => 3,
                        Zipai::White => 4,
                        Zipai::Green => 5,
                        Zipai::Red => 6,
                    }
            }
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (PaiKind, NPai)> + '_ {
        PaiKind::all().map(|kind| (kind, self[kind]))
    }

    pub(crate) fn total(&self) -> usize {
        self.0.iter().map(|n| usize::from(n.get())).sum()
    }

    pub(crate) fn suit_counts(&self, suit: Suit) -> [u8; 9] {
        Rank::ALL.map(|rank| self[PaiKind::Shupai(suit, rank)].get())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct HongpaiCounts {
    man: NPai,
    pin: NPai,
    sou: NPai,
}

impl HongpaiCounts {
    pub(crate) fn new(man: NPai, pin: NPai, sou: NPai) -> HongpaiCounts {
        HongpaiCounts { man, pin, sou }
    }

    fn add(&mut self, suit: Suit) -> Result<(), ParseError> {
        self[suit] = self[suit]
            .checked_add(NPai::ONE)
            .ok_or(ParseError::TooMany)?;
        Ok(())
    }

    pub(crate) fn take(&mut self, suit: Suit) -> bool {
        match self[suit].checked_sub(NPai::ONE) {
            Some(rest) => {
                self[suit] = rest;
                true
            }
            None => false,
        }
    }
}

impl Index<Suit> for HongpaiCounts {
    type Output = NPai;

    fn index(&self, suit: Suit) -> &NPai {
        match suit {
            Suit::Man => &self.man,
            Suit::Pin => &self.pin,
            Suit::Sou => &self.sou,
        }
    }
}

impl IndexMut<Suit> for HongpaiCounts {
    fn index_mut(&mut self, suit: Suit) -> &mut NPai {
        match suit {
            Suit::Man => &mut self.man,
            Suit::Pin => &mut self.pin,
            Suit::Sou => &mut self.sou,
        }
    }
}

impl Index<PaiKind> for PaiCounts {
    type Output = NPai;

    fn index(&self, kind: PaiKind) -> &NPai {
        &self.0[PaiCounts::slot(kind)]
    }
}

impl IndexMut<PaiKind> for PaiCounts {
    fn index_mut(&mut self, kind: PaiKind) -> &mut NPai {
        &mut self.0[PaiCounts::slot(kind)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChiOrPeng {
    Chi(Chi),
    Peng(Peng),
}

impl ChiOrPeng {
    fn own(&self) -> Vec<Pai> {
        match self {
            ChiOrPeng::Chi(chi) => chi.own().map(Pai::from).to_vec(),
            ChiOrPeng::Peng(peng) => peng.own().to_vec(),
        }
    }

    fn fulou(self) -> Fulou {
        match self {
            ChiOrPeng::Chi(chi) => Fulou::Chi(chi),
            ChiOrPeng::Peng(peng) => Fulou::Peng(peng),
        }
    }

    fn deny(self, kuikae: Kuikae) -> Vec<PaiKind> {
        if kuikae == Kuikae::SujiAndGenbutsu {
            return Vec::new();
        }
        match self {
            ChiOrPeng::Peng(peng) => vec![peng.pai()[0].kind()],
            ChiOrPeng::Chi(chi) => {
                let called = Pai::from(chi.called()).kind();
                let mut forbidden = vec![called];
                if kuikae == Kuikae::Forbidden {
                    let n = chi.called().rank().get();
                    let own = chi.own().map(|t| t.rank().get());
                    let suji = if own.iter().all(|&r| n < r) {
                        n.checked_add(3)
                    } else if own.iter().all(|&r| n > r) {
                        n.checked_sub(3)
                    } else {
                        None
                    };
                    forbidden.extend(
                        suji.and_then(Rank::new)
                            .map(|rank| PaiKind::Shupai(chi.called().suit(), rank)),
                    );
                }
                forbidden
            }
        }
    }
}

mod sealed {
    use super::{Fulou, HongpaiCounts, Pai, PaiCounts};
    use crate::xiangting::Xiangting;

    /// 手の内の牌。ツモ牌も含む。
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Bingpai {
        pub(super) counts: PaiCounts,
        pub(super) hongpai: HongpaiCounts,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Zimo {
        Pai(Pai),
        Fulou,
    }

    pub trait Sealed {
        fn bingpai(&self) -> &Bingpai;
        fn fulou_vec(&self) -> Vec<Fulou>;
        fn fulou_len(&self) -> usize;
        fn zimo_state(&self) -> Option<Zimo>;
        fn lizhi(&self) -> bool;
        fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting;
    }
}

use sealed::{Bingpai, Sealed, Zimo};

fn capacity(n_fulou: NFulou) -> usize {
    FULL_SHOUPAI - usize::from(n_fulou.get()) * 3
}

fn parse_pai(s: &str) -> Result<Vec<Pai>, ParseError> {
    let mut pai = Vec::new();
    let mut suit: Option<char> = None;
    let mut run_has_pai = true;
    for c in s.chars() {
        if c == ZIPAI_LETTER || Suit::from_letter(c).is_some() {
            if !run_has_pai {
                return Err(ParseError::InvalidPai);
            }
            suit = Some(c);
            run_has_pai = false;
        } else {
            let suit = suit.ok_or(ParseError::InvalidPai)?;
            pai.push(Pai::from_chars(suit, c)?);
            run_has_pai = true;
        }
    }
    if run_has_pai {
        Ok(pai)
    } else {
        Err(ParseError::InvalidPai)
    }
}

impl Bingpai {
    fn new() -> Bingpai {
        Bingpai {
            counts: PaiCounts::new(),
            hongpai: HongpaiCounts::default(),
        }
    }

    fn pai(&self) -> Vec<Pai> {
        let mut pai = Vec::new();
        let mut hongpai = self.hongpai;
        for (kind, n) in self.counts.iter() {
            pai.extend((0..n.get()).map(|_| match kind {
                PaiKind::Shupai(suit, rank) if rank.get() == 5 && hongpai.take(suit) => {
                    Pai::hongpai(suit)
                }
                _ => Pai::plain(kind),
            }));
        }
        pai
    }

    fn get_dapai(&self, zimo: Option<Pai>, forbidden: &[PaiKind]) -> Vec<Dapai> {
        let mut pai = self.pai();
        if let Some(zimo) = zimo
            && let Some(pos) = pai.iter().position(|t| *t == zimo)
        {
            pai.remove(pos);
        }
        pai.dedup();
        let mut dapai: Vec<Dapai> = pai
            .into_iter()
            .filter(|t| !forbidden.contains(&t.kind()))
            .map(|pai| Dapai {
                pai,
                from: DapaiFrom::Shouqie,
            })
            .collect();
        dapai.extend(zimo.map(|pai| Dapai {
            pai,
            from: DapaiFrom::Moqie,
        }));
        dapai
    }

    fn get_chi_mianzi(
        &self,
        fulou_len: usize,
        pai: Pai,
        from: Relative,
        kuikae: Kuikae,
    ) -> Vec<Chi> {
        let Ok(called) = Shupai::try_from(pai) else {
            return Vec::new();
        };
        let Some(after) = NFulou::new(fulou_len + 1) else {
            return Vec::new();
        };
        if from != Relative::Prev {
            return Vec::new();
        }
        let suit = called.suit();
        let n = called.rank().get();
        let remaining = capacity(after);
        let around = |d: i8| n.checked_add_signed(d);
        let count = |d: i8| around(d).map_or(0, |r| self.count_of(suit, r));
        let mut chis = Vec::new();
        for (a, b, suji) in [(-2, -1, Some(-3)), (-1, 1, None), (1, 2, Some(3))] {
            let (Some(a), Some(b)) = (around(a), around(b)) else {
                continue;
            };
            if self.count_of(suit, a) == 0 || self.count_of(suit, b) == 0 {
                continue;
            }
            let forbidden = match kuikae {
                Kuikae::Forbidden => count(0) + suji.map_or(0, &count),
                Kuikae::Suji => count(0),
                Kuikae::SujiAndGenbutsu => 0,
            };
            if forbidden >= remaining {
                continue;
            }
            for x in self.shupai_variants(suit, a) {
                for y in self.shupai_variants(suit, b) {
                    if let Ok(chi) = Chi::new(called, [x, y]) {
                        chis.push(chi);
                    }
                }
            }
        }
        chis
    }

    fn get_peng_mianzi(&self, pai: Pai, from: Relative) -> Vec<Peng> {
        let kind = pai.kind();
        let count = self.counts[kind].get();
        if count < 2 {
            return Vec::new();
        }
        let plain = Pai::plain(kind);
        let pairs = match kind {
            PaiKind::Shupai(suit, rank) if rank.get() == 5 => {
                let hongpai = Pai::hongpai(suit);
                let n_hongpai = self.hongpai[suit].get();
                let plains = count.saturating_sub(n_hongpai);
                let mut pairs = Vec::new();
                if n_hongpai >= 2 {
                    pairs.push([hongpai, hongpai]);
                }
                if n_hongpai >= 1 && plains >= 1 {
                    pairs.push([plain, hongpai]);
                }
                if plains >= 2 {
                    pairs.push([plain, plain]);
                }
                pairs
            }
            _ => vec![[plain, plain]],
        };
        pairs
            .into_iter()
            .filter_map(|own| Peng::new(own, pai, from).ok())
            .collect()
    }

    fn get_daminggang_mianzi(&self, pai: Pai, from: Relative) -> Vec<Daminggang> {
        let kind = pai.kind();
        if self.counts[kind].get() != 3 {
            return Vec::new();
        }
        let gang = <[Pai; 3]>::try_from(self.pai_of(kind))
            .ok()
            .and_then(|own| Daminggang::new(own, pai, from).ok());
        gang.into_iter().collect()
    }

    fn angang_of(&self, kind: PaiKind) -> Option<Angang> {
        <[Pai; 4]>::try_from(self.pai_of(kind))
            .ok()
            .and_then(|pai| Angang::new(pai).ok())
    }

    fn jiagang_of(&self, fulou: &[Fulou], kind: PaiKind) -> Vec<Gang> {
        if self.counts[kind].get() == 0 {
            return Vec::new();
        }
        let added = match kind {
            PaiKind::Shupai(suit, rank) if rank.get() == 5 && self.hongpai[suit].get() > 0 => {
                Pai::hongpai(suit)
            }
            _ => Pai::plain(kind),
        };
        fulou
            .iter()
            .filter_map(|fulou| match fulou {
                Fulou::Peng(peng) if peng.pai()[0].kind() == kind => {
                    Jiagang::new(*peng, added).ok()
                }
                _ => None,
            })
            .map(Gang::from)
            .collect()
    }

    fn get_gang_mianzi(&self, fulou: &[Fulou]) -> Vec<Gang> {
        let mut mianzi = Vec::new();
        for kind in PaiKind::all() {
            if self.counts[kind].get() == 4 {
                mianzi.extend(self.angang_of(kind).map(Gang::from));
            } else {
                mianzi.extend(self.jiagang_of(fulou, kind));
            }
        }
        mianzi
    }

    fn count_of(&self, suit: Suit, rank: u8) -> usize {
        Rank::new(rank).map_or(0, |rank| {
            usize::from(self.counts[PaiKind::Shupai(suit, rank)].get())
        })
    }

    fn pai_of(&self, kind: PaiKind) -> Vec<Pai> {
        (0..self.counts[kind].get())
            .map(|i| match kind {
                PaiKind::Shupai(suit, rank) if rank.get() == 5 && i < self.hongpai[suit].get() => {
                    Pai::hongpai(suit)
                }
                _ => Pai::plain(kind),
            })
            .collect()
    }

    fn shupai_variants(&self, suit: Suit, rank: u8) -> Vec<Shupai> {
        let Some(rank) = Rank::new(rank) else {
            return Vec::new();
        };
        let total = self.counts[PaiKind::Shupai(suit, rank)].get();
        let n_hongpai = if rank.get() == 5 {
            self.hongpai[suit].get()
        } else {
            0
        };
        let mut pai = Vec::new();
        if n_hongpai > 0 {
            pai.extend(Shupai::try_from(Pai::hongpai(suit)).ok());
        }
        if total > n_hongpai {
            let plain = Pai::plain(PaiKind::Shupai(suit, rank));
            pai.extend(Shupai::try_from(plain).ok());
        }
        pai
    }

    fn increase(&mut self, pai: Pai) {
        let kind = pai.kind();
        let count = self.counts[kind]
            .checked_add(NPai::ONE)
            .expect("同じ牌は手の内に4枚まで");
        if let (true, PaiKind::Shupai(suit, _)) = (pai.is_hongpai(), kind) {
            self.hongpai.add(suit).expect("赤牌は手の内に4枚まで");
        }
        self.counts[kind] = count;
    }

    /// 手の内から1枚取り除く。手の内になければ、手牌を変えず false を返す。
    fn decrease(&mut self, pai: Pai) -> bool {
        let kind = pai.kind();
        let Some(rest) = self.counts[kind].checked_sub(NPai::ONE) else {
            return false;
        };
        if let PaiKind::Shupai(suit, rank) = kind {
            if pai.is_hongpai() {
                if !self.hongpai.take(suit) {
                    return false;
                }
            } else if rank.get() == 5 && self.counts[kind] <= self.hongpai[suit] {
                return false;
            }
        }
        self.counts[kind] = rest;
        true
    }

    /// 全部を手の内から取り除く。1枚でも手の内になければ、手牌を変えず false を返す。
    fn decrease_all(&mut self, pai: &[Pai]) -> bool {
        let saved = (self.counts, self.hongpai);
        for &pai in pai {
            if !self.decrease(pai) {
                (self.counts, self.hongpai) = saved;
                return false;
            }
        }
        true
    }
}

/// 鳴いた面子を1つ以上含む副露の列。
#[derive(Debug, Clone, PartialEq, Eq)]
struct OpenFulou(Vec<Fulou>);

impl OpenFulou {
    fn new(fulou: Vec<Fulou>) -> Option<OpenFulou> {
        fulou
            .iter()
            .any(|m| !matches!(m, Fulou::Angang(_)))
            .then_some(OpenFulou(fulou))
    }
}

fn open_fulou(fulou: Vec<Fulou>) -> OpenFulou {
    OpenFulou::new(fulou).expect("鳴いた面子がある")
}

fn angang_fulou(angangs: &[Angang]) -> Vec<Fulou> {
    angangs
        .iter()
        .map(|&a| Fulou::from(Gang::from(a)))
        .collect()
}

/// 鳴いていない手牌。副露は暗槓だけで、リーチを宣言できる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenqianShoupai {
    bingpai: Bingpai,
    fulou: Vec<Angang>,
}

/// リーチをかけた手牌。副露は暗槓だけで、他家の打牌を副露できない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LizhiShoupai {
    bingpai: Bingpai,
    fulou: Vec<Angang>,
}

/// 鳴いた手牌。リーチできない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FulouShoupai {
    bingpai: Bingpai,
    fulou: OpenFulou,
}

/// ツモ後の手牌。打牌（`dapai`）か、カン（`gang`）をする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZimoShoupai<S> {
    shoupai: S,
    pai: Pai,
}

/// ツモ待ちの手牌。牌を引く（`zimo`）か、他家の打牌を副露する（中の型の `fulou`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitingZimo {
    /// 鳴いていない。
    Menqian(MenqianShoupai),
    /// 鳴いた。
    Fulou(FulouShoupai),
    /// リーチ中。
    Lizhi(LizhiShoupai),
}

/// ツモ後の手牌。打牌とカンは、中の型にある。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AfterZimo {
    /// 鳴いていない。
    Menqian(ZimoShoupai<MenqianShoupai>),
    /// 鳴いた。
    Fulou(ZimoShoupai<FulouShoupai>),
    /// リーチ中。
    Lizhi(ZimoShoupai<LizhiShoupai>),
}

/// 副露直後の手牌。打牌（`dapai`）だけをする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterFulou {
    bingpai: Bingpai,
    fulou: Vec<Fulou>,
    called: ChiOrPeng,
}

/// 手牌。状態ごとの型のどれか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shoupai {
    /// ツモ待ち。
    WaitingZimo(WaitingZimo),
    /// ツモ後。
    AfterZimo(AfterZimo),
    /// 副露直後。
    AfterFulou(AfterFulou),
}

impl Shoupai {
    /// 表記から手牌を読む。副露は `,` 区切りで、手牌の末尾の `*` がリーチ。
    /// 牌が不正なら `ParseError::InvalidPai`。副露が不正なとき、リーチなのに暗槓以外の副露があるとき、
    /// 副露直後なのにリーチ中か、最後の副露がチーでもポンでもないときは `ParseError::InvalidFulou`。
    /// 手の内の枚数が副露の数に対して多すぎるとき、または同じ牌が5枚以上のときは `ParseError::TooMany`。
    pub fn from_notation(s: &str) -> Result<Shoupai, ParseError> {
        let mut parts = s.split(',');
        let bingpai = parts.next().unwrap_or_default();
        let (bingpai, lizhi) = match bingpai.strip_suffix('*') {
            Some(rest) => (rest, true),
            None => (bingpai, false),
        };
        let pai_list = parse_pai(bingpai)?;

        let mut fulou = Vec::new();
        let mut after_fulou = false;
        let rest: Vec<&str> = parts.collect();
        for (i, part) in rest.iter().enumerate() {
            if part.is_empty() && i + 1 == rest.len() && i > 0 {
                after_fulou = true;
            } else {
                fulou.push(Fulou::parse(part)?);
            }
        }

        let angangs: Option<Vec<Angang>> = fulou
            .iter()
            .map(|m| match m {
                Fulou::Angang(a) => Some(*a),
                _ => None,
            })
            .collect();
        if lizhi && (angangs.is_none() || after_fulou) {
            return Err(ParseError::InvalidFulou);
        }

        let n_fulou = NFulou::new(fulou.len()).ok_or(ParseError::TooMany)?;
        let capacity = capacity(n_fulou);
        if pai_list.len() > capacity {
            return Err(ParseError::TooMany);
        }

        let mut bingpai = Bingpai::new();
        for t in &pai_list {
            bingpai.counts[t.kind()] = bingpai.counts[t.kind()]
                .checked_add(NPai::ONE)
                .ok_or(ParseError::TooMany)?;
            if let (true, PaiKind::Shupai(suit, _)) = (t.is_hongpai(), t.kind()) {
                bingpai.hongpai.add(suit)?;
            }
        }
        let mut total = bingpai.counts;
        for m in &fulou {
            for t in m.pai() {
                total[t.kind()] = total[t.kind()]
                    .checked_add(NPai::ONE)
                    .ok_or(ParseError::TooMany)?;
            }
        }

        if after_fulou {
            if pai_list.len() != capacity {
                return Err(ParseError::InvalidFulou);
            }
            let called = match fulou.pop() {
                Some(Fulou::Chi(chi)) => ChiOrPeng::Chi(chi),
                Some(Fulou::Peng(peng)) => ChiOrPeng::Peng(peng),
                _ => return Err(ParseError::InvalidFulou),
            };
            return Ok(Shoupai::AfterFulou(AfterFulou {
                bingpai,
                fulou,
                called,
            }));
        }

        let waiting = match angangs {
            Some(angangs) if lizhi => WaitingZimo::Lizhi(LizhiShoupai {
                bingpai,
                fulou: angangs,
            }),
            Some(angangs) => WaitingZimo::Menqian(MenqianShoupai {
                bingpai,
                fulou: angangs,
            }),
            None => WaitingZimo::Fulou(FulouShoupai {
                bingpai,
                fulou: open_fulou(fulou),
            }),
        };
        Ok(match pai_list.last() {
            Some(&pai) if pai_list.len() == capacity => Shoupai::AfterZimo(match waiting {
                WaitingZimo::Menqian(shoupai) => AfterZimo::Menqian(ZimoShoupai { shoupai, pai }),
                WaitingZimo::Fulou(shoupai) => AfterZimo::Fulou(ZimoShoupai { shoupai, pai }),
                WaitingZimo::Lizhi(shoupai) => AfterZimo::Lizhi(ZimoShoupai { shoupai, pai }),
            }),
            _ => Shoupai::WaitingZimo(waiting),
        })
    }
}

impl WaitingZimo {
    /// 配牌の13枚から、副露のないツモ待ちの手牌を作る。同じ牌が5枚以上なら panic する。
    pub fn new(pai: [Pai; 13]) -> WaitingZimo {
        let mut bingpai = Bingpai::new();
        for pai in pai {
            bingpai.increase(pai);
        }
        WaitingZimo::Menqian(MenqianShoupai {
            bingpai,
            fulou: Vec::new(),
        })
    }

    /// 牌をツモる。同じ牌が手の内に4枚ある場合は panic する。
    pub fn zimo(self, pai: Pai) -> AfterZimo {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.zimo(pai).into(),
            WaitingZimo::Fulou(shoupai) => shoupai.zimo(pai).into(),
            WaitingZimo::Lizhi(shoupai) => shoupai.zimo(pai).into(),
        }
    }

    /// 副露できる手牌の、手の内の牌と副露の数。リーチ中は `None`。
    fn openable(&self) -> Option<(&Bingpai, usize)> {
        match self {
            WaitingZimo::Menqian(shoupai) => Some((&shoupai.bingpai, shoupai.fulou.len())),
            WaitingZimo::Fulou(shoupai) => Some((&shoupai.bingpai, shoupai.fulou.0.len())),
            WaitingZimo::Lizhi(_) => None,
        }
    }

    /// 上家の打牌 `pai` をチーする候補。
    /// 赤5を使う候補と使わない候補は別に返す。`kuikae` で、チーの後に打てる牌がなくなる候補を除く。
    pub fn get_chi_mianzi(&self, pai: Pai, from: Relative, kuikae: Kuikae) -> Vec<Chi> {
        self.openable().map_or_else(Vec::new, |(bingpai, len)| {
            bingpai.get_chi_mianzi(len, pai, from, kuikae)
        })
    }

    /// 他家の打牌 `pai` をポンする候補。赤5を使う候補と使わない候補は別に返す。
    pub fn get_peng_mianzi(&self, pai: Pai, from: Relative) -> Vec<Peng> {
        self.openable()
            .map_or_else(Vec::new, |(bingpai, _)| bingpai.get_peng_mianzi(pai, from))
    }

    /// 他家の打牌 `pai` を大明槓する候補。リーチ中は候補がない。
    pub fn get_daminggang_mianzi(&self, pai: Pai, from: Relative) -> Vec<Daminggang> {
        self.openable().map_or_else(Vec::new, |(bingpai, _)| {
            bingpai.get_daminggang_mianzi(pai, from)
        })
    }
}

impl AfterZimo {
    /// ツモ牌。
    pub fn zimo(&self) -> Pai {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.pai,
            AfterZimo::Fulou(shoupai) => shoupai.pai,
            AfterZimo::Lizhi(shoupai) => shoupai.pai,
        }
    }

    /// ツモ牌をそのまま打つ。
    pub(crate) fn moqie(self) -> WaitingZimo {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.dapai(ZimoDapai::Moqie, DapaiKind::Normal),
            AfterZimo::Fulou(shoupai) => shoupai.dapai(ZimoDapai::Moqie).into(),
            AfterZimo::Lizhi(shoupai) => shoupai.dapai().into(),
        }
    }

    /// 打牌の候補を、手の内の牌の順に返し、ツモ切りを最後に置く。リーチ中の候補はツモ切りだけ。
    pub fn get_dapai(&self) -> Vec<Dapai> {
        match self {
            AfterZimo::Lizhi(shoupai) => vec![shoupai.moqie()],
            _ => self.bingpai().get_dapai(Some(self.zimo()), &[]),
        }
    }

    /// ツモ牌のあとの加槓・暗槓の候補。リーチ中の暗槓は、ツモ牌と同じ牌の4枚だけ。
    pub fn get_gang_mianzi(&self) -> Vec<Gang> {
        match self {
            AfterZimo::Lizhi(shoupai) => shoupai
                .shoupai
                .bingpai
                .angang_of(shoupai.pai.kind())
                .map(Gang::from)
                .into_iter()
                .collect(),
            _ => self.bingpai().get_gang_mianzi(&self.fulou_vec()),
        }
    }
}

/// 鳴いて副露する。チー・ポンは副露直後、大明槓はツモ待ちになる。手の内にない牌を使う場合は panic する。
fn fulou(mut bingpai: Bingpai, mut fulou: Vec<Fulou>, mianzi: FulouMianzi) -> Shoupai {
    let called = match mianzi {
        FulouMianzi::Chi(chi) => ChiOrPeng::Chi(chi),
        FulouMianzi::Peng(peng) => ChiOrPeng::Peng(peng),
        FulouMianzi::Daminggang(gang) => {
            assert!(bingpai.decrease_all(&gang.own()), "手の内にない牌");
            fulou.push(mianzi.into());
            return Shoupai::WaitingZimo(WaitingZimo::Fulou(FulouShoupai {
                bingpai,
                fulou: open_fulou(fulou),
            }));
        }
    };
    assert!(bingpai.decrease_all(&called.own()), "手の内にない牌");
    Shoupai::AfterFulou(AfterFulou {
        bingpai,
        fulou,
        called,
    })
}

impl MenqianShoupai {
    /// 牌をツモる。同じ牌が手の内に4枚ある場合は panic する。
    pub fn zimo(mut self, pai: Pai) -> ZimoShoupai<MenqianShoupai> {
        self.bingpai.increase(pai);
        ZimoShoupai { shoupai: self, pai }
    }

    /// チー・ポン・大明槓で副露する。手の内にない牌を使う場合は panic する。
    pub fn fulou(self, mianzi: FulouMianzi) -> Shoupai {
        fulou(self.bingpai, angang_fulou(&self.fulou), mianzi)
    }
}

impl FulouShoupai {
    /// 牌をツモる。同じ牌が手の内に4枚ある場合は panic する。
    pub fn zimo(mut self, pai: Pai) -> ZimoShoupai<FulouShoupai> {
        self.bingpai.increase(pai);
        ZimoShoupai { shoupai: self, pai }
    }

    /// チー・ポン・大明槓で副露する。手の内にない牌を使う場合は panic する。
    pub fn fulou(self, mianzi: FulouMianzi) -> Shoupai {
        fulou(self.bingpai, self.fulou.0, mianzi)
    }
}

impl LizhiShoupai {
    /// 牌をツモる。同じ牌が手の内に4枚ある場合は panic する。
    pub fn zimo(mut self, pai: Pai) -> ZimoShoupai<LizhiShoupai> {
        self.bingpai.increase(pai);
        ZimoShoupai { shoupai: self, pai }
    }
}

impl ZimoShoupai<MenqianShoupai> {
    /// 牌を打つ。`kind` が `DapaiKind::Lizhi` ならリーチを宣言する。手の内にない牌、1枚しかないツモ牌の手出しは panic する。
    pub(crate) fn dapai(self, dapai: ZimoDapai, kind: DapaiKind) -> WaitingZimo {
        let zimo = self.pai;
        let MenqianShoupai {
            mut bingpai,
            fulou: angangs,
        } = self.shoupai;
        let pai = dapai.pai(&bingpai, zimo);
        assert!(bingpai.decrease(pai), "手の内にない牌");
        match kind {
            DapaiKind::Normal => WaitingZimo::Menqian(MenqianShoupai {
                bingpai,
                fulou: angangs,
            }),
            DapaiKind::Lizhi => WaitingZimo::Lizhi(LizhiShoupai {
                bingpai,
                fulou: angangs,
            }),
        }
    }

    /// 暗槓する。手の内にない牌を使う場合は panic する。
    pub fn gang(self, angang: Angang) -> MenqianShoupai {
        let mut shoupai = self.shoupai;
        assert!(
            shoupai.bingpai.decrease_all(&angang.pai()),
            "手の内にない牌"
        );
        shoupai.fulou.push(angang);
        shoupai
    }
}

impl ZimoShoupai<FulouShoupai> {
    /// 牌を打つ。手の内にない牌、1枚しかないツモ牌の手出しは panic する。
    pub(crate) fn dapai(self, dapai: ZimoDapai) -> FulouShoupai {
        let zimo = self.pai;
        let mut shoupai = self.shoupai;
        let pai = dapai.pai(&shoupai.bingpai, zimo);
        assert!(shoupai.bingpai.decrease(pai), "手の内にない牌");
        shoupai
    }

    /// 加槓・暗槓でカンする。元のポンがない加槓、または手の内にない牌を使う場合は panic する。
    pub fn gang(self, gang: Gang) -> FulouShoupai {
        let mut shoupai = self.shoupai;
        match gang {
            Gang::Angang(angang) => {
                assert!(
                    shoupai.bingpai.decrease_all(&angang.pai()),
                    "手の内にない牌"
                );
                shoupai.fulou.0.push(gang.into());
            }
            Gang::Jiagang(jiagang) => {
                let index = shoupai
                    .fulou
                    .0
                    .iter()
                    .position(|m| *m == Fulou::Peng(jiagang.peng()))
                    .expect("元のポンがない");
                assert!(shoupai.bingpai.decrease(jiagang.added()), "手の内にない牌");
                shoupai.fulou.0[index] = gang.into();
            }
        }
        shoupai
    }
}

impl ZimoShoupai<LizhiShoupai> {
    fn moqie(&self) -> Dapai {
        Dapai {
            pai: self.pai,
            from: DapaiFrom::Moqie,
        }
    }

    /// ツモ牌をそのまま打つ。
    pub fn dapai(self) -> LizhiShoupai {
        let mut shoupai = self.shoupai;
        assert!(shoupai.bingpai.decrease(self.pai), "手の内にない牌");
        shoupai
    }

    /// ツモ牌を暗槓する。ツモ牌と同じ牌が手の内に4枚なければ panic する。
    pub fn gang(self) -> LizhiShoupai {
        let mut shoupai = self.shoupai;
        let angang = shoupai
            .bingpai
            .angang_of(self.pai.kind())
            .expect("ツモ牌が4枚ない");
        assert!(
            shoupai.bingpai.decrease_all(&angang.pai()),
            "手の内にない牌"
        );
        shoupai.fulou.push(angang);
        shoupai
    }
}

impl AfterFulou {
    /// 牌を打つ。手の内にない牌なら panic する。
    pub(crate) fn dapai(self, pai: Pai) -> FulouShoupai {
        let mut bingpai = self.bingpai;
        assert!(bingpai.decrease(pai), "手の内にない牌");
        let mut fulou = self.fulou;
        fulou.push(self.called.fulou());
        FulouShoupai {
            bingpai,
            fulou: open_fulou(fulou),
        }
    }

    /// 打牌の候補を、手の内の牌の順に返す。`kuikae` で許されない牌を除く。
    pub fn get_dapai(&self, kuikae: Kuikae) -> Vec<Dapai> {
        self.bingpai.get_dapai(None, &self.called.deny(kuikae))
    }
}

/// 打牌の値で手牌を進める。その手牌の型にない打牌（打牌待ちでない手、鳴いた手のリーチ、リーチ中の手出し、ツモ牌と合わない手出し・ツモ切り）は panic する。
pub(crate) fn dapai_shoupai(shoupai: Shoupai, dapai: Dapai, kind: DapaiKind) -> WaitingZimo {
    let normal = || assert_eq!(kind, DapaiKind::Normal, "この手牌はリーチを宣言できない");
    match shoupai {
        Shoupai::AfterZimo(AfterZimo::Menqian(shoupai)) => {
            let dapai = ZimoDapai::from_dapai(dapai, shoupai.pai);
            shoupai.dapai(dapai, kind)
        }
        Shoupai::AfterZimo(AfterZimo::Fulou(shoupai)) => {
            normal();
            let dapai = ZimoDapai::from_dapai(dapai, shoupai.pai);
            shoupai.dapai(dapai).into()
        }
        Shoupai::AfterZimo(AfterZimo::Lizhi(shoupai)) => {
            normal();
            assert_eq!(dapai, shoupai.moqie(), "リーチ中はツモ切り");
            shoupai.dapai().into()
        }
        Shoupai::AfterFulou(shoupai) => {
            normal();
            assert_eq!(dapai.from, DapaiFrom::Shouqie, "副露直後はツモ切りできない");
            shoupai.dapai(dapai.pai).into()
        }
        Shoupai::WaitingZimo(_) => panic!("ツモ牌か副露直後の牌がない"),
    }
}

/// 副露の値で手牌を進める。リーチ中の手牌は panic する。
pub(crate) fn fulou_shoupai(shoupai: WaitingZimo, fulou: FulouMianzi) -> Shoupai {
    match shoupai {
        WaitingZimo::Menqian(shoupai) => shoupai.fulou(fulou),
        WaitingZimo::Fulou(shoupai) => shoupai.fulou(fulou),
        WaitingZimo::Lizhi(_) => panic!("リーチ中は副露できない"),
    }
}

/// カンの値で手牌を進める。その手牌の型にないカンは panic する。
pub(crate) fn gang_shoupai(shoupai: AfterZimo, gang: Gang) -> WaitingZimo {
    match shoupai {
        AfterZimo::Menqian(shoupai) => match gang {
            Gang::Angang(angang) => shoupai.gang(angang).into(),
            Gang::Jiagang(_) => panic!("元のポンがない"),
        },
        AfterZimo::Fulou(shoupai) => shoupai.gang(gang).into(),
        AfterZimo::Lizhi(shoupai) => {
            let angang = shoupai
                .shoupai
                .bingpai
                .angang_of(shoupai.pai.kind())
                .map(Gang::from);
            assert_eq!(Some(gang), angang, "リーチ中はツモ牌の暗槓だけ");
            shoupai.gang().into()
        }
    }
}

/// 手牌の読み取り。状態は型で表し、状態を進める操作はその型にだけある。このクレートの型だけが実装する。
pub trait ShoupaiView: Sealed {
    /// リーチをかけているか。
    fn is_lizhi(&self) -> bool {
        self.lizhi()
    }

    /// 副露の列を、表記の順に返す。
    fn fulou_list(&self) -> Vec<Fulou> {
        self.fulou_vec()
    }

    /// 門前か。副露がないか、暗槓だけなら true。
    fn is_menqian(&self) -> bool {
        self.fulou_vec()
            .iter()
            .all(|m| matches!(m, Fulou::Angang(_)))
    }

    /// ツモった牌。ツモ牌がない手牌と、副露直後の手牌は `None`。
    fn zimo_pai(&self) -> Option<Pai> {
        match self.zimo_state() {
            Some(Zimo::Pai(pai)) => Some(pai),
            _ => None,
        }
    }

    /// 副露していない牌。理牌順で、ツモ牌も含む。
    fn bingpai_pai(&self) -> Vec<Pai> {
        self.bingpai().pai()
    }

    /// 手牌を表記に書き出す。`from_notation` で読み直すと同じ手牌になる。
    fn to_notation(&self) -> String {
        let mut pai = self.bingpai().pai();
        let mut separate = None;
        if let Some(Zimo::Pai(zimo)) = self.zimo_state()
            && pai.last() != Some(&zimo)
            && let Some(pos) = pai.iter().position(|t| *t == zimo)
        {
            separate = Some(pai.remove(pos));
        }

        let mut out = String::new();
        let mut current = None;
        for t in &pai {
            let letter = t.kind().suit_letter();
            if current != Some(letter) {
                out.push(letter);
                current = Some(letter);
            }
            out.push(t.digit());
        }
        if let Some(t) = separate {
            out.push_str(&t.to_string());
        }
        if self.lizhi() {
            out.push('*');
        }
        for m in &self.fulou_vec() {
            out.push(',');
            out.push_str(&m.to_string());
        }
        if self.zimo_state() == Some(Zimo::Fulou) {
            out.push(',');
        }
        out
    }
}

pub(crate) trait ShoupaiCounts: ShoupaiView {
    fn n_fulou(&self) -> NFulou {
        NFulou::new(self.fulou_len()).expect("副露は4つまで")
    }

    fn kind_counts(&self) -> &PaiCounts {
        &self.bingpai().counts
    }

    fn has_zimo_state(&self) -> bool {
        self.zimo_state().is_some()
    }

    fn awaits_pai(&self) -> bool {
        self.zimo_state().is_none() && capacity(self.n_fulou()) == self.kind_counts().total() + 1
    }
}

impl<T: ShoupaiView> ShoupaiCounts for T {}

impl Sealed for MenqianShoupai {
    fn bingpai(&self) -> &Bingpai {
        &self.bingpai
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        angang_fulou(&self.fulou)
    }

    fn fulou_len(&self) -> usize {
        self.fulou.len()
    }

    fn zimo_state(&self) -> Option<Zimo> {
        None
    }

    fn lizhi(&self) -> bool {
        false
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl ShoupaiView for MenqianShoupai {}

impl Sealed for LizhiShoupai {
    fn bingpai(&self) -> &Bingpai {
        &self.bingpai
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        angang_fulou(&self.fulou)
    }

    fn fulou_len(&self) -> usize {
        self.fulou.len()
    }

    fn zimo_state(&self) -> Option<Zimo> {
        None
    }

    fn lizhi(&self) -> bool {
        true
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl ShoupaiView for LizhiShoupai {}

impl Sealed for FulouShoupai {
    fn bingpai(&self) -> &Bingpai {
        &self.bingpai
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        self.fulou.0.clone()
    }

    fn fulou_len(&self) -> usize {
        self.fulou.0.len()
    }

    fn zimo_state(&self) -> Option<Zimo> {
        None
    }

    fn lizhi(&self) -> bool {
        false
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl ShoupaiView for FulouShoupai {}

impl<S: Sealed> Sealed for ZimoShoupai<S> {
    fn bingpai(&self) -> &Bingpai {
        self.shoupai.bingpai()
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        self.shoupai.fulou_vec()
    }

    fn fulou_len(&self) -> usize {
        self.shoupai.fulou_len()
    }

    fn zimo_state(&self) -> Option<Zimo> {
        Some(Zimo::Pai(self.pai))
    }

    fn lizhi(&self) -> bool {
        self.shoupai.lizhi()
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl<S: Sealed> ShoupaiView for ZimoShoupai<S> {}

impl Sealed for AfterFulou {
    fn bingpai(&self) -> &Bingpai {
        &self.bingpai
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        let mut fulou = self.fulou.clone();
        fulou.push(self.called.fulou());
        fulou
    }

    fn fulou_len(&self) -> usize {
        self.fulou.len() + 1
    }

    fn zimo_state(&self) -> Option<Zimo> {
        Some(Zimo::Fulou)
    }

    fn lizhi(&self) -> bool {
        false
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        if xiangting == Xiangting::COMPLETE {
            Xiangting::TINGPAI
        } else {
            xiangting
        }
    }
}

impl ShoupaiView for AfterFulou {}

impl Sealed for WaitingZimo {
    fn bingpai(&self) -> &Bingpai {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.bingpai(),
            WaitingZimo::Fulou(shoupai) => shoupai.bingpai(),
            WaitingZimo::Lizhi(shoupai) => shoupai.bingpai(),
        }
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.fulou_vec(),
            WaitingZimo::Fulou(shoupai) => shoupai.fulou_vec(),
            WaitingZimo::Lizhi(shoupai) => shoupai.fulou_vec(),
        }
    }

    fn fulou_len(&self) -> usize {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.fulou_len(),
            WaitingZimo::Fulou(shoupai) => shoupai.fulou_len(),
            WaitingZimo::Lizhi(shoupai) => shoupai.fulou_len(),
        }
    }

    fn zimo_state(&self) -> Option<Zimo> {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.zimo_state(),
            WaitingZimo::Fulou(shoupai) => shoupai.zimo_state(),
            WaitingZimo::Lizhi(shoupai) => shoupai.zimo_state(),
        }
    }

    fn lizhi(&self) -> bool {
        match self {
            WaitingZimo::Menqian(shoupai) => shoupai.lizhi(),
            WaitingZimo::Fulou(shoupai) => shoupai.lizhi(),
            WaitingZimo::Lizhi(shoupai) => shoupai.lizhi(),
        }
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl ShoupaiView for WaitingZimo {}

impl Sealed for AfterZimo {
    fn bingpai(&self) -> &Bingpai {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.bingpai(),
            AfterZimo::Fulou(shoupai) => shoupai.bingpai(),
            AfterZimo::Lizhi(shoupai) => shoupai.bingpai(),
        }
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.fulou_vec(),
            AfterZimo::Fulou(shoupai) => shoupai.fulou_vec(),
            AfterZimo::Lizhi(shoupai) => shoupai.fulou_vec(),
        }
    }

    fn fulou_len(&self) -> usize {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.fulou_len(),
            AfterZimo::Fulou(shoupai) => shoupai.fulou_len(),
            AfterZimo::Lizhi(shoupai) => shoupai.fulou_len(),
        }
    }

    fn zimo_state(&self) -> Option<Zimo> {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.zimo_state(),
            AfterZimo::Fulou(shoupai) => shoupai.zimo_state(),
            AfterZimo::Lizhi(shoupai) => shoupai.zimo_state(),
        }
    }

    fn lizhi(&self) -> bool {
        match self {
            AfterZimo::Menqian(shoupai) => shoupai.lizhi(),
            AfterZimo::Fulou(shoupai) => shoupai.lizhi(),
            AfterZimo::Lizhi(shoupai) => shoupai.lizhi(),
        }
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        xiangting
    }
}

impl ShoupaiView for AfterZimo {}

impl Sealed for Shoupai {
    fn bingpai(&self) -> &Bingpai {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.bingpai(),
            Shoupai::AfterZimo(shoupai) => shoupai.bingpai(),
            Shoupai::AfterFulou(shoupai) => shoupai.bingpai(),
        }
    }

    fn fulou_vec(&self) -> Vec<Fulou> {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.fulou_vec(),
            Shoupai::AfterZimo(shoupai) => shoupai.fulou_vec(),
            Shoupai::AfterFulou(shoupai) => shoupai.fulou_vec(),
        }
    }

    fn fulou_len(&self) -> usize {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.fulou_len(),
            Shoupai::AfterZimo(shoupai) => shoupai.fulou_len(),
            Shoupai::AfterFulou(shoupai) => shoupai.fulou_len(),
        }
    }

    fn zimo_state(&self) -> Option<Zimo> {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.zimo_state(),
            Shoupai::AfterZimo(shoupai) => shoupai.zimo_state(),
            Shoupai::AfterFulou(shoupai) => shoupai.zimo_state(),
        }
    }

    fn lizhi(&self) -> bool {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.lizhi(),
            Shoupai::AfterZimo(shoupai) => shoupai.lizhi(),
            Shoupai::AfterFulou(shoupai) => shoupai.lizhi(),
        }
    }

    fn adjust_xiangting(&self, xiangting: Xiangting) -> Xiangting {
        match self {
            Shoupai::WaitingZimo(shoupai) => shoupai.adjust_xiangting(xiangting),
            Shoupai::AfterZimo(shoupai) => shoupai.adjust_xiangting(xiangting),
            Shoupai::AfterFulou(shoupai) => shoupai.adjust_xiangting(xiangting),
        }
    }
}

impl ShoupaiView for Shoupai {}

impl From<MenqianShoupai> for WaitingZimo {
    fn from(shoupai: MenqianShoupai) -> WaitingZimo {
        WaitingZimo::Menqian(shoupai)
    }
}

impl From<ZimoShoupai<MenqianShoupai>> for AfterZimo {
    fn from(shoupai: ZimoShoupai<MenqianShoupai>) -> AfterZimo {
        AfterZimo::Menqian(shoupai)
    }
}

impl From<FulouShoupai> for WaitingZimo {
    fn from(shoupai: FulouShoupai) -> WaitingZimo {
        WaitingZimo::Fulou(shoupai)
    }
}

impl From<ZimoShoupai<FulouShoupai>> for AfterZimo {
    fn from(shoupai: ZimoShoupai<FulouShoupai>) -> AfterZimo {
        AfterZimo::Fulou(shoupai)
    }
}

impl From<LizhiShoupai> for WaitingZimo {
    fn from(shoupai: LizhiShoupai) -> WaitingZimo {
        WaitingZimo::Lizhi(shoupai)
    }
}

impl From<ZimoShoupai<LizhiShoupai>> for AfterZimo {
    fn from(shoupai: ZimoShoupai<LizhiShoupai>) -> AfterZimo {
        AfterZimo::Lizhi(shoupai)
    }
}

impl From<WaitingZimo> for Shoupai {
    fn from(shoupai: WaitingZimo) -> Shoupai {
        Shoupai::WaitingZimo(shoupai)
    }
}

impl From<AfterZimo> for Shoupai {
    fn from(shoupai: AfterZimo) -> Shoupai {
        Shoupai::AfterZimo(shoupai)
    }
}

impl From<AfterFulou> for Shoupai {
    fn from(shoupai: AfterFulou) -> Shoupai {
        Shoupai::AfterFulou(shoupai)
    }
}

/// 他のモジュールのテストが、表記から状態ごとの手牌を作るための関数。
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub(crate) fn waiting_zimo(s: &str) -> WaitingZimo {
        match Shoupai::from_notation(s).unwrap() {
            Shoupai::WaitingZimo(shoupai) => shoupai,
            _ => panic!("ツモ待ちではない: {s}"),
        }
    }

    pub(crate) fn after_zimo(s: &str) -> AfterZimo {
        match Shoupai::from_notation(s).unwrap() {
            Shoupai::AfterZimo(shoupai) => shoupai,
            _ => panic!("ツモ後ではない: {s}"),
        }
    }

    pub(crate) fn after_fulou(s: &str) -> AfterFulou {
        match Shoupai::from_notation(s).unwrap() {
            Shoupai::AfterFulou(shoupai) => shoupai,
            _ => panic!("副露直後ではない: {s}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_counts_hold_each_kind_separately() {
        let mut counts = PaiCounts::new();
        for (i, kind) in PaiKind::all().enumerate() {
            counts[kind] = NPai::new(u8::try_from(i % 5).unwrap()).unwrap();
        }
        for (i, (kind, n)) in counts.iter().enumerate() {
            assert_eq!(n.get(), u8::try_from(i % 5).unwrap());
            assert_eq!(counts[kind], n);
        }
        assert_eq!(counts.total(), (0..N_KIND).map(|i| i % 5).sum::<usize>());
        let first_sou = PaiKind::Shupai(Suit::Sou, Rank::ALL[0]);
        assert_eq!(counts.suit_counts(Suit::Sou)[0], counts[first_sou].get());
    }

    #[test]
    fn red_counts_are_kept_per_suit() {
        let mut hongpai = HongpaiCounts::default();
        assert!(!hongpai.take(Suit::Man));
        assert_eq!(hongpai.add(Suit::Pin), Ok(()));
        assert_eq!(hongpai[Suit::Pin], NPai::ONE);
        assert_eq!(hongpai[Suit::Man], NPai::ZERO);
        assert!(hongpai.take(Suit::Pin));
        assert!(!hongpai.take(Suit::Pin));
        for _ in 0..4 {
            assert_eq!(hongpai.add(Suit::Sou), Ok(()));
        }
        assert_eq!(hongpai.add(Suit::Sou), Err(ParseError::TooMany));
    }

    fn roundtrip(s: &str) {
        assert_eq!(Shoupai::from_notation(s).unwrap().to_notation(), s, "{s}");
    }

    #[test]
    fn lizhi_flag() {
        let h = Shoupai::from_notation("m123p456s789z1122*").unwrap();
        assert!(h.is_lizhi());
        assert_eq!(h.to_notation(), "m123p456s789z1122*");
        assert!(
            !Shoupai::from_notation("m123p456s789z1122")
                .unwrap()
                .is_lizhi()
        );
    }

    #[test]
    fn red_tiles_are_preserved() {
        roundtrip("m055");
        roundtrip("m123p0s789z1122");
        roundtrip("m1234p1234s1234z1m0");
    }

    #[test]
    fn zimo_pai_is_kept_apart() {
        roundtrip("m1234p1234s123z11m5");
    }

    #[test]
    fn awaits_tile_needs_one_tile_short_of_a_full_shoupai() {
        assert!(
            Shoupai::from_notation("m123p456s789z1122")
                .unwrap()
                .awaits_pai()
        );
        assert!(
            Shoupai::from_notation("m123p456z1122,s7-89")
                .unwrap()
                .awaits_pai()
        );
        assert!(
            !Shoupai::from_notation("m123p456s789z1122z2")
                .unwrap()
                .awaits_pai()
        );
        assert!(
            !Shoupai::from_notation("m123p456s789z1")
                .unwrap()
                .awaits_pai()
        );
        assert!(
            !Shoupai::from_notation("m123p456z11222,s7-89,")
                .unwrap()
                .awaits_pai()
        );
    }

    #[test]
    fn invalid_shoupai() {
        assert_eq!(Shoupai::from_notation("z8"), Err(ParseError::InvalidPai));
        assert_eq!(Shoupai::from_notation("z0"), Err(ParseError::InvalidPai));
        assert_eq!(Shoupai::from_notation("m1a"), Err(ParseError::InvalidPai));
        assert_eq!(Shoupai::from_notation("123"), Err(ParseError::InvalidPai));
        assert_eq!(Shoupai::from_notation("m11111"), Err(ParseError::TooMany));
        assert_eq!(
            Shoupai::from_notation("m1111,m111+"),
            Err(ParseError::TooMany)
        );
        assert_eq!(
            Shoupai::from_notation("m123p456s789z1122m12"),
            Err(ParseError::TooMany)
        );
    }

    #[test]
    fn invalid_fulou() {
        for s in ["m123,m135-", "m123,z888=", "m123,,m555=", "m123,"] {
            assert_eq!(
                Shoupai::from_notation(s),
                Err(ParseError::InvalidFulou),
                "{s}"
            );
        }
    }

    #[test]
    fn lizhi_requires_closed_shoupai() {
        for s in [
            "m123p456s78z11*,m555=",
            "m123p456s78z11*,m1-23",
            "m123p456s78z11*,m5555+",
            "m123p456s78z11*,m555=5",
        ] {
            assert_eq!(
                Shoupai::from_notation(s),
                Err(ParseError::InvalidFulou),
                "{s}"
            );
        }
        assert!(
            Shoupai::from_notation("m123p456s78z11*,m5555")
                .unwrap()
                .is_lizhi()
        );
    }

    #[test]
    fn chi_normalization_survives_roundtrip() {
        let a = Shoupai::from_notation("m123,m1-32").unwrap();
        let b = Shoupai::from_notation(&a.to_notation()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_notation(), "m123,m1-23");
    }

    #[test]
    fn leftover_characters_are_rejected() {
        for s in ["m123x", "m123*x", "m123 ", "m123p"] {
            assert_eq!(
                Shoupai::from_notation(s),
                Err(ParseError::InvalidPai),
                "{s}"
            );
        }
        for s in ["m123,m555=x", "m123,m1-23x", "m123,m5555+x", "m123,m555=5x"] {
            assert_eq!(
                Shoupai::from_notation(s),
                Err(ParseError::InvalidFulou),
                "{s}"
            );
        }
    }

    /// 状態ごとの型の操作を、`Shoupai` 1つに対する操作として書くための、テスト用の窓口。
    /// 状態に合わない操作は panic し、候補は `None` にする。
    trait StateOps {
        fn zimo(&mut self, pai: Pai);
        fn dapai(&mut self, dapai: Dapai, kind: DapaiKind);
        fn fulou(&mut self, fulou: FulouMianzi);
        fn gang(&mut self, gang: Gang);
        fn get_dapai(&self, kuikae: Kuikae) -> Option<Vec<Dapai>>;
        fn get_chi_mianzi(&self, pai: Pai, from: Relative, kuikae: Kuikae) -> Option<Vec<Chi>>;
        fn get_peng_mianzi(&self, pai: Pai, from: Relative) -> Option<Vec<Peng>>;
        fn get_daminggang_mianzi(&self, pai: Pai, from: Relative) -> Option<Vec<Daminggang>>;
        fn get_gang_mianzi(&self) -> Option<Vec<Gang>>;
    }

    impl StateOps for Shoupai {
        fn zimo(&mut self, pai: Pai) {
            let Shoupai::WaitingZimo(shoupai) = self.clone() else {
                panic!("ツモ待ちではない");
            };
            *self = shoupai.zimo(pai).into();
        }

        fn dapai(&mut self, dapai: Dapai, kind: DapaiKind) {
            *self = dapai_shoupai(self.clone(), dapai, kind).into();
        }

        fn fulou(&mut self, fulou: FulouMianzi) {
            let Shoupai::WaitingZimo(shoupai) = self.clone() else {
                panic!("ツモ待ちではない");
            };
            *self = fulou_shoupai(shoupai, fulou);
        }

        fn gang(&mut self, gang: Gang) {
            let Shoupai::AfterZimo(shoupai) = self.clone() else {
                panic!("ツモ後ではない");
            };
            *self = gang_shoupai(shoupai, gang).into();
        }

        fn get_dapai(&self, kuikae: Kuikae) -> Option<Vec<Dapai>> {
            match self {
                Shoupai::AfterZimo(shoupai) => Some(shoupai.get_dapai()),
                Shoupai::AfterFulou(shoupai) => Some(shoupai.get_dapai(kuikae)),
                Shoupai::WaitingZimo(_) => None,
            }
        }

        fn get_chi_mianzi(&self, pai: Pai, from: Relative, kuikae: Kuikae) -> Option<Vec<Chi>> {
            match self {
                Shoupai::WaitingZimo(shoupai) => Some(shoupai.get_chi_mianzi(pai, from, kuikae)),
                _ => None,
            }
        }

        fn get_peng_mianzi(&self, pai: Pai, from: Relative) -> Option<Vec<Peng>> {
            match self {
                Shoupai::WaitingZimo(shoupai) => Some(shoupai.get_peng_mianzi(pai, from)),
                _ => None,
            }
        }

        fn get_daminggang_mianzi(&self, pai: Pai, from: Relative) -> Option<Vec<Daminggang>> {
            match self {
                Shoupai::WaitingZimo(shoupai) => Some(shoupai.get_daminggang_mianzi(pai, from)),
                _ => None,
            }
        }

        fn get_gang_mianzi(&self) -> Option<Vec<Gang>> {
            match self {
                Shoupai::AfterZimo(shoupai) => Some(shoupai.get_gang_mianzi()),
                _ => None,
            }
        }
    }

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    fn fulou(s: &str) -> Fulou {
        Fulou::parse(s).unwrap()
    }

    fn fulou_mianzi(s: &str) -> FulouMianzi {
        match fulou(s) {
            Fulou::Chi(m) => FulouMianzi::Chi(m),
            Fulou::Peng(m) => FulouMianzi::Peng(m),
            Fulou::Daminggang(m) => FulouMianzi::Daminggang(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn gang_of(s: &str) -> Gang {
        match fulou(s) {
            Fulou::Jiagang(m) => Gang::Jiagang(m),
            Fulou::Angang(m) => Gang::Angang(m),
            m => panic!("カンではない: {m}"),
        }
    }

    fn dapai_of(s: &str) -> Dapai {
        Dapai {
            pai: pai(s),
            from: DapaiFrom::Shouqie,
        }
    }

    fn moqie(s: &str) -> Dapai {
        Dapai {
            pai: pai(s),
            from: DapaiFrom::Moqie,
        }
    }

    fn after(start: &str, op: impl FnOnce(&mut Shoupai)) -> Shoupai {
        let mut h = shoupai(start);
        op(&mut h);
        h
    }

    fn panics(start: &str, op: impl FnOnce(&mut Shoupai)) -> bool {
        let mut h = shoupai(start);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(&mut h))).is_err()
    }

    fn shown<T: ToString>(list: Option<Vec<T>>) -> Option<Vec<String>> {
        list.map(|v| v.iter().map(T::to_string).collect())
    }

    fn canon(list: &[&str]) -> Option<Vec<String>> {
        Some(list.iter().map(|s| fulou(s).to_string()).collect())
    }

    fn dapai_list(h: &Shoupai, kuikae: Kuikae) -> Option<Vec<String>> {
        h.get_dapai(kuikae).map(|list| {
            list.iter()
                .map(|d| match d.from {
                    DapaiFrom::Shouqie => d.pai.to_string(),
                    DapaiFrom::Moqie => format!("{}_", d.pai),
                })
                .collect()
        })
    }

    fn strs(list: &[&str]) -> Option<Vec<String>> {
        Some(list.iter().map(|s| s.to_string()).collect())
    }

    fn chi(start: &str, called: &str, kuikae: Kuikae) -> Option<Vec<String>> {
        shown(shoupai(start).get_chi_mianzi(pai(called), Relative::Prev, kuikae))
    }

    /// 萬子・筒子・索子・字牌・赤牌をツモれること
    #[test]
    fn zimo_draws_every_kind_of_tile() {
        for (zimo, expected) in [
            ("m1", "m123p456s789z4567m1"),
            ("p1", "m123p456s789z4567p1"),
            ("s1", "m123p456s789z4567s1"),
            ("z1", "m123p456s789z4567z1"),
            ("m0", "m123p456s789z4567m0"),
        ] {
            let h = after("m123p456s789z4567", |h| h.zimo(pai(zimo)));
            assert_eq!(h, shoupai(expected), "{zimo}");
            assert_eq!(h.to_notation(), expected, "{zimo}");
        }
    }

    /// 手の内に4枚ある牌はツモれないこと
    #[test]
    fn zimo_rejects_the_fifth_tile() {
        for (s, zimo) in [("m123p456s789z1111", "z1"), ("m455556s789z1111", "m0")] {
            assert!(panics(s, |h| h.zimo(pai(zimo))), "{s}");
        }
    }

    /// 萬子・筒子・索子・字牌・赤牌を打牌できること
    #[test]
    fn dapai_discards_every_kind_of_tile() {
        for (start, out, expected) in [
            ("m123p456s789z34567", "m1", "m23p456s789z34567"),
            ("m123p456s789z34567", "p4", "m123p56s789z34567"),
            ("m123p456s789z34567", "s7", "m123p456s89z34567"),
            ("m123p456s789z34567", "z3", "m123p456s789z4567"),
            ("m123p406s789z34567", "p0", "m123p46s789z34567"),
        ] {
            let h = after(start, |h| h.dapai(dapai_of(out), DapaiKind::Normal));
            assert_eq!(h, shoupai(expected), "{out}");
        }
    }

    /// リーチできること
    #[test]
    fn dapai_declares_lizhi() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(moqie("z7"), DapaiKind::Lizhi)
        });
        assert!(h.is_lizhi());
        assert_eq!(h, shoupai("m123p456s789z3456*"));
    }

    /// ツモ切りで打牌できること
    #[test]
    fn dapai_discards_the_zimo_pai() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(moqie("z7"), DapaiKind::Normal)
        });
        assert_eq!(h, shoupai("m123p456s789z3456"));
    }

    /// 手牌にない牌は打牌できないこと
    #[test]
    fn dapai_rejects_tiles_not_in_shoupai() {
        for (start, out) in [
            ("m123p456s789z34567", "z1"),
            ("m123p456s789z34567", "p0"),
            ("m123p406s789z34567", "p5"),
        ] {
            assert!(
                panics(start, |h| h.dapai(dapai_of(out), DapaiKind::Normal)),
                "{start} {out}"
            );
        }
    }

    #[test]
    fn dapai_rejects_discards_that_do_not_fit_the_draw() {
        let not_zimo = "ツモ牌でない牌はツモ切りできない";
        let only_zimo = "ツモ牌は手出しできない";
        let after_fulou = "副露直後はツモ切りできない";
        for (start, out, message) in [
            ("m123p456s789z11223", moqie("m1"), not_zimo),
            ("m123p456s789z11223", dapai_of("z3"), only_zimo),
            ("m123p456z12,z222=,s123-", moqie("z1"), not_zimo),
            ("m123p456s789z23,z111=", dapai_of("z3"), only_zimo),
            ("m123p456s789z23,z111=,", moqie("z2"), after_fulou),
        ] {
            let mut h = shoupai(start);
            let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                h.dapai(out, DapaiKind::Normal)
            }))
            .unwrap_err();
            let actual = error
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| error.downcast_ref::<String>().cloned())
                .unwrap();
            assert!(actual.contains(message), "{start} {out:?}: {actual}");
        }
    }

    #[test]
    fn dapai_takes_shouqie_of_the_zimo_pai_when_it_has_another() {
        let h = after("m123p456s789z11233", |h| {
            h.dapai(dapai_of("z3"), DapaiKind::Normal)
        });
        assert_eq!(h, shoupai("m123p456s789z1123"));
    }

    /// 暗槓だけの手牌でリーチできること
    #[test]
    fn lizhi_is_allowed_with_angang() {
        let h = after("m123p456s789z11,z7777", |h| {
            h.dapai(dapai_of("z1"), DapaiKind::Lizhi)
        });
        assert!(h.is_lizhi());
    }

    /// 萬子・筒子・索子・字牌・赤牌を副露できること
    #[test]
    fn fulou_calls_every_kind_of_tile() {
        for (start, called, expected) in [
            ("m23p456s789z34567", "m1-23", "p456s789z34567,m1-23,"),
            ("m123p46s789z34567", "p45-6", "m123s789z34567,p45-6,"),
            ("m123p456s99z34567", "s999+", "m123p456z34567,s999+,"),
            ("m123p456s789z1167", "z111=", "m123p456s789z67,z111=,"),
            ("m123p500s789z4567", "p5005-", "m123s789z4567,p5005-"),
        ] {
            let h = after(start, |h| h.fulou(fulou_mianzi(called)));
            assert_eq!(h, shoupai(expected), "{called}");
            assert_eq!(h.to_notation(), expected, "{called}");
        }
    }

    /// 手牌にない牌を使って副露できないこと
    #[test]
    fn fulou_rejects_tiles_not_in_shoupai() {
        for (start, called) in [
            ("m123p456s789z2,z111=", "z333="),
            ("m123p40s789z22,z111=", "p456-"),
            ("m123p45s789z22,z111=", "p406-"),
            ("m123p05s789z12345", "p550="),
        ] {
            assert!(
                panics(start, |h| h.fulou(fulou_mianzi(called))),
                "{start} {called}"
            );
        }
    }

    /// 取った牌を除く2枚を、ポンで手牌から取り除く
    #[test]
    fn peng_takes_the_tiles_besides_the_called_one() {
        let h = after("m123p055s789z1234", |h| h.fulou(fulou_mianzi("p505=")));
        assert_eq!(h, shoupai("m123p5s789z1234,p505=,"));
        let h = after("m123p055s789z1234", |h| h.fulou(fulou_mianzi("p550=")));
        assert_eq!(h, shoupai("m123p0s789z1234,p550=,"));
        let h = after("m123p05s789z12345", |h| h.fulou(fulou_mianzi("p505=")));
        assert_eq!(h, shoupai("m123s789z12345,p505=,"));
    }

    /// 萬子・筒子・索子・字牌・赤牌で暗槓・加槓できること
    #[test]
    fn gang_makes_angang_and_jiagang_of_every_kind() {
        for (start, notation, expected) in [
            ("m1111p456s789z4567", "m1111", "p456s789z4567,m1111"),
            ("m1p456s789z4567,m111+", "m111+1", "p456s789z4567,m111+1"),
            ("m123p5555s789z4567", "p5555", "m123s789z4567,p5555"),
            ("m123p5s789z4567,p555=", "p555=5", "m123s789z4567,p555=5"),
            ("m123p456s9999z4567", "s9999", "m123p456z4567,s9999"),
            ("m123p456s9z4567,s999-", "s999-9", "m123p456z4567,s999-9"),
            ("m123p456s789z67777", "z7777", "m123p456s789z6,z7777"),
            ("m123p456s789z67,z777+", "z777+7", "m123p456s789z6,z777+7"),
            ("m0055p456s789z4567", "m5500", "p456s789z4567,m5500"),
            ("m123p5s789z4567,p505=", "p505=5", "m123s789z4567,p505=5"),
            ("m123p0s789z4567,p555=", "p555=0", "m123s789z4567,p555=0"),
        ] {
            let h = after(start, |h| h.gang(gang_of(notation)));
            assert_eq!(h, shoupai(expected), "{notation}");
        }
    }

    /// リーチ後もツモ牌の暗槓ができること
    #[test]
    fn angang_is_allowed_in_lizhi() {
        let h = after("m111p456s789z4567m1*", |h| h.gang(gang_of("m1111")));
        assert_eq!(h, shoupai("p456s789z4567*,m1111"));
        assert!(h.is_lizhi());
    }

    /// 手牌に4枚ない牌で暗槓できないこと
    #[test]
    fn angang_needs_four_tiles() {
        assert!(panics("m1112p456s789z4567", |h| h.gang(gang_of("m1111"))));
    }

    /// 手牌にない牌で加槓できないこと
    #[test]
    fn jiagang_needs_the_added_tile() {
        for (start, notation) in [
            ("m13p456s789z567,m222=", "m222=2"),
            ("m10p456s789z567,m555=", "m555=5"),
            ("m15p456s789z567,m555=", "m555=0"),
        ] {
            assert!(
                panics(start, |h| h.gang(gang_of(notation))),
                "{start} {notation}"
            );
        }
    }

    /// 明刻がない牌で加槓できないこと
    #[test]
    fn jiagang_needs_a_peng() {
        assert!(panics("m12p456s789z567,m222=", |h| h.gang(gang_of("m111=1"))));
    }

    /// 副露がない場合、メンゼンと判定すること / 副露がある場合、メンゼンと判定しないこと / 暗カンを副露と判定しないこと
    #[test]
    fn menqian_ignores_only_angang() {
        assert!(shoupai("m123p0s789z4567").is_menqian());
        assert!(!shoupai("p0s789z4567,m123-").is_menqian());
        assert!(shoupai("m123p0s789,z1111").is_menqian());
    }

    /// ツモ直後は任意の手牌を打牌できること(メンゼン手) / ツモ直後は任意の手牌を打牌できること(副露手)
    #[test]
    fn get_dapai_after_a_draw_lists_every_tile() {
        assert_eq!(
            dapai_list(&shoupai("m123p406s789z11123"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p6", "s7", "s8", "s9", "z1", "z2", "z3_"
            ])
        );
        assert_eq!(
            dapai_list(&shoupai("m123p406s789z12,z111+"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p6", "s7", "s8", "s9", "z1", "z2_"
            ])
        );
    }

    /// リーチ後はツモ切りしかできないこと
    #[test]
    fn get_dapai_in_lizhi_is_moqie_only() {
        assert_eq!(
            dapai_list(&shoupai("m123p456s789z1234m1*"), Kuikae::Forbidden),
            strs(&["m1_"])
        );
    }

    /// 赤牌を単独の牌として区別すること
    #[test]
    fn get_dapai_tells_the_red_tile_apart() {
        assert_eq!(
            dapai_list(&shoupai("m123p405s789z11123"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p5", "s7", "s8", "s9", "z1", "z2", "z3_"
            ])
        );
        assert_eq!(
            dapai_list(&shoupai("m123p45s789z11123p0"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p5", "s7", "s8", "s9", "z1", "z2", "z3", "p0_"
            ])
        );
    }

    /// 手出しとツモ切りを区別すること
    #[test]
    fn get_dapai_tells_moqie_from_shouqie() {
        assert_eq!(
            dapai_list(&shoupai("m123p45s789z11123p5"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p5", "s7", "s8", "s9", "z1", "z2", "z3", "p5_"
            ])
        );
        assert_eq!(
            dapai_list(&shoupai("m123p405s789z1112p0"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p5", "s7", "s8", "s9", "z1", "z2", "p0_"
            ])
        );
    }

    /// 赤5と普通の5が手牌にあるとき、打牌の候補に両方が1つずつ出る
    #[test]
    fn get_dapai_lists_red_and_plain_five_once_each() {
        let mut h = shoupai("m055");
        h.zimo(pai("m5"));
        assert_eq!(
            dapai_list(&h, Kuikae::Forbidden),
            strs(&["m0", "m5", "m5_"])
        );
    }

    /// 喰替えとなる打牌が許されないこと(両面鳴き・嵌張鳴き・辺張鳴き・ポン・赤牌入りの鳴き・赤牌打牌)
    #[test]
    fn get_dapai_forbids_kuikae() {
        for (s, expected) in [
            (
                "m145p406s789z23,m1-23,",
                &["m5", "p4", "p0", "p6", "s7", "s8", "s9", "z2", "z3"][..],
            ),
            (
                "m145p406s789z23,m234-,",
                &["m5", "p4", "p0", "p6", "s7", "s8", "s9", "z2", "z3"],
            ),
            (
                "m123p258s789z23,p45-6,",
                &["m1", "m2", "m3", "p2", "p8", "s7", "s8", "s9", "z2", "z3"],
            ),
            (
                "m123p456s467z23,s7-89,",
                &["m1", "m2", "m3", "p4", "p5", "p6", "s4", "s6", "z2", "z3"],
            ),
            (
                "m123p456s789z12,z111+,",
                &["m1", "m2", "m3", "p4", "p5", "p6", "s7", "s8", "s9", "z2"],
            ),
            (
                "m256p456s789z12,m340-,",
                &["m6", "p4", "p5", "p6", "s7", "s8", "s9", "z1", "z2"],
            ),
            (
                "m206p456s789z12,m345-,",
                &["m6", "p4", "p5", "p6", "s7", "s8", "s9", "z1", "z2"],
            ),
            (
                "m25p1s12678,z666+,m550-,",
                &["m2", "p1", "s1", "s2", "s6", "s7", "s8"],
            ),
        ] {
            assert_eq!(
                dapai_list(&shoupai(s), Kuikae::Forbidden),
                strs(expected),
                "{s}"
            );
        }
    }

    /// 喰替えのため打牌できない場合があること
    #[test]
    fn get_dapai_may_be_empty_by_kuikae() {
        for s in [
            "m14,p456-,s789-,z111+,m234-,",
            "m14,p456-,s789-,z111+,m1-23,",
            "m22,p456-,s789-,z111+,m12-3,",
        ] {
            assert_eq!(dapai_list(&shoupai(s), Kuikae::Forbidden), strs(&[]), "{s}");
        }
    }

    /// 喰い替えを許すこともできること
    #[test]
    fn get_dapai_may_allow_kuikae() {
        assert_eq!(
            dapai_list(&shoupai("m145p406s789z23,m1-23,"), Kuikae::SujiAndGenbutsu),
            strs(&[
                "m1", "m4", "m5", "p4", "p0", "p6", "s7", "s8", "s9", "z2", "z3"
            ])
        );
        assert_eq!(
            dapai_list(&shoupai("m145p406s789z23,m1-23,"), Kuikae::Suji),
            strs(&["m4", "m5", "p4", "p0", "p6", "s7", "s8", "s9", "z2", "z3"])
        );
    }

    /// チーできるメンツがない場合 / チーできるメンツが1つの場合 / 2つの場合 / 3つの場合
    #[test]
    fn get_chi_mianzi_lists_every_run() {
        assert_eq!(chi("m123p456s789z1234", "m5", Kuikae::Forbidden), strs(&[]));
        assert_eq!(
            chi("m123p456s789z1234", "m3", Kuikae::Forbidden),
            canon(&["m123-"])
        );
        assert_eq!(
            chi("m1234p456s789z123", "m3", Kuikae::Forbidden),
            canon(&["m123-", "m23-4"])
        );
        assert_eq!(
            chi("m12345p456s789z12", "m3", Kuikae::Forbidden),
            canon(&["m123-", "m23-4", "m3-45"])
        );
    }

    /// 赤牌でチーできること / 赤牌含みでチーできること
    #[test]
    fn get_chi_mianzi_uses_red_tiles() {
        assert_eq!(
            chi("m123p456s789z1234", "p0", Kuikae::Forbidden),
            canon(&["p40-6"])
        );
        for (called, expected) in [
            ("p3", &["p3-40"][..]),
            ("p4", &["p34-0", "p4-06"]),
            ("p6", &["p406-", "p06-7"]),
            ("p7", &["p067-"]),
        ] {
            assert_eq!(
                chi("m123p34067s789z12", called, Kuikae::Forbidden),
                canon(expected),
                "{called}"
            );
        }
    }

    /// 赤牌なしのメンツも選択すること
    #[test]
    fn get_chi_mianzi_also_offers_runs_without_the_red() {
        for (called, expected) in [
            ("p3", &["p3-40", "p3-45"][..]),
            ("p4", &["p34-0", "p34-5", "p4-06", "p4-56"]),
            ("p6", &["p406-", "p456-", "p06-7", "p56-7"]),
            ("p7", &["p067-", "p567-"]),
        ] {
            assert_eq!(
                chi("m123p340567s789z1", called, Kuikae::Forbidden),
                canon(expected),
                "{called}"
            );
        }
    }

    /// リーチ後はチーできないこと / 字牌でチーできないこと / 上家以外からチーできないこと
    #[test]
    fn get_chi_mianzi_is_limited_to_number_tiles_from_the_previous_seat() {
        assert_eq!(
            chi("m123p456s789z1234*", "m3", Kuikae::Forbidden),
            strs(&[])
        );
        assert_eq!(chi("m123p456s789z1234", "z1", Kuikae::Forbidden), strs(&[]));
        for from in [Relative::Next, Relative::Across] {
            assert_eq!(
                shown(shoupai("m123p456s789z1234").get_chi_mianzi(
                    pai("m1"),
                    from,
                    Kuikae::Forbidden
                )),
                strs(&[])
            );
        }
    }

    /// 打牌選択できなくなる鳴き方を含めないこと
    #[test]
    fn get_chi_mianzi_leaves_a_tile_to_discard() {
        for (s, called) in [
            ("s6789,m123-,p456-,z111+", "s6"),
            ("s6789,m123-,p456-,z111+", "s9"),
            ("s7889,m123-,p456-,z111+", "s8"),
            ("s7899,m123-,p456-,z111+", "s9"),
            ("s7789,m123-,p456-,z111+", "s7"),
            ("s6678999,m123-,p456-", "s6"),
        ] {
            assert_eq!(chi(s, called, Kuikae::Forbidden), strs(&[]), "{s} {called}");
        }
    }

    /// 喰い替えをとなる鳴きを許すこともできること
    #[test]
    fn get_chi_mianzi_may_allow_kuikae() {
        for (s, called, expected) in [
            ("s6789,m123-,p456-,z111+", "s6", "s6-78"),
            ("s6789,m123-,p456-,z111+", "s9", "s789-"),
            ("s7889,m123-,p456-,z111+", "s8", "s78-9"),
            ("s7899,m123-,p456-,z111+", "s9", "s789-"),
            ("s7789,m123-,p456-,z111+", "s7", "s7-89"),
            ("s6678999,m123-,p456-", "s6", "s6-78"),
        ] {
            assert_eq!(
                chi(s, called, Kuikae::SujiAndGenbutsu),
                canon(&[expected]),
                "{s} {called}"
            );
        }
        assert_eq!(
            chi("s6789,m123-,p456-,z111+", "s9", Kuikae::Suji),
            canon(&["s789-"])
        );
        assert_eq!(
            chi("s7789,m123-,p456-,z111+", "s7", Kuikae::Suji),
            strs(&[])
        );
    }

    fn peng(start: &str, called: &str, from: Relative) -> Option<Vec<String>> {
        shown(shoupai(start).get_peng_mianzi(pai(called), from))
    }

    /// ポンできるメンツがない場合 / 下家からポンできること / 対面からポンできること / 上家からポンできること
    #[test]
    fn get_peng_mianzi_pengs_from_any_seat() {
        assert_eq!(peng("m123p456s789z1234", "m1", Relative::Next), strs(&[]));
        assert_eq!(
            peng("m112p456s789z1234", "m1", Relative::Next),
            canon(&["m111+"])
        );
        assert_eq!(
            peng("m123p445s789z1234", "p4", Relative::Across),
            canon(&["p444="])
        );
        assert_eq!(
            peng("m123p345s778z1234", "s7", Relative::Prev),
            canon(&["s777-"])
        );
    }

    /// 赤牌でポンできること
    #[test]
    fn get_peng_mianzi_pengs_the_red_tile() {
        for (s, expected) in [
            ("m123p455s789z1234", "p550+"),
            ("m123p405s789z1234", "p500+"),
            ("m123p400s789z1234", "p000+"),
        ] {
            assert_eq!(peng(s, "p0", Relative::Next), canon(&[expected]), "{s}");
        }
    }

    /// 赤牌なしのメンツも選択すること
    #[test]
    fn get_peng_mianzi_also_offers_pengs_without_the_red() {
        for (s, expected) in [
            ("m123p055s789z1234", &["p505=", "p555="][..]),
            ("m123p005s789z1234", &["p005=", "p505="]),
            ("m123p000s789z1234", &["p005="]),
        ] {
            assert_eq!(peng(s, "p5", Relative::Across), canon(expected), "{s}");
        }
    }

    /// リーチ後はポンできないこと
    #[test]
    fn get_peng_mianzi_is_empty_in_lizhi() {
        assert_eq!(peng("m112p456s789z1234*", "m1", Relative::Next), strs(&[]));
    }

    fn daminggang(start: &str, called: &str, from: Relative) -> Option<Vec<String>> {
        shown(shoupai(start).get_daminggang_mianzi(pai(called), from))
    }

    fn own_gang(start: &str) -> Option<Vec<String>> {
        shown(
            shoupai(start)
                .get_gang_mianzi()
                .map(|mianzi| mianzi.into_iter().map(Fulou::from).collect::<Vec<_>>()),
        )
    }

    /// 大明槓できるメンツがない場合 / 下家・対面・上家から大明槓できること / リーチ後は大明槓できないこと
    #[test]
    fn get_gang_mianzi_calls_a_daminggang() {
        assert_eq!(
            daminggang("m123p456s789z1122", "z1", Relative::Next),
            strs(&[])
        );
        assert_eq!(
            daminggang("m111p456s789z1234", "m1", Relative::Next),
            canon(&["m1111+"])
        );
        assert_eq!(
            daminggang("m123p444s789z1234", "p4", Relative::Across),
            canon(&["p4444="])
        );
        assert_eq!(
            daminggang("m123p456s777z1234", "s7", Relative::Prev),
            canon(&["s7777-"])
        );
        assert_eq!(
            daminggang("m111p456s789z1234*", "m1", Relative::Next),
            strs(&[])
        );
    }

    /// 赤牌で大明槓できること / 赤牌入りの大明槓ができること
    #[test]
    fn get_gang_mianzi_calls_a_daminggang_with_red_tiles() {
        assert_eq!(
            daminggang("m123p555s789z1234", "p0", Relative::Next),
            canon(&["p5550+"])
        );
        for (s, expected) in [
            ("m123p055s789z1234", "p5505+"),
            ("m123p005s789z1234", "p5005+"),
            ("m123p000s789z1234", "p0005+"),
        ] {
            assert_eq!(
                daminggang(s, "p5", Relative::Next),
                canon(&[expected]),
                "{s}"
            );
        }
    }

    /// 暗槓できるメンツがない場合 / 萬子・筒子・索子・字牌で暗槓できること / 暗槓できるメンツが複数の場合
    #[test]
    fn get_gang_mianzi_makes_an_angang() {
        assert_eq!(own_gang("m123p456s789z12345"), strs(&[]));
        for (s, expected) in [
            ("m1111p456s789z1234", "m1111"),
            ("m123p4444s789z1234", "p4444"),
            ("m123p456s7777z1234", "s7777"),
            ("m123p456s789z11112", "z1111"),
        ] {
            assert_eq!(own_gang(s), canon(&[expected]), "{s}");
        }
        assert_eq!(own_gang("m1111p456s789z1111"), canon(&["m1111", "z1111"]));
    }

    /// 赤牌入りで暗槓できること
    #[test]
    fn get_gang_mianzi_makes_an_angang_with_red_tiles() {
        for (s, expected) in [
            ("m123p0555s789z1234", "p5550"),
            ("m123p0055s789z1234", "p5500"),
            ("m123p0005s789z1234", "p5000"),
            ("m123p0000s789z1234", "p0000"),
        ] {
            assert_eq!(own_gang(s), canon(&[expected]), "{s}");
        }
    }

    /// リーチ後も暗槓できること / リーチ後は送り槓できないこと
    #[test]
    fn get_gang_mianzi_in_lizhi_keeps_the_waits() {
        assert_eq!(own_gang("m111p456s789z1122m1*"), canon(&["m1111"]));
        assert_eq!(own_gang("m111123p456s78z11m4*"), strs(&[]));
    }

    /// 加槓できるメンツがない場合 / 萬子・筒子・索子・字牌・赤牌・赤牌入りで加槓できること
    #[test]
    fn get_gang_mianzi_makes_a_jiagang() {
        assert_eq!(own_gang("m123p456s789z12,z777+"), strs(&[]));
        for (s, expected) in [
            ("m1p456s789z1234,m111+", "m111+1"),
            ("m123p4s789z1234,p444=", "p444=4"),
            ("m123p456s7z1234,s777-", "s777-7"),
            ("m123p456s789z12,z111+", "z111+1"),
            ("m123p0s789z1234,p555=", "p555=0"),
            ("m123p5s789z1234,p550-", "p550-5"),
        ] {
            assert_eq!(own_gang(s), canon(&[expected]), "{s}");
        }
    }

    /// 加槓できるメンツが複数の場合 / 暗槓と加槓が同時にできる場合
    #[test]
    fn get_gang_mianzi_lists_several_gangs() {
        assert_eq!(
            own_gang("m1p4s789z123,m111+,p444="),
            canon(&["m111+1", "p444=4"])
        );
        assert_eq!(
            own_gang("m1p456s789z1111,m111+"),
            canon(&["m111+1", "z1111"])
        );
    }

    /// 候補を、そのまま `fulou`・`gang` に渡せること
    #[test]
    fn candidates_can_be_applied() {
        let mut h = shoupai("m23p456s789z34567");
        let chi = h.get_chi_mianzi(pai("m1"), Relative::Prev, Kuikae::Forbidden);
        h.fulou(chi.unwrap()[0].into());
        assert_eq!(h, shoupai("p456s789z34567,m1-23,"));

        let mut h = shoupai("m1111p456s789z4567");
        let gang = h.get_gang_mianzi().unwrap()[0];
        h.gang(gang);
        assert_eq!(h, shoupai("p456s789z4567,m1111"));
    }

    #[test]
    fn from_notation_tells_the_state() {
        assert!(matches!(
            shoupai("m123p456s789z1122"),
            Shoupai::WaitingZimo(_)
        ));
        assert!(matches!(
            shoupai("m123p456s789z1122z2"),
            Shoupai::AfterZimo(_)
        ));
        assert!(matches!(
            shoupai("m123p456z11222,s7-89,"),
            Shoupai::AfterFulou(_)
        ));
        assert_eq!(testing::after_zimo("m123p456s789z1122z2").zimo(), pai("z2"));
    }

    #[test]
    fn operations_move_the_shoupai_between_states() {
        let after_zimo = testing::waiting_zimo("m123p456s789z1122").zimo(pai("z3"));
        assert_eq!(after_zimo.to_notation(), "m123p456s789z11223");
        let waiting_zimo = dapai_shoupai(after_zimo.into(), moqie("z3"), DapaiKind::Normal);
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z1122");

        let Shoupai::AfterFulou(after_fulou) = fulou_shoupai(
            testing::waiting_zimo("m123p456s789z1122"),
            fulou_mianzi("z111="),
        ) else {
            panic!()
        };
        assert_eq!(after_fulou.to_notation(), "m123p456s789z22,z111=,");
        let waiting_zimo = after_fulou.dapai(pai("z2"));
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z2,z111=");

        let Shoupai::WaitingZimo(waiting_zimo) = fulou_shoupai(
            testing::waiting_zimo("m123p456s789z111"),
            fulou_mianzi("z1111="),
        ) else {
            panic!()
        };
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789,z1111=");

        let waiting_zimo = testing::after_fulou("m123p456z11222,s7-89,").dapai(pai("z2"));
        assert_eq!(waiting_zimo.to_notation(), "m123p456z1122,s7-89");

        let after_zimo = testing::after_zimo("m123p456s789z1111z2");
        let waiting_zimo = gang_shoupai(after_zimo, gang_of("z1111"));
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z2,z1111");
    }

    /// 5枚目の牌を含む配牌で例外が発生すること
    #[test]
    #[should_panic(expected = "同じ牌は手の内に4枚まで")]
    fn a_deal_with_a_fifth_tile_panics() {
        let paistr = [
            "m1", "m1", "m1", "m1", "m1", "p1", "p2", "p3", "s1", "s2", "s3", "z1", "z1",
        ];
        WaitingZimo::new(paistr.map(pai));
    }

    /// 副露なしの場合にインスタンスが生成できること
    #[test]
    fn a_shoupai_is_read_in_any_order() {
        assert_eq!(
            shoupai("z7654s987p654m321").to_notation(),
            "m123p456s789z4567"
        );
    }

    /// ツモ牌を再現してインスタンスを生成すること(副露あり)
    #[test]
    fn the_zimo_pai_is_kept_beside_a_fulou() {
        roundtrip("m12p345s678z23m3,z111=");
    }

    /// 副露面子を正規化してインスタンスを生成すること(チー)
    #[test]
    fn a_chi_in_a_shoupai_is_normalized() {
        for (given, want) in [("m403-", "m3-40"), ("m304-", "m34-0"), ("m345-", "m345-")] {
            let h = shoupai(&format!("m123p456s789z2,{given}"));
            assert_eq!(h.to_notation(), format!("m123p456s789z2,{want}"));
        }
    }

    /// 副露面子を正規化してインスタンスを生成すること(カン)
    #[test]
    fn a_gang_in_a_shoupai_is_normalized() {
        for (given, want) in [
            ("s0555=", "s5505="),
            ("s0050=", "s5000="),
            ("s0505", "s5500"),
        ] {
            let h = shoupai(&format!("m123p456s789z2,{given}"));
            assert_eq!(h.to_notation(), format!("m123p456s789z2,{want}"));
        }
    }

    #[test]
    fn notation_picks_the_state() {
        let state = testing::waiting_zimo;
        assert!(matches!(
            state("m123p456s789z1122"),
            WaitingZimo::Menqian(_)
        ));
        assert!(matches!(
            state("m123p456s789z1,z222="),
            WaitingZimo::Fulou(_)
        ));
        assert!(matches!(state("m123p456s789z1122*"), WaitingZimo::Lizhi(_)));
    }

    #[test]
    fn notation_without_a_state_is_rejected() {
        for s in ["m234p456s789z45*,m1111,", "m234p456s789z45,m1111,"] {
            assert_eq!(
                Shoupai::from_notation(s),
                Err(ParseError::InvalidFulou),
                "{s}"
            );
        }
    }

    #[test]
    fn lizhi_declaration_moves_to_lizhi() {
        let AfterZimo::Menqian(h) = testing::after_zimo("m123p456s789z11223") else {
            panic!("門前ではない");
        };
        assert!(matches!(
            h.dapai(ZimoDapai::Moqie, DapaiKind::Lizhi),
            WaitingZimo::Lizhi(_)
        ));
    }

    #[test]
    fn angang_only_shoupai_is_menqian() {
        assert!(matches!(
            testing::after_zimo("m123p456s789z12,z3333"),
            AfterZimo::Menqian(_)
        ));
    }

    #[test]
    fn daminggang_opens_the_shoupai() {
        let h = after("m123p456s789z1112", |h| h.fulou(fulou_mianzi("z1111=")));
        assert!(matches!(h, Shoupai::WaitingZimo(WaitingZimo::Fulou(_))));
    }

    #[test]
    fn fulou_order_survives_opening() {
        let h = after("m23p456s789z44,z1111", |h| h.fulou(fulou_mianzi("m1-23")));
        assert_eq!(h, shoupai("p456s789z44,z1111,m1-23,"));
        assert_eq!(h.to_notation(), "p456s789z44,z1111,m1-23,");
    }

    #[test]
    fn lizhi_gang_takes_the_red_five() {
        let h = after("m555p456s789z4455m0*", |h| h.gang(gang_of("m5550")));
        assert_eq!(h, shoupai("p456s789z4455*,m5550"));
    }

    #[test]
    fn lizhi_discards_the_zimo_red_five() {
        let h = after("m123p456s789z1122m0*", |h| {
            h.dapai(moqie("m0"), DapaiKind::Normal)
        });
        assert_eq!(h, shoupai("m123p456s789z1122*"));
    }

    #[test]
    fn operations_missing_from_the_state_panic() {
        let lizhi_draw = "m111p456s789z4567m1*";
        assert!(panics("m123p456s789z4567*", |h| h.fulou(fulou_mianzi("m1-23"))));
        assert!(panics(lizhi_draw, |h| h.dapai(dapai_of("z4"), DapaiKind::Normal)));
        assert!(panics(lizhi_draw, |h| h.dapai(moqie("m1"), DapaiKind::Lizhi)));
        assert!(panics("m1111p456s789z4567*", |h| h.gang(gang_of("m1111"))));
        assert!(panics("m123p456s789z12,z333=", |h| h
            .dapai(dapai_of("z1"), DapaiKind::Lizhi)));
        assert!(panics("m555p456s789z4455m0*", |h| h.gang(gang_of("m5555"))));
    }
}
