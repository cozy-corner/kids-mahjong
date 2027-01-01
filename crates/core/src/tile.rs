//! 牌の型と、その表記の読み書き。

use std::fmt;

/// 牌・副露・手牌の表記を読むときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// 牌の表記が不正（存在しない牌、余分な文字など）、または赤にできない牌を赤にした。
    InvalidTile,
    /// 副露の表記が不正、または副露と手牌の組み合わせが成り立たない。
    InvalidFulou,
    /// 同じ牌が5枚以上、または手牌・副露の枚数が上限を超える。
    TooMany,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ParseError::InvalidTile => "invalid tile",
            ParseError::InvalidFulou => "invalid meld",
            ParseError::TooMany => "too many tiles",
        })
    }
}

impl std::error::Error for ParseError {}

/// 数牌の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Suit {
    /// 萬子。表記は `m`。
    Man,
    /// 筒子。表記は `p`。
    Pin,
    /// 索子。表記は `s`。
    Sou,
}

impl Suit {
    pub(crate) const ALL: [Suit; 3] = [Suit::Man, Suit::Pin, Suit::Sou];

    pub(crate) fn letter(self) -> char {
        match self {
            Suit::Man => 'm',
            Suit::Pin => 'p',
            Suit::Sou => 's',
        }
    }

    pub(crate) fn from_letter(c: char) -> Option<Suit> {
        Suit::ALL.into_iter().find(|s| s.letter() == c)
    }
}

/// 字牌。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Zipai {
    /// 東。表記は `z1`。
    East,
    /// 南。表記は `z2`。
    South,
    /// 西。表記は `z3`。
    West,
    /// 北。表記は `z4`。
    North,
    /// 白。表記は `z5`。
    White,
    /// 發。表記は `z6`。
    Green,
    /// 中。表記は `z7`。
    Red,
}

impl Zipai {
    pub(crate) const ALL: [Zipai; 7] = [
        Zipai::East,
        Zipai::South,
        Zipai::West,
        Zipai::North,
        Zipai::White,
        Zipai::Green,
        Zipai::Red,
    ];

    pub(crate) fn digit(self) -> char {
        match self {
            Zipai::East => '1',
            Zipai::South => '2',
            Zipai::West => '3',
            Zipai::North => '4',
            Zipai::White => '5',
            Zipai::Green => '6',
            Zipai::Red => '7',
        }
    }

    pub(crate) fn from_digit(c: char) -> Option<Zipai> {
        Zipai::ALL.into_iter().find(|h| h.digit() == c)
    }

    pub(crate) fn is_wind(self) -> bool {
        match self {
            Zipai::East | Zipai::South | Zipai::West | Zipai::North => true,
            Zipai::White | Zipai::Green | Zipai::Red => false,
        }
    }

    pub(crate) fn is_sanyuanpai(self) -> bool {
        match self {
            Zipai::East | Zipai::South | Zipai::West | Zipai::North => false,
            Zipai::White | Zipai::Green | Zipai::Red => true,
        }
    }
}

/// 数牌の数字。1〜9だけを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    pub(crate) const ALL: [Rank; 9] = [
        Rank(1),
        Rank(2),
        Rank(3),
        Rank(4),
        Rank(5),
        Rank(6),
        Rank(7),
        Rank(8),
        Rank(9),
    ];

    /// `n` から数字を作る。1〜9の範囲外なら `None`。
    pub fn new(n: u8) -> Option<Rank> {
        Rank::ALL.into_iter().find(|r| r.0 == n)
    }

    pub(crate) fn digit(self) -> char {
        char::from(b'0' + self.0)
    }

    pub(crate) fn from_digit(c: char) -> Option<Rank> {
        Rank::ALL.into_iter().find(|r| r.digit() == c)
    }

    /// 数字を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    pub(crate) fn next_wrapping(self) -> Rank {
        Rank(self.0 % 9 + 1)
    }
}

/// 牌の種類。赤かどうかを区別しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TileKind {
    /// 数牌。色と数字で決まる。
    Shupai(Suit, Rank),
    /// 字牌。
    Zipai(Zipai),
}

pub(crate) const ZIPAI_LETTER: char = 'z';

const HONGPAI_DIGIT: char = '0';

pub(crate) const N_KIND: usize = 34;

impl TileKind {
    pub(crate) fn all() -> impl Iterator<Item = TileKind> {
        let numbers = Suit::ALL.into_iter().flat_map(|suit| {
            Rank::ALL
                .into_iter()
                .map(move |rank| TileKind::Shupai(suit, rank))
        });
        numbers.chain(Zipai::ALL.into_iter().map(TileKind::Zipai))
    }

