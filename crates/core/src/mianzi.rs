//! 副露（チー・ポン・カン）の型。

use std::fmt;

use crate::tile::{NumberTile, ParseError, Rank, Suit, Tile, TileKind};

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

fn same_kind(tiles: &[Tile]) -> Result<TileKind, ParseError> {
    let first = tiles.first().ok_or(ParseError::InvalidMianzi)?.kind();
    if tiles.iter().all(|t| t.kind() == first) {
        Ok(first)
    } else {
        Err(ParseError::InvalidMianzi)
    }
}

fn write_tiles(f: &mut fmt::Formatter<'_>, tiles: &[Tile]) -> fmt::Result {
    for t in tiles {
        write!(f, "{}", t.digit())?;
    }
    Ok(())
}

/// チー。上家の打牌と、手の内の2枚で作る数牌の順子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chi {
    called: NumberTile,
    own: [NumberTile; 2],
}

impl Chi {
    /// チーを作る。`called` は上家から取った牌、`own` は手の内から出した2枚。
    /// 3枚が同じ色の連続した数字でなければ `ParseError::InvalidMianzi`。
    pub fn new(called: NumberTile, mut own: [NumberTile; 2]) -> Result<Chi, ParseError> {
        let suit = called.suit();
        if own.iter().any(|t| t.suit() != suit) {
            return Err(ParseError::InvalidMianzi);
        }
        let mut ranks = [called, own[0], own[1]].map(|t| t.rank().get());
        ranks.sort_unstable();
        if ranks[0] + 1 != ranks[1] || ranks[1] + 1 != ranks[2] {
            return Err(ParseError::InvalidMianzi);
        }
        own.sort_unstable();
        Ok(Chi { called, own })
    }

    fn sorted(&self) -> [(NumberTile, bool); 3] {
        let mut v = [
            (self.called, true),
            (self.own[0], false),
            (self.own[1], false),
        ];
        v.sort_by_key(|(t, _)| t.rank());
        v
    }

    /// 上家から取った牌。
    pub fn called(&self) -> NumberTile {
        self.called
    }

    /// 手の内から出した2枚。
    pub fn own(&self) -> [NumberTile; 2] {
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
        for (tile, is_called) in sorted {
            write!(f, "{}", Tile::from(tile).digit())?;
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
    own: [Tile; 2],
    called: Tile,
    from: Relative,
}

impl Peng {
    /// ポンを作る。`own` は手の内から出した2枚、`called` は取った牌、`from` はその相手。3枚が同じ牌種でなければ `ParseError::InvalidMianzi`。
    pub fn new(mut own: [Tile; 2], called: Tile, from: Relative) -> Result<Peng, ParseError> {
        same_kind(&[own[0], own[1], called])?;
        own.sort_unstable();
        Ok(Peng { own, called, from })
    }

    /// 手の内から出した2枚。
    pub fn own(&self) -> [Tile; 2] {
        self.own
    }

    /// 他家から取った牌。
    pub fn called(&self) -> Tile {
        self.called
    }

    /// 副露した3枚を返す。
    pub fn tiles(&self) -> [Tile; 3] {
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
        write_tiles(f, &self.own)?;
        write!(f, "{}{}", self.called.digit(), self.from.symbol())
    }
}

/// 大明槓。他家の打牌と、手の内の3枚で作る同じ牌4枚のカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Daiminkan {
    own: [Tile; 3],
    called: Tile,
    from: Relative,
}

impl Daiminkan {
    /// 大明槓を作る。`own` は手の内から出した3枚、`called` は取った牌、`from` はその相手。4枚が同じ牌種でなければ `ParseError::InvalidMianzi`。
    pub fn new(mut own: [Tile; 3], called: Tile, from: Relative) -> Result<Daiminkan, ParseError> {
        let all = [own[0], own[1], own[2], called];
        same_kind(&all)?;
        own.sort_unstable();
        Ok(Daiminkan { own, called, from })
    }

    /// 手の内から出した3枚。
    pub fn own(&self) -> [Tile; 3] {
        self.own
    }

    /// 他家から取った牌。
    pub fn called(&self) -> Tile {
        self.called
    }

    /// 牌を取った相手を返す。
    pub fn from(&self) -> Relative {
        self.from
    }
}

impl fmt::Display for Daiminkan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.called.kind().suit_letter())?;
        write_tiles(f, &self.own)?;
        write!(f, "{}{}", self.called.digit(), self.from.symbol())
    }
}

/// 加槓。ポンした3枚に、手の内の1枚を加えたカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kakan {
    peng: Peng,
    added: Tile,
}

