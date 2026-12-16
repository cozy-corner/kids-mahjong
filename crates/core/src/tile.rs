//! 牌の型と、その表記の読み書き。

use std::fmt;

/// 牌・副露・手牌の表記を読むときの誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// 牌の表記が不正（存在しない牌、余分な文字など）、または赤にできない牌を赤にした。
    InvalidTile,
    /// 副露の表記が不正、または副露と手牌の組み合わせが成り立たない。
    InvalidMeld,
    /// 同じ牌が5枚以上、または手牌・副露の枚数が上限を超える。
    TooMany,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ParseError::InvalidTile => "invalid tile",
            ParseError::InvalidMeld => "invalid meld",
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
pub enum Honor {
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

impl Honor {
    pub(crate) const ALL: [Honor; 7] = [
        Honor::East,
        Honor::South,
        Honor::West,
        Honor::North,
        Honor::White,
        Honor::Green,
        Honor::Red,
    ];

    pub(crate) fn digit(self) -> char {
        match self {
            Honor::East => '1',
            Honor::South => '2',
            Honor::West => '3',
            Honor::North => '4',
            Honor::White => '5',
            Honor::Green => '6',
            Honor::Red => '7',
        }
    }

    pub(crate) fn from_digit(c: char) -> Option<Honor> {
        Honor::ALL.into_iter().find(|h| h.digit() == c)
    }

    pub(crate) fn is_wind(self) -> bool {
        match self {
            Honor::East | Honor::South | Honor::West | Honor::North => true,
            Honor::White | Honor::Green | Honor::Red => false,
        }
    }

    pub(crate) fn is_dragon(self) -> bool {
        match self {
            Honor::East | Honor::South | Honor::West | Honor::North => false,
            Honor::White | Honor::Green | Honor::Red => true,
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
    Number(Suit, Rank),
    /// 字牌。
    Honor(Honor),
}

pub(crate) const HONOR_LETTER: char = 'z';

const RED_DIGIT: char = '0';

pub(crate) const KIND_COUNT: usize = 34;

impl TileKind {
    pub(crate) fn all() -> impl Iterator<Item = TileKind> {
        let numbers = Suit::ALL.into_iter().flat_map(|suit| {
            Rank::ALL
                .into_iter()
                .map(move |rank| TileKind::Number(suit, rank))
        });
        numbers.chain(Honor::ALL.into_iter().map(TileKind::Honor))
    }

    /// ドラ表示牌 `indicator` が指す、ドラの牌種。数牌は次の数字（9の次は1）、風牌は東南西北の順、三元牌は白發中の順。
    /// 電脳麻将の `Shan.zhenbaopai` に当たる。
    pub fn zhenbaopai(indicator: TileKind) -> TileKind {
        match indicator {
            TileKind::Number(suit, rank) => TileKind::Number(suit, rank.next_wrapping()),
            TileKind::Honor(honor) => TileKind::Honor(match honor {
                Honor::East => Honor::South,
                Honor::South => Honor::West,
                Honor::West => Honor::North,
                Honor::North => Honor::East,
                Honor::White => Honor::Green,
                Honor::Green => Honor::Red,
                Honor::Red => Honor::White,
            }),
        }
    }

    pub(crate) fn is_yaojiu(self) -> bool {
        match self {
            TileKind::Number(_, rank) => matches!(rank.get(), 1 | 9),
            TileKind::Honor(_) => true,
        }
    }

    pub(crate) fn suit_letter(self) -> char {
        match self {
            TileKind::Number(suit, _) => suit.letter(),
            TileKind::Honor(_) => HONOR_LETTER,
        }
    }
}

/// 同じ牌種の枚数。0〜4を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TileCount(u8);

impl TileCount {
    /// 0枚。
    pub const ZERO: TileCount = TileCount(0);
    /// 1枚。
    pub const ONE: TileCount = TileCount(1);
    /// 2枚。
    pub const TWO: TileCount = TileCount(2);
    const MAX: u8 = 4;

    /// `n` から枚数を作る。4を超えれば `None`。
    pub fn new(n: u8) -> Option<TileCount> {
        (n <= TileCount::MAX).then_some(TileCount(n))
    }

    /// 枚数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    /// 枚数を足す。合計が4を超えれば `None`。
    pub fn checked_add(self, other: TileCount) -> Option<TileCount> {
        self.0.checked_add(other.0).and_then(TileCount::new)
    }

    /// 枚数を引く。0未満になれば `None`。
    pub fn checked_sub(self, other: TileCount) -> Option<TileCount> {
        self.0.checked_sub(other.0).map(TileCount)
    }
}

/// 牌1枚。牌の種類と、赤かどうかを持つ。赤にできるのは5の数牌だけ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    kind: TileKind,
    red: bool,
}

impl Tile {
    /// 牌を作る。5の数牌以外を赤にしようとすると `ParseError::InvalidTile`。
    pub fn new(kind: TileKind, red: bool) -> Result<Tile, ParseError> {
        match kind {
            TileKind::Number(_, rank) if rank.get() == 5 => Ok(Tile { kind, red }),
            _ if !red => Ok(Tile { kind, red }),
            _ => Err(ParseError::InvalidTile),
        }
    }

