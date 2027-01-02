//! 副露（チー・ポン・カン）の型。

use std::fmt;

use crate::pai::{Pai, PaiKind, ParseError, Rank, Shupai, Suit};

/// 副露した牌を打った相手の、副露した人から見た位置。表記の `+`・`=`・`-` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Relative {
    /// 下家（次の席）。表記は `+`。
    Next,
    /// 対面（2つ先の席）。表記は `=`。
    Across,
    /// 上家（前の席）。表記は `-`。
    Prev,
}

impl Relative {
    /// 副露の表記で、取った相手を表す記号。
    pub fn symbol(self) -> char {
        match self {
            Relative::Next => '+',
            Relative::Across => '=',
            Relative::Prev => '-',
        }
    }

    fn from_symbol(c: char) -> Option<Relative> {
        match c {
            '+' => Some(Relative::Next),
            '=' => Some(Relative::Across),
            '-' => Some(Relative::Prev),
            _ => None,
        }
    }
}

fn same_kind(pai: &[Pai]) -> Result<PaiKind, ParseError> {
    let first = pai.first().ok_or(ParseError::InvalidFulou)?.kind();
    if pai.iter().all(|t| t.kind() == first) {
        Ok(first)
    } else {
        Err(ParseError::InvalidFulou)
    }
}

fn write_pai(f: &mut fmt::Formatter<'_>, pai: &[Pai]) -> fmt::Result {
    for t in pai {
        write!(f, "{}", t.digit())?;
    }
    Ok(())
}

/// チー。上家の打牌と、手の内の2枚で作る数牌の順子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chi {
    called: Shupai,
    own: [Shupai; 2],
}

impl Chi {
    /// チーを作る。`called` は上家から取った牌、`own` は手の内から出した2枚。
    /// 3枚が同じ色の連続した数字でなければ `ParseError::InvalidFulou`。
    pub fn new(called: Shupai, mut own: [Shupai; 2]) -> Result<Chi, ParseError> {
        let suit = called.suit();
        if own.iter().any(|t| t.suit() != suit) {
            return Err(ParseError::InvalidFulou);
        }
        let mut ranks = [called, own[0], own[1]].map(|t| t.rank().get());
        ranks.sort_unstable();
        if ranks[0] + 1 != ranks[1] || ranks[1] + 1 != ranks[2] {
            return Err(ParseError::InvalidFulou);
        }
        own.sort_unstable();
        Ok(Chi { called, own })
    }

    fn sorted(&self) -> [(Shupai, bool); 3] {
        let mut v = [
            (self.called, true),
            (self.own[0], false),
            (self.own[1], false),
        ];
        v.sort_by_key(|(t, _)| t.rank());
        v
    }

    /// 上家から取った牌。
    pub fn called(&self) -> Shupai {
        self.called
    }

    /// 手の内から出した2枚。
    pub fn own(&self) -> [Shupai; 2] {
        self.own
    }

    pub(crate) fn lowest(&self) -> (Suit, Rank) {
        let low = self.sorted()[0].0;
        (low.suit(), low.rank())
    }
}

impl fmt::Display for Chi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sorted = self.sorted();
        write!(f, "{}", sorted[0].0.suit().letter())?;
        for (pai, is_called) in sorted {
            write!(f, "{}", Pai::from(pai).digit())?;
            if is_called {
                f.write_str("-")?;
            }
        }
        Ok(())
    }
}

/// ポン。他家の打牌と、手の内の2枚で作る同じ牌3枚の刻子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Peng {
    own: [Pai; 2],
    called: Pai,
    from: Relative,
}

impl Peng {
    /// ポンを作る。`own` は手の内から出した2枚、`called` は取った牌、`from` はその相手。3枚が同じ牌種でなければ `ParseError::InvalidFulou`。
    pub fn new(mut own: [Pai; 2], called: Pai, from: Relative) -> Result<Peng, ParseError> {
        same_kind(&[own[0], own[1], called])?;
        own.sort_unstable();
        Ok(Peng { own, called, from })
    }