impl Kakan {
    /// 加槓を作る。`added` がポンの牌と同じ牌種でなければ `ParseError::InvalidMianzi`。
    pub fn new(peng: Peng, added: Tile) -> Result<Kakan, ParseError> {
        if added.kind() != peng.called.kind() {
            return Err(ParseError::InvalidMianzi);
        }
        Ok(Kakan { peng, added })
    }

    /// 加槓のもとになったポン。
    pub fn peng(&self) -> Peng {
        self.peng
    }

    /// ポンに加えた牌。
    pub fn added(&self) -> Tile {
        self.added
    }
}

impl fmt::Display for Kakan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.peng, self.added.digit())
    }
}

/// 暗槓。手の内の同じ牌4枚で作る、他家の牌を使わないカン。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ankan {
    tiles: [Tile; 4],
}

impl Ankan {
    /// 暗槓を作る。4枚が同じ牌種でなければ `ParseError::InvalidMianzi`。
    pub fn new(mut tiles: [Tile; 4]) -> Result<Ankan, ParseError> {
        same_kind(&tiles)?;
        tiles.sort_unstable();
        Ok(Ankan { tiles })
    }

    /// カンした4枚を返す。
    pub fn tiles(&self) -> [Tile; 4] {
        self.tiles
    }
}

impl fmt::Display for Ankan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tiles[0].kind().suit_letter())?;
        write_tiles(f, &self.tiles)
    }
}

/// 副露。チー・ポン・大明槓・加槓・暗槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mianzi {
    /// チー。
    Chi(Chi),
    /// ポン。
    Peng(Peng),
    /// 大明槓。
    Daiminkan(Daiminkan),
    /// 加槓。
    Kakan(Kakan),
    /// 暗槓。
    Ankan(Ankan),
}

impl Mianzi {
    /// 表記から副露を読む。形が副露として正しくなければ `ParseError::InvalidMianzi`。
    pub fn parse(s: &str) -> Result<Mianzi, ParseError> {
        let mut chars = s.chars();
        let suit = chars.next().ok_or(ParseError::InvalidMianzi)?;
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut symbol = None;
        for c in chars {
            if let Some(rel) = Relative::from_symbol(c) {
                if symbol.replace(rel).is_some() {
                    return Err(ParseError::InvalidMianzi);
                }
            } else if symbol.is_none() {
                before.push(c);
            } else {
                after.push(c);
            }
        }
        let tile = |c: &char| Tile::from_chars(suit, *c).map_err(|_| ParseError::InvalidMianzi);
        let before = before.iter().map(tile).collect::<Result<Vec<_>, _>>()?;
        let after = after.iter().map(tile).collect::<Result<Vec<_>, _>>()?;

        match (symbol, before.as_slice(), after.as_slice()) {
            (None, &[a, b, c, d], []) => Ok(Mianzi::Ankan(Ankan::new([a, b, c, d])?)),
            (Some(from), &[a, b, c, d], []) => {
                Ok(Mianzi::Daiminkan(Daiminkan::new([a, b, c], d, from)?))
            }
            (Some(from), &[a, b, c], rest @ ([] | [_])) if same_kind(&[a, b, c]).is_ok() => {
                let peng = Peng::new([a, b], c, from)?;
                match rest {
                    [added] => Ok(Mianzi::Kakan(Kakan::new(peng, *added)?)),
                    _ => Ok(Mianzi::Peng(peng)),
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
                        let number = |t: Tile| {
                            NumberTile::try_from(t).map_err(|_| ParseError::InvalidMianzi)
                        };
                        Ok(Mianzi::Chi(Chi::new(
                            number(called)?,
                            [number(x)?, number(y)?],
                        )?))
                    }
                    _ => Err(ParseError::InvalidMianzi),
                }
            }
            _ => Err(ParseError::InvalidMianzi),
        }
    }

    /// 副露を構成する牌を返す。チー・ポンは3枚、カンは4枚。
    pub fn tiles(&self) -> MianziTiles {
        match self {
            Mianzi::Chi(m) => MianziTiles::Three([m.called, m.own[0], m.own[1]].map(Tile::from)),
            Mianzi::Peng(m) => MianziTiles::Three(m.tiles()),
            Mianzi::Daiminkan(m) => MianziTiles::Four([m.own[0], m.own[1], m.own[2], m.called]),
            Mianzi::Kakan(m) => {
                let [a, b, c] = m.peng.tiles();
                MianziTiles::Four([a, b, c, m.added])
            }
            Mianzi::Ankan(m) => MianziTiles::Four(m.tiles),
        }
    }
}