    pub(crate) fn plain(kind: TileKind) -> Tile {
        Tile { kind, red: false }
    }

    pub(crate) fn red_five(suit: Suit) -> Tile {
        let kind = TileKind::Number(suit, Rank(5));
        Tile { kind, red: true }
    }

    /// 牌の種類を返す。
    pub fn kind(self) -> TileKind {
        self.kind
    }

    /// 赤牌かを返す。
    pub fn is_red(self) -> bool {
        self.red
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
        if suit == HONOR_LETTER {
            let honor = Honor::from_digit(digit).ok_or(ParseError::InvalidTile)?;
            return Ok(Tile::plain(TileKind::Honor(honor)));
        }
        let suit = Suit::from_letter(suit).ok_or(ParseError::InvalidTile)?;
        if digit == RED_DIGIT {
            return Ok(Tile::red_five(suit));
        }
        let rank = Rank::from_digit(digit).ok_or(ParseError::InvalidTile)?;
        Ok(Tile::plain(TileKind::Number(suit, rank)))
    }

    pub(crate) fn digit(self) -> char {
        match self.kind {
            TileKind::Number(_, _) if self.red => RED_DIGIT,
            TileKind::Number(_, rank) => rank.digit(),
            TileKind::Honor(honor) => honor.digit(),
        }
    }
}

/// 数牌1枚。色・数字と、赤かどうかを持つ。字牌は表せない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NumberTile {
    suit: Suit,
    rank: Rank,
    red: bool,
}

impl NumberTile {
    /// 色を返す。
    pub fn suit(self) -> Suit {
        self.suit
    }

    /// 数字を返す。
    pub fn rank(self) -> Rank {
        self.rank
    }
}

impl From<NumberTile> for Tile {
    fn from(t: NumberTile) -> Tile {
        Tile {
            kind: TileKind::Number(t.suit, t.rank),
            red: t.red,
        }
    }
}

impl TryFrom<Tile> for NumberTile {
    type Error = ParseError;

    fn try_from(t: Tile) -> Result<NumberTile, ParseError> {
        match t.kind {
            TileKind::Number(suit, rank) => Ok(NumberTile {
                suit,
                rank,
                red: t.red,
            }),
            TileKind::Honor(_) => Err(ParseError::InvalidTile),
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
            Tile::new(TileKind::Honor(Honor::East), true),
            Err(ParseError::InvalidTile)
        );
        assert_eq!(Tile::parse("z0"), Err(ParseError::InvalidTile));
        let three = Tile::parse("m3").unwrap();
        assert_eq!(Tile::new(three.kind(), true), Err(ParseError::InvalidTile));
        let red = Tile::parse("p0").unwrap();
        assert!(red.is_red());
        assert_eq!(red.to_string(), "p0");
        assert_eq!(Tile::parse("z7").unwrap().to_string(), "z7");
        assert_eq!(Tile::parse("s5").unwrap().to_string(), "s5");
        assert_eq!(Tile::parse("m55"), Err(ParseError::InvalidTile));
    }

    #[test]
    fn numeric_tiles_convert_to_and_from_tiles() {
        let red = Tile::parse("s0").unwrap();
        let n = NumberTile::try_from(red).unwrap();
        assert_eq!((n.suit(), n.rank().get()), (Suit::Sou, 5));
        assert_eq!(Tile::from(n), red);
        assert_eq!(
            NumberTile::try_from(Tile::parse("z1").unwrap()),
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
        assert_eq!(Honor::from_digit('8'), None);
        assert_eq!(Honor::from_digit('0'), None);
        assert_eq!(Rank::from_digit('0'), None);
    }

    #[test]
    fn rank_wraps_to_the_next() {
        assert_eq!(Rank::new(9).unwrap().next_wrapping(), Rank::new(1).unwrap());
        assert_eq!(Rank::new(4).unwrap().next_wrapping(), Rank::new(5).unwrap());
        assert_eq!(TileKind::all().count(), KIND_COUNT);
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
    fn tile_count_is_range_checked() {
        assert!(TileCount::new(5).is_none());
        assert!(TileCount::new(255).is_none());
        assert_eq!(TileCount::new(4).unwrap().get(), 4);
        assert_eq!(TileCount::new(0), Some(TileCount::ZERO));
        let four = TileCount::new(4).unwrap();
        assert_eq!(four.checked_add(TileCount::ONE), None);
        assert_eq!(TileCount::ONE.checked_add(TileCount::TWO).unwrap().get(), 3);
        assert_eq!(TileCount::ONE.checked_sub(TileCount::TWO), None);
        assert_eq!(four.checked_sub(TileCount::TWO), Some(TileCount::TWO));
    }
}