    /// ドラ表示牌 `indicator` が指す、ドラの牌種。数牌は次の数字（9の次は1）、風牌は東南西北の順、三元牌は白發中の順。
    pub fn zhenbaopai(indicator: TileKind) -> TileKind {
        match indicator {
            TileKind::Shupai(suit, rank) => TileKind::Shupai(suit, rank.next_wrapping()),
            TileKind::Zipai(honor) => TileKind::Zipai(match honor {
                Zipai::East => Zipai::South,
                Zipai::South => Zipai::West,
                Zipai::West => Zipai::North,
                Zipai::North => Zipai::East,
                Zipai::White => Zipai::Green,
                Zipai::Green => Zipai::Red,
                Zipai::Red => Zipai::White,
            }),
        }
    }

    pub(crate) fn is_yaojiu(self) -> bool {
        match self {
            TileKind::Shupai(_, rank) => matches!(rank.get(), 1 | 9),
            TileKind::Zipai(_) => true,
        }
    }

    pub(crate) fn suit_letter(self) -> char {
        match self {
            TileKind::Shupai(suit, _) => suit.letter(),
            TileKind::Zipai(_) => ZIPAI_LETTER,
        }
    }
}

/// 同じ牌種の枚数。0〜4を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct NPai(u8);

impl NPai {
    /// 0枚。
    pub const ZERO: NPai = NPai(0);
    /// 1枚。
    pub const ONE: NPai = NPai(1);
    /// 2枚。
    pub const TWO: NPai = NPai(2);
    const MAX: u8 = 4;

    /// `n` から枚数を作る。4を超えれば `None`。
    pub fn new(n: u8) -> Option<NPai> {
        (n <= NPai::MAX).then_some(NPai(n))
    }

    /// 枚数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    /// 枚数を足す。合計が4を超えれば `None`。
    pub fn checked_add(self, other: NPai) -> Option<NPai> {
        self.0.checked_add(other.0).and_then(NPai::new)
    }

    /// 枚数を引く。0未満になれば `None`。
    pub fn checked_sub(self, other: NPai) -> Option<NPai> {
        self.0.checked_sub(other.0).map(NPai)
    }
}

/// 牌1枚。牌の種類と、赤かどうかを持つ。赤にできるのは5の数牌だけ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    kind: TileKind,
    hongpai: bool,
}

impl Tile {
    /// 牌を作る。5の数牌以外を赤にしようとすると `ParseError::InvalidTile`。
    pub fn new(kind: TileKind, red: bool) -> Result<Tile, ParseError> {
        match kind {
            TileKind::Shupai(_, rank) if rank.get() == 5 => Ok(Tile { kind, hongpai: red }),
            _ if !red => Ok(Tile { kind, hongpai: red }),
            _ => Err(ParseError::InvalidTile),
        }
    }

    pub(crate) fn plain(kind: TileKind) -> Tile {
        Tile {
            kind,
            hongpai: false,
        }
    }

    pub(crate) fn hongpai(suit: Suit) -> Tile {
        let kind = TileKind::Shupai(suit, Rank(5));
        Tile {
            kind,
            hongpai: true,
        }
    }

    /// 牌の種類を返す。
    pub fn kind(self) -> TileKind {
        self.kind
    }

    /// 赤牌かを返す。
    pub fn is_hongpai(self) -> bool {
        self.hongpai
    }

    /// `m1`・`z7` のような2文字の表記から牌を読む。赤5は `m0`・`p0`・`s0`。
    /// 表記が不正なら `ParseError::InvalidTile`。
    pub fn parse(s: &str) -> Result<Tile, ParseError> {
        let mut chars = s.chars();
        match (chars.next(), chars.next(), chars.next()) {
            (Some(suit), Some(digit), None) => Tile::from_chars(suit, digit),
            _ => Err(ParseError::InvalidTile),
        }
    }

    pub(crate) fn from_chars(suit: char, digit: char) -> Result<Tile, ParseError> {
        if suit == ZIPAI_LETTER {
            let honor = Zipai::from_digit(digit).ok_or(ParseError::InvalidTile)?;
            return Ok(Tile::plain(TileKind::Zipai(honor)));
        }
        let suit = Suit::from_letter(suit).ok_or(ParseError::InvalidTile)?;
        if digit == HONGPAI_DIGIT {
            return Ok(Tile::hongpai(suit));
        }
        let rank = Rank::from_digit(digit).ok_or(ParseError::InvalidTile)?;
        Ok(Tile::plain(TileKind::Shupai(suit, rank)))
    }

    pub(crate) fn digit(self) -> char {
        match self.kind {
            TileKind::Shupai(_, _) if self.hongpai => HONGPAI_DIGIT,
            TileKind::Shupai(_, rank) => rank.digit(),
            TileKind::Zipai(honor) => honor.digit(),
        }
    }
}