    /// 手の内から出した2枚。
    pub fn own(&self) -> [Pai; 2] {
        self.own
    }

    /// 他家から取った牌。
    pub fn called(&self) -> Pai {
        self.called
    }

    /// 副露した3枚を返す。
    pub fn pai(&self) -> [Pai; 3] {
        [self.own[0], self.own[1], self.called]
    }

    /// 牌を取った相手を返す。
    pub fn from(&self) -> Relative {
        self.from
    }
}

impl fmt::Display for Peng {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.called.kind().suit_letter())?;
        write_pai(f, &self.own)?;
        write!(f, "{}{}", self.called.digit(), self.from.symbol())
    }
}

/// 大明槓。他家の打牌と、手の内の3枚で作る同じ牌4枚のカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Daminggang {
    own: [Pai; 3],
    called: Pai,
    from: Relative,
}

impl Daminggang {
    /// 大明槓を作る。`own` は手の内から出した3枚、`called` は取った牌、`from` はその相手。4枚が同じ牌種でなければ `ParseError::InvalidFulou`。
    pub fn new(mut own: [Pai; 3], called: Pai, from: Relative) -> Result<Daminggang, ParseError> {
        let all = [own[0], own[1], own[2], called];
        same_kind(&all)?;
        own.sort_unstable();
        Ok(Daminggang { own, called, from })
    }

    /// 手の内から出した3枚。
    pub fn own(&self) -> [Pai; 3] {
        self.own
    }

    /// 他家から取った牌。
    pub fn called(&self) -> Pai {
        self.called
    }

    /// 牌を取った相手を返す。
    pub fn from(&self) -> Relative {
        self.from
    }
}

impl fmt::Display for Daminggang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.called.kind().suit_letter())?;
        write_pai(f, &self.own)?;
        write!(f, "{}{}", self.called.digit(), self.from.symbol())
    }
}

/// 加槓。ポンした3枚に、手の内の1枚を加えたカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Jiagang {
    peng: Peng,
    added: Pai,
}

impl Jiagang {
    /// 加槓を作る。`added` がポンの牌と同じ牌種でなければ `ParseError::InvalidFulou`。
    pub fn new(peng: Peng, added: Pai) -> Result<Jiagang, ParseError> {
        if added.kind() != peng.called.kind() {
            return Err(ParseError::InvalidFulou);
        }
        Ok(Jiagang { peng, added })
    }

    /// 加槓のもとになったポン。
    pub fn peng(&self) -> Peng {
        self.peng
    }

    /// ポンに加えた牌。
    pub fn added(&self) -> Pai {
        self.added
    }
}

impl fmt::Display for Jiagang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.peng, self.added.digit())
    }
}

/// 暗槓。手の内の同じ牌4枚で作る、他家の牌を使わないカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Angang {
    pai: [Pai; 4],
}

impl Angang {
    /// 暗槓を作る。4枚が同じ牌種でなければ `ParseError::InvalidFulou`。
    pub fn new(mut pai: [Pai; 4]) -> Result<Angang, ParseError> {
        same_kind(&pai)?;
        pai.sort_unstable();
        Ok(Angang { pai })
    }

    /// カンした4枚を返す。
    pub fn pai(&self) -> [Pai; 4] {
        self.pai
    }
}

impl fmt::Display for Angang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.pai[0].kind().suit_letter())?;
        write_pai(f, &self.pai)
    }
}

/// 副露。チー・ポン・大明槓・加槓・暗槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fulou {
    /// チー。
    Chi(Chi),
    /// ポン。
    Peng(Peng),
    /// 大明槓。
    Daminggang(Daminggang),
    /// 加槓。
    Jiagang(Jiagang),
    /// 暗槓。
    Angang(Angang),
}