/// 他家の牌を取る副露。チー・ポン・大明槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Call {
    /// チー。
    Chi(Chi),
    /// ポン。
    Peng(Peng),
    /// 大明槓。
    Daiminkan(Daiminkan),
}

impl From<Chi> for Call {
    fn from(m: Chi) -> Call {
        Call::Chi(m)
    }
}

impl From<Peng> for Call {
    fn from(m: Peng) -> Call {
        Call::Peng(m)
    }
}

impl From<Daiminkan> for Call {
    fn from(m: Daiminkan) -> Call {
        Call::Daiminkan(m)
    }
}

impl From<Call> for Mianzi {
    fn from(call: Call) -> Mianzi {
        match call {
            Call::Chi(m) => Mianzi::Chi(m),
            Call::Peng(m) => Mianzi::Peng(m),
            Call::Daiminkan(m) => Mianzi::Daiminkan(m),
        }
    }
}

/// 手の内の牌でするカン。加槓・暗槓のいずれか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kan {
    /// 加槓。
    Kakan(Kakan),
    /// 暗槓。
    Ankan(Ankan),
}

impl From<Kakan> for Kan {
    fn from(m: Kakan) -> Kan {
        Kan::Kakan(m)
    }
}

impl From<Ankan> for Kan {
    fn from(m: Ankan) -> Kan {
        Kan::Ankan(m)
    }
}

impl From<Kan> for Mianzi {
    fn from(kan: Kan) -> Mianzi {
        match kan {
            Kan::Kakan(m) => Mianzi::Kakan(m),
            Kan::Ankan(m) => Mianzi::Ankan(m),
        }
    }
}

/// 副露の数。0〜4。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MianziCount(u8);

impl MianziCount {
    const MAX: u8 = 4;

    /// 副露が1つもない。
    pub const ZERO: MianziCount = MianziCount(0);

    /// `n` から副露の数を作る。4を超えれば `None`。
    pub fn new(n: usize) -> Option<MianziCount> {
        u8::try_from(n)
            .ok()
            .filter(|&n| n <= MianziCount::MAX)
            .map(MianziCount)
    }

    /// 副露の数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

/// 副露を構成する牌。枚数（3枚か4枚）を型で区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MianziTiles {
    /// チー・ポンの3枚。
    Three([Tile; 3]),
    /// カンの4枚。
    Four([Tile; 4]),
}

impl MianziTiles {
    /// 牌を、枚数によらない列として返す。
    pub fn as_slice(&self) -> &[Tile] {
        match self {
            MianziTiles::Three(tiles) => tiles,
            MianziTiles::Four(tiles) => tiles,
        }
    }
}

impl IntoIterator for MianziTiles {
    type Item = Tile;
    type IntoIter = std::vec::IntoIter<Tile>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().to_vec().into_iter()
    }
}

