use std::fmt;

use crate::tile::{NumberTile, ParseError, Run, RunPosition, Suit, Tile, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Relative {
    Next,
    Across,
    Prev,
}

impl Relative {
    fn symbol(self) -> char {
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

fn same_kind(first: Tile, rest: &[Tile]) -> Result<TileKind, ParseError> {
    let first = first.kind();
    if rest.iter().all(|t| t.kind() == first) {
        Ok(first)
    } else {
        Err(ParseError::InvalidMeld)
    }
}

fn write_tiles(f: &mut fmt::Formatter<'_>, tiles: &[Tile]) -> fmt::Result {
    for t in tiles {
        write!(f, "{}", t.digit())?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chi {
    suit: Suit,
    run: Run,
    called: RunPosition,
    red_five: bool,
}

impl Chi {
    pub fn new(called: NumberTile, own: [NumberTile; 2]) -> Result<Chi, ParseError> {
        let suit = called.suit();
        if own.iter().any(|t| t.suit() != suit) {
            return Err(ParseError::InvalidMeld);
        }
        let tiles = [called, own[0], own[1]];
        let mut ranks = tiles.map(|t| t.rank());
        ranks.sort_unstable();
        let [low, _, high] = ranks;
        let run = Run::starting_at(low)
            .filter(|run| run.ranks() == ranks)
            .ok_or(ParseError::InvalidMeld)?;
        let called = match called.rank() {
            rank if rank == low => RunPosition::Low,
            rank if rank == high => RunPosition::High,
            _ => RunPosition::Middle,
        };
        let red_five = tiles.into_iter().any(|t| Tile::from(t).is_red());
        Ok(Chi {
            suit,
            run,
            called,
            red_five,
        })
    }

    fn tile_at(&self, position: RunPosition) -> NumberTile {
        NumberTile::in_run(self.suit, self.run.rank_at(position), self.red_five)
    }

    fn sorted(&self) -> [(NumberTile, bool); 3] {
        RunPosition::ALL.map(|position| (self.tile_at(position), position == self.called))
    }

    pub fn called(&self) -> NumberTile {
        self.tile_at(self.called)
    }

    pub fn own(&self) -> [NumberTile; 2] {
        let own = match self.called {
            RunPosition::Low => [RunPosition::Middle, RunPosition::High],
            RunPosition::Middle => [RunPosition::Low, RunPosition::High],
            RunPosition::High => [RunPosition::Low, RunPosition::Middle],
        };
        own.map(|position| self.tile_at(position))
    }

    pub(crate) fn run(&self) -> (Suit, Run) {
        (self.suit, self.run)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pon {
    tiles: [Tile; 3],
    from: Relative,
}

impl Pon {
    pub fn new(mut tiles: [Tile; 3], from: Relative) -> Result<Pon, ParseError> {
        let [first, rest @ ..] = tiles;
        same_kind(first, &rest)?;
        tiles.sort_unstable();
        Ok(Pon { tiles, from })
    }

    pub fn tiles(&self) -> [Tile; 3] {
        self.tiles
    }

    pub fn from(&self) -> Relative {
        self.from
    }
}

impl fmt::Display for Pon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.tiles[0].kind().suit_letter())?;
        write_tiles(f, &self.tiles)?;
        write!(f, "{}", self.from.symbol())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Daiminkan {
    own: [Tile; 3],
    called: Tile,
    from: Relative,
}

impl Daiminkan {
    pub fn new(mut own: [Tile; 3], called: Tile, from: Relative) -> Result<Daiminkan, ParseError> {
        same_kind(called, &own)?;
        own.sort_unstable();
        Ok(Daiminkan { own, called, from })
    }

    pub fn own(&self) -> [Tile; 3] {
        self.own
    }

    pub fn called(&self) -> Tile {
        self.called
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kakan {
    pon: Pon,
    added: Tile,
}

impl Kakan {
    pub fn new(pon: Pon, added: Tile) -> Result<Kakan, ParseError> {
        if added.kind() != pon.tiles[0].kind() {
            return Err(ParseError::InvalidMeld);
        }
        Ok(Kakan { pon, added })
    }

    pub fn pon(&self) -> Pon {
        self.pon
    }

    pub fn added(&self) -> Tile {
        self.added
    }
}

impl fmt::Display for Kakan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.pon, self.added.digit())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ankan {
    tiles: [Tile; 4],
}

impl Ankan {
    pub fn new(mut tiles: [Tile; 4]) -> Result<Ankan, ParseError> {
        let [first, rest @ ..] = tiles;
        same_kind(first, &rest)?;
        tiles.sort_unstable();
        Ok(Ankan { tiles })
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meld {
    Chi(Chi),
    Pon(Pon),
    Daiminkan(Daiminkan),
    Kakan(Kakan),
    Ankan(Ankan),
}

impl Meld {
    pub fn parse(s: &str) -> Result<Meld, ParseError> {
        let mut chars = s.chars();
        let suit = chars.next().ok_or(ParseError::InvalidMeld)?;
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut symbol = None;
        for c in chars {
            if let Some(rel) = Relative::from_symbol(c) {
                if symbol.replace(rel).is_some() {
                    return Err(ParseError::InvalidMeld);
                }
            } else if symbol.is_none() {
                before.push(c);
            } else {
                after.push(c);
            }
        }
        let tile = |c: &char| Tile::from_chars(suit, *c).map_err(|_| ParseError::InvalidMeld);
        let before = before.iter().map(tile).collect::<Result<Vec<_>, _>>()?;
        let after = after.iter().map(tile).collect::<Result<Vec<_>, _>>()?;

        match (symbol, before.as_slice(), after.as_slice()) {
            (None, &[a, b, c, d], []) => Ok(Meld::Ankan(Ankan::new([a, b, c, d])?)),
            (Some(from), &[a, b, c, d], []) => {
                Ok(Meld::Daiminkan(Daiminkan::new([a, b, c], d, from)?))
            }
            (Some(from), &[a, b, c], rest @ ([] | [_])) if same_kind(a, &[b, c]).is_ok() => {
                let pon = Pon::new([a, b, c], from)?;
                match rest {
                    [added] => Ok(Meld::Kakan(Kakan::new(pon, *added)?)),
                    _ => Ok(Meld::Pon(pon)),
                }
            }
            (Some(Relative::Prev), [before @ .., called], after) => {
                let called = *called;
                let mut own = before.to_vec();
                own.extend_from_slice(after);
                match own.as_slice() {
                    &[x, y] => {
                        let number =
                            |t: Tile| NumberTile::try_from(t).map_err(|_| ParseError::InvalidMeld);
                        Ok(Meld::Chi(Chi::new(
                            number(called)?,
                            [number(x)?, number(y)?],
                        )?))
                    }
                    _ => Err(ParseError::InvalidMeld),
                }
            }
            _ => Err(ParseError::InvalidMeld),
        }
    }

    pub fn tiles(&self) -> MeldTiles {
        match self {
            Meld::Chi(m) => {
                let [a, b] = m.own();
                MeldTiles::Three([m.called(), a, b].map(Tile::from))
            }
            Meld::Pon(m) => MeldTiles::Three(m.tiles),
            Meld::Daiminkan(m) => {
                let [a, b, c] = m.own;
                MeldTiles::Four([a, b, c, m.called])
            }
            Meld::Kakan(m) => {
                let [a, b, c] = m.pon.tiles;
                MeldTiles::Four([a, b, c, m.added])
            }
            Meld::Ankan(m) => MeldTiles::Four(m.tiles),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeldTiles {
    Three([Tile; 3]),
    Four([Tile; 4]),
}

impl MeldTiles {
    pub fn as_slice(&self) -> &[Tile] {
        match self {
            MeldTiles::Three(tiles) => tiles,
            MeldTiles::Four(tiles) => tiles,
        }
    }
}

impl IntoIterator for MeldTiles {
    type Item = Tile;
    type IntoIter = std::iter::Chain<std::array::IntoIter<Tile, 3>, std::option::IntoIter<Tile>>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            MeldTiles::Three(tiles) => tiles.into_iter().chain(None),
            MeldTiles::Four([a, b, c, d]) => [a, b, c].into_iter().chain(Some(d)),
        }
    }
}

impl fmt::Display for Meld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Meld::Chi(m) => m.fmt(f),
            Meld::Pon(m) => m.fmt(f),
            Meld::Daiminkan(m) => m.fmt(f),
            Meld::Kakan(m) => m.fmt(f),
            Meld::Ankan(m) => m.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::Rank;

    #[test]
    fn parse_display() {
        let m = Meld::parse("m31-2").unwrap();
        assert_eq!(m.to_string(), "m1-23");
        assert!(Meld::parse("m555").is_err());
    }

    #[test]
    fn invalid_melds() {
        for s in [
            "m135-", "m1-2", "z1-23", "m123+", "m555", "m5=", "z888=", "", "m555=x", "m1-23x",
            "m5555+x", "m555=5x",
        ] {
            assert_eq!(Meld::parse(s), Err(ParseError::InvalidMeld), "{s}");
        }
    }

    #[test]
    fn chi_own_tiles_are_normalized() {
        assert_eq!(Meld::parse("m1-32"), Meld::parse("m1-23"));
    }

    #[test]
    fn pon_notation_does_not_mark_the_called_tile() {
        let a = Meld::parse("m055=").unwrap();
        assert_eq!(a, Meld::parse("m505=").unwrap());
        assert_eq!(a, Meld::parse("m550=").unwrap());
        assert_eq!(a.to_string(), "m550=");
    }

    #[test]
    fn daiminkan_and_kakan_keep_the_red_tile_position() {
        assert_ne!(Meld::parse("m5550+"), Meld::parse("m5505+"));
        assert_ne!(Meld::parse("m555=0"), Meld::parse("m555=5"));
        assert_eq!(Meld::parse("m5505+").unwrap().to_string(), "m5505+");
    }

    #[test]
    fn meld_tiles_keep_their_size() {
        let tiles = |s| Meld::parse(s).unwrap().tiles();
        assert!(matches!(tiles("m1-23"), MeldTiles::Three(_)));
        assert!(matches!(tiles("m555=0"), MeldTiles::Four(_)));
        let quad: Vec<String> = tiles("m5550+").into_iter().map(|t| t.to_string()).collect();
        assert_eq!(quad, ["m5", "m5", "m5", "m0"]);
        assert_eq!(tiles("z111=").as_slice().len(), 3);
    }

    #[test]
    fn chi_tiles_come_from_its_run() {
        let t = |s| NumberTile::try_from(Tile::parse(s).unwrap()).unwrap();
        let chi = Chi::new(t("p0"), [t("p6"), t("p4")]).unwrap();
        assert_eq!(chi.called(), t("p0"));
        assert_eq!(chi.own(), [t("p4"), t("p6")]);
        let chi = Chi::new(t("s3"), [t("s0"), t("s4")]).unwrap();
        assert_eq!(chi.called(), t("s3"));
        assert_eq!(chi.own(), [t("s4"), t("s0")]);
        assert_eq!(chi.to_string(), "s3-40");
        assert_ne!(chi, Chi::new(t("s3"), [t("s5"), t("s4")]).unwrap());
    }

    #[test]
    fn chi_run() {
        let Meld::Chi(chi) = Meld::parse("p4-35").unwrap() else {
            panic!("not a chi");
        };
        assert_eq!(
            chi.run(),
            (Suit::Pin, Run::starting_at(Rank::THREE).unwrap())
        );
    }

    #[test]
    fn constructors_validate() {
        let t = |s| Tile::parse(s).unwrap();
        let n = |s| NumberTile::try_from(t(s)).unwrap();
        assert!(Chi::new(n("m1"), [n("m2"), n("p3")]).is_err());
        assert!(Chi::new(n("m1"), [n("m2"), n("m4")]).is_err());
        assert!(Chi::new(n("m3"), [n("m1"), n("m2")]).is_ok());
        assert!(Pon::new([t("m1"), t("m1"), t("m2")], Relative::Next).is_err());
        assert!(Ankan::new([t("z1"), t("z1"), t("z1"), t("z2")]).is_err());
        let pon = Pon::new([t("m1"), t("m1"), t("m1")], Relative::Next).unwrap();
        assert!(Kakan::new(pon, t("m2")).is_err());
    }
}