impl Fulou {
    /// 表記から副露を読む。形が副露として正しくなければ `ParseError::InvalidFulou`。
    pub fn parse(s: &str) -> Result<Fulou, ParseError> {
        let mut chars = s.chars();
        let suit = chars.next().ok_or(ParseError::InvalidFulou)?;
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut symbol = None;
        for c in chars {
            if let Some(rel) = Relative::from_symbol(c) {
                if symbol.replace(rel).is_some() {
                    return Err(ParseError::InvalidFulou);
                }
            } else if symbol.is_none() {
                before.push(c);
            } else {
                after.push(c);
            }
        }
        let pai = |c: &char| Pai::from_chars(suit, *c).map_err(|_| ParseError::InvalidFulou);
        let before = before.iter().map(pai).collect::<Result<Vec<_>, _>>()?;
        let after = after.iter().map(pai).collect::<Result<Vec<_>, _>>()?;

        match (symbol, before.as_slice(), after.as_slice()) {
            (None, &[a, b, c, d], []) => Ok(Fulou::Angang(Angang::new([a, b, c, d])?)),
            (Some(from), &[a, b, c, d], []) => {
                Ok(Fulou::Daminggang(Daminggang::new([a, b, c], d, from)?))
            }
            (Some(from), &[a, b, c], rest @ ([] | [_])) if same_kind(&[a, b, c]).is_ok() => {
                let peng = Peng::new([a, b], c, from)?;
                match rest {
                    [added] => Ok(Fulou::Jiagang(Jiagang::new(peng, *added)?)),
                    _ => Ok(Fulou::Peng(peng)),
                }
            }
            (Some(Relative::Prev), before, after) if !before.is_empty() => {
                let (called, mut own) = (
                    before[before.len() - 1],
                    before[..before.len() - 1].to_vec(),
                );
                own.extend_from_slice(after);
                match own.as_slice() {
                    &[x, y] => {
                        let shupai =
                            |t: Pai| Shupai::try_from(t).map_err(|_| ParseError::InvalidFulou);
                        Ok(Fulou::Chi(Chi::new(
                            shupai(called)?,
                            [shupai(x)?, shupai(y)?],
                        )?))
                    }
                    _ => Err(ParseError::InvalidFulou),
                }
            }
            _ => Err(ParseError::InvalidFulou),
        }
    }

    /// 副露を構成する牌を返す。チー・ポンは3枚、カンは4枚。
    pub fn pai(&self) -> FulouPai {
        match self {
            Fulou::Chi(m) => FulouPai::Three([m.called, m.own[0], m.own[1]].map(Pai::from)),
            Fulou::Peng(m) => FulouPai::Three(m.pai()),
            Fulou::Daminggang(m) => FulouPai::Four([m.own[0], m.own[1], m.own[2], m.called]),
            Fulou::Jiagang(m) => {
                let [a, b, c] = m.peng.pai();
                FulouPai::Four([a, b, c, m.added])
            }
            Fulou::Angang(m) => FulouPai::Four(m.pai),
        }
    }
}

/// 他家の牌を取る副露。チー・ポン・大明槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FulouMianzi {
    /// チー。
    Chi(Chi),
    /// ポン。
    Peng(Peng),
    /// 大明槓。
    Daminggang(Daminggang),
}

impl From<Chi> for FulouMianzi {
    fn from(m: Chi) -> FulouMianzi {
        FulouMianzi::Chi(m)
    }
}

impl From<Peng> for FulouMianzi {
    fn from(m: Peng) -> FulouMianzi {
        FulouMianzi::Peng(m)
    }
}

impl From<Daminggang> for FulouMianzi {
    fn from(m: Daminggang) -> FulouMianzi {
        FulouMianzi::Daminggang(m)
    }
}

impl From<FulouMianzi> for Fulou {
    fn from(fulou: FulouMianzi) -> Fulou {
        match fulou {
            FulouMianzi::Chi(m) => Fulou::Chi(m),
            FulouMianzi::Peng(m) => Fulou::Peng(m),
            FulouMianzi::Daminggang(m) => Fulou::Daminggang(m),
        }
    }
}

