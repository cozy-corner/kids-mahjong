use std::fmt;

use crate::tile::{NumberTile, ParseError, Rank, Suit, Tile, TileKind};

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

fn same_kind(tiles: &[Tile]) -> Result<TileKind, ParseError> {
    let first = tiles.first().ok_or(ParseError::InvalidMeld)?.kind();
    if tiles.iter().all(|t| t.kind() == first) {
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
    called: NumberTile,
    own: [NumberTile; 2],
}

impl Chi {
    pub fn new(called: NumberTile, mut own: [NumberTile; 2]) -> Result<Chi, ParseError> {
        let suit = called.suit();
        if own.iter().any(|t| t.suit() != suit) {
            return Err(ParseError::InvalidMeld);
        }
        let mut ranks = [called, own[0], own[1]].map(|t| t.rank().get());
        ranks.sort_unstable();
        if ranks[0] + 1 != ranks[1] || ranks[1] + 1 != ranks[2] {
            return Err(ParseError::InvalidMeld);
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

    pub fn called(&self) -> NumberTile {
        self.called
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pon {
    tiles: [Tile; 3],
    from: Relative,
}

impl Pon {
    pub fn new(mut tiles: [Tile; 3], from: Relative) -> Result<Pon, ParseError> {
        same_kind(&tiles)?;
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
        let all = [own[0], own[1], own[2], called];
        same_kind(&all)?;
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
        same_kind(&tiles)?;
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
            (Some(from), &[a, b, c], rest @ ([] | [_])) if same_kind(&[a, b, c]).is_ok() => {
                let pon = Pon::new([a, b, c], from)?;
                match rest {
                    [added] => Ok(Meld::Kakan(Kakan::new(pon, *added)?)),
                    _ => Ok(Meld::Pon(pon)),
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
            Meld::Chi(m) => MeldTiles::Three([m.called, m.own[0], m.own[1]].map(Tile::from)),
            Meld::Pon(m) => MeldTiles::Three(m.tiles),
            Meld::Daiminkan(m) => MeldTiles::Four([m.own[0], m.own[1], m.own[2], m.called]),
            Meld::Kakan(m) => {
                MeldTiles::Four([m.pon.tiles[0], m.pon.tiles[1], m.pon.tiles[2], m.added])
            }
            Meld::Ankan(m) => MeldTiles::Four(m.tiles),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeldCount(u8);

impl MeldCount {
    const MAX: usize = 4;

    pub fn new(n: usize) -> Option<MeldCount> {
        if n <= MeldCount::MAX {
            u8::try_from(n).ok().map(MeldCount)
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    type IntoIter = std::vec::IntoIter<Tile>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().to_vec().into_iter()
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
    fn chi_lowest_tile() {
        let Meld::Chi(chi) = Meld::parse("p4-35").unwrap() else {
            panic!("not a chi");
        };
        assert_eq!(chi.lowest(), (Suit::Pin, Rank::new(3).unwrap()));
    }

    #[test]
    fn meld_count_is_range_checked() {
        assert!(MeldCount::new(5).is_none());
        assert!(MeldCount::new(usize::MAX).is_none());
        assert_eq!(MeldCount::new(0).unwrap().get(), 0);
        assert_eq!(MeldCount::new(4).unwrap().get(), 4);
    }

    #[test]
    fn tiles_keep_the_meld_size() {
        let size = |s: &str| match Meld::parse(s).unwrap().tiles() {
            MeldTiles::Three(t) => t.len(),
            MeldTiles::Four(t) => t.len(),
        };
        assert_eq!(size("m1-23"), 3);
        assert_eq!(size("m555="), 3);
        assert_eq!(size("m5550+"), 4);
        assert_eq!(size("m555=5"), 4);
        assert_eq!(size("m5555"), 4);
        let tiles = Meld::parse("m5505+").unwrap().tiles();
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
        assert!(Pon::new([t("m1"), t("m1"), t("m2")], Relative::Next).is_err());
        assert!(Ankan::new([t("z1"), t("z1"), t("z1"), t("z2")]).is_err());
        let pon = Pon::new([t("m1"), t("m1"), t("m1")], Relative::Next).unwrap();
        assert!(Kakan::new(pon, t("m2")).is_err());
    }
}
