use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    InvalidTile,
    InvalidMeld,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Suit {
    Man,
    Pin,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Honor {
    East,
    South,
    West,
    North,
    White,
    Green,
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

    fn digit(self) -> char {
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

    fn from_digit(c: char) -> Option<Honor> {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum HonorClass {
    Winds,
    Dragons,
}

impl HonorClass {
    pub(crate) fn contains(self, honor: Honor) -> bool {
        match self {
            HonorClass::Winds => honor.is_wind(),
            HonorClass::Dragons => honor.is_dragon(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    pub const ONE: Rank = Rank(1);
    pub const TWO: Rank = Rank(2);
    pub const THREE: Rank = Rank(3);
    pub const FOUR: Rank = Rank(4);
    pub const FIVE: Rank = Rank(5);
    pub const SIX: Rank = Rank(6);
    pub const SEVEN: Rank = Rank(7);
    pub const EIGHT: Rank = Rank(8);
    pub const NINE: Rank = Rank(9);

    pub const ALL: [Rank; 9] = [
        Rank::ONE,
        Rank::TWO,
        Rank::THREE,
        Rank::FOUR,
        Rank::FIVE,
        Rank::SIX,
        Rank::SEVEN,
        Rank::EIGHT,
        Rank::NINE,
    ];

    pub fn new(n: u8) -> Option<Rank> {
        (Rank::ONE.0..=Rank::NINE.0).contains(&n).then_some(Rank(n))
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Rank::ONE | Rank::NINE)
    }

    pub(crate) fn next(self) -> Option<Rank> {
        Rank::new(self.0 + 1)
    }

    pub(crate) fn next_wrapping(self) -> Rank {
        match self.next() {
            Some(next) => next,
            None => Rank::ONE,
        }
    }

    pub(crate) fn offset(self) -> usize {
        usize::from(self.0 - 1)
    }

    fn digit(self) -> char {
        char::from(b'0' + self.0)
    }

    fn from_digit(c: char) -> Option<Rank> {
        Rank::ALL.into_iter().find(|r| r.digit() == c)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Run(Rank);

impl Run {
    pub(crate) const ALL: [Run; 7] = [
        Run(Rank::ONE),
        Run(Rank::TWO),
        Run(Rank::THREE),
        Run(Rank::FOUR),
        Run(Rank::FIVE),
        Run(Rank::SIX),
        Run(Rank::SEVEN),
    ];

    pub(crate) const STRAIGHT: [Run; 3] = [Run(Rank::ONE), Run(Rank::FOUR), Run(Rank::SEVEN)];

    pub(crate) fn starting_at(low: Rank) -> Option<Run> {
        (low <= Rank::SEVEN).then_some(Run(low))
    }

    pub(crate) fn ranks(self) -> [Rank; 3] {
        let Rank(low) = self.0;
        [self.0, Rank(low + 1), Rank(low + 2)]
    }

    pub(crate) fn has_terminal(self) -> bool {
        self.ranks().into_iter().any(Rank::is_terminal)
    }

    pub(crate) fn rank_at(self, position: RunPosition) -> Rank {
        let [low, middle, high] = self.ranks();
        match position {
            RunPosition::Low => low,
            RunPosition::Middle => middle,
            RunPosition::High => high,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum RunPosition {
    Low,
    Middle,
    High,
}

impl RunPosition {
    pub(crate) const ALL: [RunPosition; 3] =
        [RunPosition::Low, RunPosition::Middle, RunPosition::High];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TileKind {
    Number(Suit, Rank),
    Honor(Honor),
}

pub(crate) const HONOR_LETTER: char = 'z';

const RED_DIGIT: char = '0';

impl TileKind {
    pub(crate) const YAOJIU: [TileKind; 13] = [
        TileKind::Number(Suit::Man, Rank::ONE),
        TileKind::Number(Suit::Man, Rank::NINE),
        TileKind::Number(Suit::Pin, Rank::ONE),
        TileKind::Number(Suit::Pin, Rank::NINE),
        TileKind::Number(Suit::Sou, Rank::ONE),
        TileKind::Number(Suit::Sou, Rank::NINE),
        TileKind::Honor(Honor::East),
        TileKind::Honor(Honor::South),
        TileKind::Honor(Honor::West),
        TileKind::Honor(Honor::North),
        TileKind::Honor(Honor::White),
        TileKind::Honor(Honor::Green),
        TileKind::Honor(Honor::Red),
    ];

    pub(crate) const ALL: [TileKind; 34] = [
        TileKind::Number(Suit::Man, Rank::ONE),
        TileKind::Number(Suit::Man, Rank::TWO),
        TileKind::Number(Suit::Man, Rank::THREE),
        TileKind::Number(Suit::Man, Rank::FOUR),
        TileKind::Number(Suit::Man, Rank::FIVE),
        TileKind::Number(Suit::Man, Rank::SIX),
        TileKind::Number(Suit::Man, Rank::SEVEN),
        TileKind::Number(Suit::Man, Rank::EIGHT),
        TileKind::Number(Suit::Man, Rank::NINE),
        TileKind::Number(Suit::Pin, Rank::ONE),
        TileKind::Number(Suit::Pin, Rank::TWO),
        TileKind::Number(Suit::Pin, Rank::THREE),
        TileKind::Number(Suit::Pin, Rank::FOUR),
        TileKind::Number(Suit::Pin, Rank::FIVE),
        TileKind::Number(Suit::Pin, Rank::SIX),
        TileKind::Number(Suit::Pin, Rank::SEVEN),
        TileKind::Number(Suit::Pin, Rank::EIGHT),
        TileKind::Number(Suit::Pin, Rank::NINE),
        TileKind::Number(Suit::Sou, Rank::ONE),
        TileKind::Number(Suit::Sou, Rank::TWO),
        TileKind::Number(Suit::Sou, Rank::THREE),
        TileKind::Number(Suit::Sou, Rank::FOUR),
        TileKind::Number(Suit::Sou, Rank::FIVE),
        TileKind::Number(Suit::Sou, Rank::SIX),
        TileKind::Number(Suit::Sou, Rank::SEVEN),
        TileKind::Number(Suit::Sou, Rank::EIGHT),
        TileKind::Number(Suit::Sou, Rank::NINE),
        TileKind::Honor(Honor::East),
        TileKind::Honor(Honor::South),
        TileKind::Honor(Honor::West),
        TileKind::Honor(Honor::North),
        TileKind::Honor(Honor::White),
        TileKind::Honor(Honor::Green),
        TileKind::Honor(Honor::Red),
    ];

    pub(crate) fn all() -> impl Iterator<Item = TileKind> {
        TileKind::ALL.into_iter()
    }

    pub(crate) fn is_yaojiu(self) -> bool {
        match self {
            TileKind::Number(_, rank) => rank.is_terminal(),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TileCount(u8);

impl TileCount {
    pub const ZERO: TileCount = TileCount(0);
    pub const ONE: TileCount = TileCount(1);
    pub const TWO: TileCount = TileCount(2);
    pub const THREE: TileCount = TileCount(3);
    pub const FOUR: TileCount = TileCount(4);

    pub const fn new(n: u8) -> Option<TileCount> {
        if n <= TileCount::FOUR.0 {
            Some(TileCount(n))
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub(crate) fn checked_add(self, other: TileCount) -> Option<TileCount> {
        TileCount::new(self.0 + other.0)
    }

    pub(crate) fn checked_sub(self, other: TileCount) -> Option<TileCount> {
        self.0.checked_sub(other.0).map(TileCount)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    kind: TileKind,
    red: bool,
}

impl Tile {
    pub fn new(kind: TileKind, red: bool) -> Result<Tile, ParseError> {
        match kind {
            TileKind::Number(_, Rank::FIVE) => Ok(Tile { kind, red }),
            _ if !red => Ok(Tile { kind, red }),
            _ => Err(ParseError::InvalidTile),
        }
    }

    pub(crate) fn plain(kind: TileKind) -> Tile {
        Tile { kind, red: false }
    }

    pub(crate) fn red_five(suit: Suit) -> Tile {
        let kind = TileKind::Number(suit, Rank::FIVE);
        Tile { kind, red: true }
    }

    pub fn kind(self) -> TileKind {
        self.kind
    }

    pub fn is_red(self) -> bool {
        self.red
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NumberTile {
    suit: Suit,
    rank: Rank,
    red: bool,
}

impl NumberTile {
    pub(crate) fn in_run(suit: Suit, rank: Rank, red_five: bool) -> NumberTile {
        NumberTile {
            suit,
            rank,
            red: red_five && rank == Rank::FIVE,
        }
    }

    pub fn suit(self) -> Suit {
        self.suit
    }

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
    fn tile_counts_are_range_checked() {
        assert_eq!(TileCount::new(5), None);
        assert_eq!(TileCount::new(4), Some(TileCount::FOUR));
        assert_eq!(TileCount::FOUR.checked_add(TileCount::ONE), None);
        assert_eq!(TileCount::ONE.checked_sub(TileCount::TWO), None);
        assert_eq!(
            TileCount::THREE.checked_sub(TileCount::ONE),
            Some(TileCount::TWO)
        );
    }

    #[test]
    fn number_tiles_convert_to_and_from_tiles() {
        let red = Tile::parse("s0").unwrap();
        let n = NumberTile::try_from(red).unwrap();
        assert_eq!((n.suit(), n.rank()), (Suit::Sou, Rank::FIVE));
        assert_eq!(Tile::from(n), red);
        assert_eq!(
            NumberTile::try_from(Tile::parse("z1").unwrap()),
            Err(ParseError::InvalidTile)
        );
    }

    #[test]
    fn kinds_and_ranks_in_order() {
        let all: Vec<String> = TileKind::all()
            .map(|k| Tile::plain(k).to_string())
            .collect();
        assert_eq!(all.len(), 34);
        assert_eq!((all[0].as_str(), all[9].as_str()), ("m1", "p1"));
        assert_eq!((all[26].as_str(), all[33].as_str()), ("s9", "z7"));
        let yaojiu: Vec<TileKind> = TileKind::all().filter(|k| k.is_yaojiu()).collect();
        assert_eq!(yaojiu, TileKind::YAOJIU);
        let built: Vec<TileKind> = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.map(move |rank| TileKind::Number(suit, rank)))
            .chain(Honor::ALL.map(TileKind::Honor))
            .collect();
        assert_eq!(built, TileKind::ALL);
        assert_eq!(Rank::ALL.map(Rank::offset), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(Rank::NINE.next_wrapping(), Rank::ONE);
        assert_eq!(Rank::FOUR.next_wrapping(), Rank::FIVE);
        assert_eq!(Rank::NINE.next(), None);
        assert_eq!(Rank::new(0), None);
        assert_eq!(Rank::new(10), None);
        assert_eq!(Rank::ALL.map(Rank::get), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(Rank::ONE.is_terminal() && Rank::NINE.is_terminal());
        assert!(!Rank::FIVE.is_terminal());
        assert_eq!(
            Run::starting_at(Rank::SEVEN).map(Run::ranks),
            Some([Rank::SEVEN, Rank::EIGHT, Rank::NINE])
        );
        assert_eq!(Run::starting_at(Rank::EIGHT), None);
        assert!(Run::starting_at(Rank::TWO).is_some_and(|r| !r.has_terminal()));
    }
}