/// 手の内の牌でするカン。加槓・暗槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gang {
    /// 加槓。
    Jiagang(Jiagang),
    /// 暗槓。
    Angang(Angang),
}

impl From<Jiagang> for Gang {
    fn from(m: Jiagang) -> Gang {
        Gang::Jiagang(m)
    }
}

impl From<Angang> for Gang {
    fn from(m: Angang) -> Gang {
        Gang::Angang(m)
    }
}

impl From<Gang> for Fulou {
    fn from(gang: Gang) -> Fulou {
        match gang {
            Gang::Jiagang(m) => Fulou::Jiagang(m),
            Gang::Angang(m) => Fulou::Angang(m),
        }
    }
}

/// 副露の数。0〜4。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NFulou(u8);

impl NFulou {
    const MAX: u8 = 4;

    /// 副露が1つもない。
    pub const ZERO: NFulou = NFulou(0);

    /// `n` から副露の数を作る。4を超えれば `None`。
    pub fn new(n: usize) -> Option<NFulou> {
        u8::try_from(n)
            .ok()
            .filter(|&n| n <= NFulou::MAX)
            .map(NFulou)
    }

    /// 副露の数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

/// 副露を構成する牌。枚数（3枚か4枚）を型で区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FulouPai {
    /// チー・ポンの3枚。
    Three([Pai; 3]),
    /// カンの4枚。
    Four([Pai; 4]),
}

impl FulouPai {
    /// 牌を、枚数によらない列として返す。
    pub fn as_slice(&self) -> &[Pai] {
        match self {
            FulouPai::Three(pai) => pai,
            FulouPai::Four(pai) => pai,
        }
    }
}

impl IntoIterator for FulouPai {
    type Item = Pai;
    type IntoIter = std::vec::IntoIter<Pai>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().to_vec().into_iter()
    }
}

impl fmt::Display for Fulou {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fulou::Chi(m) => m.fmt(f),
            Fulou::Peng(m) => m.fmt(f),
            Fulou::Daminggang(m) => m.fmt(f),
            Fulou::Jiagang(m) => m.fmt(f),
            Fulou::Angang(m) => m.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_display() {
        let m = Fulou::parse("m31-2").unwrap();
        assert_eq!(m.to_string(), "m1-23");
        assert!(Fulou::parse("m555").is_err());
    }

    #[test]
    fn invalid_melds() {
        for s in [
            "m135-", "m1-2", "z1-23", "m123+", "m555", "m5=", "z888=", "", "m555=x", "m1-23x",
            "m5555+x", "m555=5x",
        ] {
            assert_eq!(Fulou::parse(s), Err(ParseError::InvalidFulou), "{s}");
        }
    }

    #[test]
    fn chi_own_tiles_are_normalized() {
        assert_eq!(Fulou::parse("m1-32"), Fulou::parse("m1-23"));
    }

    #[test]
    fn peng_keeps_the_called_tile_last() {
        let called_plain = Fulou::parse("m055=").unwrap();
        assert_eq!(called_plain, Fulou::parse("m505=").unwrap());
        assert_eq!(called_plain.to_string(), "m505=");
        assert_ne!(called_plain, Fulou::parse("m550=").unwrap());
        assert_eq!(Fulou::parse("m550=").unwrap().to_string(), "m550=");
    }

    #[test]
    fn daminggang_and_jiagang_keep_the_red_tile_position() {
        assert_ne!(Fulou::parse("m5550+"), Fulou::parse("m5505+"));
        assert_ne!(Fulou::parse("m555=0"), Fulou::parse("m555=5"));
        assert_eq!(Fulou::parse("m5505+").unwrap().to_string(), "m5505+");
    }

    #[test]
    fn chi_lowest_tile() {
        let Fulou::Chi(chi) = Fulou::parse("p4-35").unwrap() else {
            panic!("not a chi");
        };
        assert_eq!(chi.lowest(), (Suit::Pin, Rank::new(3).unwrap()));
    }