/// 数牌1枚。色・数字と、赤かどうかを持つ。字牌は表せない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shupai {
    suit: Suit,
    rank: Rank,
    hongpai: bool,
}

impl Shupai {
    /// 色を返す。
    pub fn suit(self) -> Suit {
        self.suit
    }

    /// 数字を返す。
    pub fn rank(self) -> Rank {
        self.rank
    }
}

impl From<Shupai> for Tile {
    fn from(t: Shupai) -> Tile {
        Tile {
            kind: TileKind::Shupai(t.suit, t.rank),
            hongpai: t.hongpai,
        }
    }
}

impl TryFrom<Tile> for Shupai {
    type Error = ParseError;

    fn try_from(t: Tile) -> Result<Shupai, ParseError> {
        match t.kind {
            TileKind::Shupai(suit, rank) => Ok(Shupai {
                suit,
                rank,
                hongpai: t.hongpai,
            }),
            TileKind::Zipai(_) => Err(ParseError::InvalidTile),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.kind.suit_letter(), self.digit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_construction_rules() {
        assert_eq!(
            Tile::new(TileKind::Zipai(Zipai::East), true),
            Err(ParseError::InvalidTile)
        );
        assert_eq!(Tile::parse("z0"), Err(ParseError::InvalidTile));
        let three = Tile::parse("m3").unwrap();
        assert_eq!(Tile::new(three.kind(), true), Err(ParseError::InvalidTile));
        let red = Tile::parse("p0").unwrap();
        assert!(red.is_hongpai());
        assert_eq!(red.to_string(), "p0");
        assert_eq!(Tile::parse("z7").unwrap().to_string(), "z7");
        assert_eq!(Tile::parse("s5").unwrap().to_string(), "s5");
        assert_eq!(Tile::parse("m55"), Err(ParseError::InvalidTile));
    }

    #[test]
    fn numeric_tiles_convert_to_and_from_tiles() {
        let red = Tile::parse("s0").unwrap();
        let n = Shupai::try_from(red).unwrap();
        assert_eq!((n.suit(), n.rank().get()), (Suit::Sou, 5));
        assert_eq!(Tile::from(n), red);
        assert_eq!(
            Shupai::try_from(Tile::parse("z1").unwrap()),
            Err(ParseError::InvalidTile)
        );
    }

    #[test]
    fn digits_roundtrip_through_notation() {
        for kind in TileKind::all() {
            let tile = Tile::plain(kind);
            assert_eq!(Tile::parse(&tile.to_string()), Ok(tile));
        }
        assert_eq!(Rank::ALL.map(Rank::get), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(Rank::new(0).is_none());
        assert!(Rank::new(10).is_none());
        assert_eq!(Zipai::from_digit('8'), None);
        assert_eq!(Zipai::from_digit('0'), None);
        assert_eq!(Rank::from_digit('0'), None);
    }

    #[test]
    fn rank_wraps_to_the_next() {
        assert_eq!(Rank::new(9).unwrap().next_wrapping(), Rank::new(1).unwrap());
        assert_eq!(Rank::new(4).unwrap().next_wrapping(), Rank::new(5).unwrap());
        assert_eq!(TileKind::all().count(), N_KIND);
    }

    /// 一萬 → 二萬 / 九萬 → 一萬 / 赤五萬 → 六萬 / 東 → 南 / 北 → 東 / 白 → 發 / 中 → 白（筒子・索子も同じ）
    #[test]
    fn zhenbaopai_of_the_indicator() {
        for (indicator, dora) in [
            ("m1", "m2"),
            ("m9", "m1"),
            ("m0", "m6"),
            ("p1", "p2"),
            ("p9", "p1"),
            ("p0", "p6"),
            ("s1", "s2"),
            ("s9", "s1"),
            ("s0", "s6"),
            ("z1", "z2"),
            ("z4", "z1"),
            ("z5", "z6"),
            ("z7", "z5"),
        ] {
            let indicator = Tile::parse(indicator).unwrap().kind();
            let dora = Tile::parse(dora).unwrap().kind();
            assert_eq!(TileKind::zhenbaopai(indicator), dora);
        }
    }

    #[test]
    fn n_pai_is_range_checked() {
        assert!(NPai::new(5).is_none());
        assert!(NPai::new(255).is_none());
        assert_eq!(NPai::new(4).unwrap().get(), 4);
        assert_eq!(NPai::new(0), Some(NPai::ZERO));
        let four = NPai::new(4).unwrap();
        assert_eq!(four.checked_add(NPai::ONE), None);
        assert_eq!(NPai::ONE.checked_add(NPai::TWO).unwrap().get(), 3);
        assert_eq!(NPai::ONE.checked_sub(NPai::TWO), None);
        assert_eq!(four.checked_sub(NPai::TWO), Some(NPai::TWO));
    }
}