impl fmt::Display for Mianzi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mianzi::Chi(m) => m.fmt(f),
            Mianzi::Peng(m) => m.fmt(f),
            Mianzi::Daiminkan(m) => m.fmt(f),
            Mianzi::Kakan(m) => m.fmt(f),
            Mianzi::Ankan(m) => m.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_display() {
        let m = Mianzi::parse("m31-2").unwrap();
        assert_eq!(m.to_string(), "m1-23");
        assert!(Mianzi::parse("m555").is_err());
    }

    #[test]
    fn invalid_melds() {
        for s in [
            "m135-", "m1-2", "z1-23", "m123+", "m555", "m5=", "z888=", "", "m555=x", "m1-23x",
            "m5555+x", "m555=5x",
        ] {
            assert_eq!(Mianzi::parse(s), Err(ParseError::InvalidMianzi), "{s}");
        }
    }

    #[test]
    fn chi_own_tiles_are_normalized() {
        assert_eq!(Mianzi::parse("m1-32"), Mianzi::parse("m1-23"));
    }

    #[test]
    fn peng_keeps_the_called_tile_last() {
        let called_plain = Mianzi::parse("m055=").unwrap();
        assert_eq!(called_plain, Mianzi::parse("m505=").unwrap());
        assert_eq!(called_plain.to_string(), "m505=");
        assert_ne!(called_plain, Mianzi::parse("m550=").unwrap());
        assert_eq!(Mianzi::parse("m550=").unwrap().to_string(), "m550=");
    }

    #[test]
    fn daiminkan_and_kakan_keep_the_red_tile_position() {
        assert_ne!(Mianzi::parse("m5550+"), Mianzi::parse("m5505+"));
        assert_ne!(Mianzi::parse("m555=0"), Mianzi::parse("m555=5"));
        assert_eq!(Mianzi::parse("m5505+").unwrap().to_string(), "m5505+");
    }

    #[test]
    fn chi_lowest_tile() {
        let Mianzi::Chi(chi) = Mianzi::parse("p4-35").unwrap() else {
            panic!("not a chi");
        };
        assert_eq!(chi.lowest(), (Suit::Pin, Rank::new(3).unwrap()));
    }

    #[test]
    fn mianzi_count_is_range_checked() {
        assert!(MianziCount::new(5).is_none());
        assert!(MianziCount::new(usize::MAX).is_none());
        assert_eq!(MianziCount::new(0).unwrap().get(), 0);
        assert_eq!(MianziCount::new(4).unwrap().get(), 4);
    }

    #[test]
    fn tiles_keep_the_mianzi_size() {
        let size = |s: &str| match Mianzi::parse(s).unwrap().tiles() {
            MianziTiles::Three(t) => t.len(),
            MianziTiles::Four(t) => t.len(),
        };
        assert_eq!(size("m1-23"), 3);
        assert_eq!(size("m555="), 3);
        assert_eq!(size("m5550+"), 4);
        assert_eq!(size("m555=5"), 4);
        assert_eq!(size("m5555"), 4);
        let tiles = Mianzi::parse("m5505+").unwrap().tiles();
        assert_eq!(
            tiles
                .as_slice()
                .iter()
                .map(Tile::to_string)
                .collect::<Vec<_>>(),
            ["m5", "m5", "m0", "m5"]
        );
    }

    #[test]
    fn constructors_validate() {
        let t = |s| Tile::parse(s).unwrap();
        let n = |s| NumberTile::try_from(t(s)).unwrap();
        assert!(Chi::new(n("m1"), [n("m2"), n("p3")]).is_err());
        assert!(Chi::new(n("m1"), [n("m2"), n("m4")]).is_err());
        assert!(Chi::new(n("m3"), [n("m1"), n("m2")]).is_ok());
        assert!(Peng::new([t("m1"), t("m1")], t("m2"), Relative::Next).is_err());
        assert!(Ankan::new([t("z1"), t("z1"), t("z1"), t("z2")]).is_err());
        let peng = Peng::new([t("m1"), t("m1")], t("m1"), Relative::Next).unwrap();
        assert!(Kakan::new(peng, t("m2")).is_err());
    }

    /// p055=0 : 正常 => p505=0
    #[test]
    fn the_red_tile_of_a_kakan_moves_before_the_called_tile() {
        assert_eq!(Mianzi::parse("p055=0").unwrap().to_string(), "p505=0");
    }

    /// p000=0 : 正常 => p000=0
    #[test]
    fn a_kakan_of_red_tiles_is_kept() {
        assert_eq!(Mianzi::parse("p000=0").unwrap().to_string(), "p000=0");
    }

    /// s0555- : 正常 => s5505-
    #[test]
    fn the_red_tile_of_a_daiminkan_moves_before_the_called_tile() {
        assert_eq!(Mianzi::parse("s0555-").unwrap().to_string(), "s5505-");
    }

    /// s0055- : 正常 => s5005-
    #[test]
    fn two_red_tiles_of_a_daiminkan_are_ordered() {
        assert_eq!(Mianzi::parse("s0055-").unwrap().to_string(), "s5005-");
    }

    /// s0005 : 正常 => s5000
    #[test]
    fn an_ankan_puts_the_plain_five_first() {
        assert_eq!(Mianzi::parse("s0005").unwrap().to_string(), "s5000");
    }

    /// s0000 : 正常 => s0000
    #[test]
    fn an_ankan_of_red_tiles_is_kept() {
        assert_eq!(Mianzi::parse("s0000").unwrap().to_string(), "s0000");
    }

    /// m460- : 正常 => m40-6
    #[test]
    fn the_red_five_of_a_chi_is_put_in_order() {
        assert_eq!(Mianzi::parse("m460-").unwrap().to_string(), "m40-6");
    }

    /// m1234- : 不正
    #[test]
    fn four_different_tiles_with_a_caller_are_invalid() {
        assert!(Mianzi::parse("m1234-").is_err());
    }

    /// m1234 : 不正
    #[test]
    fn four_different_tiles_are_invalid() {
        assert!(Mianzi::parse("m1234").is_err());
    }

    /// z111=0 : 不正
    #[test]
    fn a_red_honor_cannot_be_added() {
        assert!(Mianzi::parse("z111=0").is_err());
    }
}