    #[test]
    fn n_fulou_is_range_checked() {
        assert!(NFulou::new(5).is_none());
        assert!(NFulou::new(usize::MAX).is_none());
        assert_eq!(NFulou::new(0).unwrap().get(), 0);
        assert_eq!(NFulou::new(4).unwrap().get(), 4);
    }

    #[test]
    fn tiles_keep_the_fulou_size() {
        let size = |s: &str| match Fulou::parse(s).unwrap().pai() {
            FulouPai::Three(t) => t.len(),
            FulouPai::Four(t) => t.len(),
        };
        assert_eq!(size("m1-23"), 3);
        assert_eq!(size("m555="), 3);
        assert_eq!(size("m5550+"), 4);
        assert_eq!(size("m555=5"), 4);
        assert_eq!(size("m5555"), 4);
        let pai = Fulou::parse("m5505+").unwrap().pai();
        assert_eq!(
            pai.as_slice()
                .iter()
                .map(Pai::to_string)
                .collect::<Vec<_>>(),
            ["m5", "m5", "m0", "m5"]
        );
    }

    #[test]
    fn constructors_validate() {
        let t = |s| Pai::parse(s).unwrap();
        let n = |s| Shupai::try_from(t(s)).unwrap();
        assert!(Chi::new(n("m1"), [n("m2"), n("p3")]).is_err());
        assert!(Chi::new(n("m1"), [n("m2"), n("m4")]).is_err());
        assert!(Chi::new(n("m3"), [n("m1"), n("m2")]).is_ok());
        assert!(Peng::new([t("m1"), t("m1")], t("m2"), Relative::Next).is_err());
        assert!(Angang::new([t("z1"), t("z1"), t("z1"), t("z2")]).is_err());
        let peng = Peng::new([t("m1"), t("m1")], t("m1"), Relative::Next).unwrap();
        assert!(Jiagang::new(peng, t("m2")).is_err());
    }

    /// p055=0 : 正常 => p505=0
    #[test]
    fn the_red_tile_of_a_jiagang_moves_before_the_called_tile() {
        assert_eq!(Fulou::parse("p055=0").unwrap().to_string(), "p505=0");
    }

    /// p000=0 : 正常 => p000=0
    #[test]
    fn a_jiagang_of_red_tiles_is_kept() {
        assert_eq!(Fulou::parse("p000=0").unwrap().to_string(), "p000=0");
    }

    /// s0555- : 正常 => s5505-
    #[test]
    fn the_red_tile_of_a_daminggang_moves_before_the_called_tile() {
        assert_eq!(Fulou::parse("s0555-").unwrap().to_string(), "s5505-");
    }

    /// s0055- : 正常 => s5005-
    #[test]
    fn two_red_tiles_of_a_daminggang_are_ordered() {
        assert_eq!(Fulou::parse("s0055-").unwrap().to_string(), "s5005-");
    }

    /// s0005 : 正常 => s5000
    #[test]
    fn an_angang_puts_the_plain_five_first() {
        assert_eq!(Fulou::parse("s0005").unwrap().to_string(), "s5000");
    }

    /// s0000 : 正常 => s0000
    #[test]
    fn an_angang_of_red_tiles_is_kept() {
        assert_eq!(Fulou::parse("s0000").unwrap().to_string(), "s0000");
    }

    /// m460- : 正常 => m40-6
    #[test]
    fn the_red_five_of_a_chi_is_put_in_order() {
        assert_eq!(Fulou::parse("m460-").unwrap().to_string(), "m40-6");
    }

    /// m1234- : 不正
    #[test]
    fn four_different_tiles_with_a_caller_are_invalid() {
        assert!(Fulou::parse("m1234-").is_err());
    }

    /// m1234 : 不正
    #[test]
    fn four_different_tiles_are_invalid() {
        assert!(Fulou::parse("m1234").is_err());
    }

    /// z111=0 : 不正
    #[test]
    fn a_red_honor_cannot_be_added() {
        assert!(Fulou::parse("z111=0").is_err());
    }
}
