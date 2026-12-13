use crate::counts::{SetCount, SuitMap, TileCounts, TileTotal};
use crate::meld::Meld;
use crate::tile::{HONOR_LETTER, ParseError, Rank, Suit, Tile, TileCount, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drawn {
    Tile(Tile),
    Meld,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hand {
    counts: TileCounts,
    reds: SuitMap<TileCount>,
    melds: Vec<Meld>,
    meld_count: SetCount,
    drawn: Option<Drawn>,
    riichi: bool,
}

fn parse_tiles(s: &str) -> Result<Vec<Tile>, ParseError> {
    let mut tiles = Vec::new();
    let mut suit: Option<char> = None;
    let mut run_has_tile = true;
    for c in s.chars() {
        if c == HONOR_LETTER || Suit::from_letter(c).is_some() {
            if !run_has_tile {
                return Err(ParseError::InvalidTile);
            }
            suit = Some(c);
            run_has_tile = false;
        } else {
            let suit = suit.ok_or(ParseError::InvalidTile)?;
            tiles.push(Tile::from_chars(suit, c)?);
            run_has_tile = true;
        }
    }
    if run_has_tile {
        Ok(tiles)
    } else {
        Err(ParseError::InvalidTile)
    }
}

impl Hand {
    pub fn from_notation(s: &str) -> Result<Hand, ParseError> {
        let (concealed, rest) = match s.split_once(',') {
            Some((concealed, melds)) => (concealed, melds.split(',').collect()),
            None => (s, Vec::new()),
        };
        let (concealed, riichi) = match concealed.strip_suffix('*') {
            Some(rest) => (rest, true),
            None => (concealed, false),
        };
        let tiles = parse_tiles(concealed)?;

        let mut melds = Vec::new();
        let mut drawn_meld = false;
        for (i, part) in rest.iter().enumerate() {
            if part.is_empty() && i + 1 == rest.len() && i > 0 {
                drawn_meld = true;
            } else {
                melds.push(Meld::parse(part)?);
            }
        }

        if riichi && melds.iter().any(|m| !matches!(m, Meld::Ankan(_))) {
            return Err(ParseError::InvalidMeld);
        }

        let meld_count = SetCount::new(melds.len()).ok_or(ParseError::TooMany)?;
        let capacity = meld_count.concealed_capacity();
        let concealed = TileTotal::new(tiles.len()).ok_or(ParseError::TooMany)?;
        if concealed > capacity {
            return Err(ParseError::TooMany);
        }
        let drawn = if drawn_meld {
            if concealed != capacity {
                return Err(ParseError::InvalidMeld);
            }
            Some(Drawn::Meld)
        } else if concealed == capacity {
            tiles.last().copied().map(Drawn::Tile)
        } else {
            None
        };

        let mut counts = TileCounts::default();
        let mut reds = SuitMap::<TileCount>::default();
        for t in &tiles {
            counts = counts.with_one(t.kind()).ok_or(ParseError::TooMany)?;
            if let (true, TileKind::Number(suit, _)) = (t.is_red(), t.kind()) {
                reds[suit] = reds[suit]
                    .checked_add(TileCount::ONE)
                    .ok_or(ParseError::TooMany)?;
            }
        }
        melds
            .iter()
            .flat_map(|m| m.tiles())
            .try_fold(counts, |total, t| total.with_one(t.kind()))
            .ok_or(ParseError::TooMany)?;
        Ok(Hand {
            counts,
            reds,
            melds,
            meld_count,
            drawn,
            riichi,
        })
    }

    pub fn is_riichi(&self) -> bool {
        self.riichi
    }

    pub fn melds(&self) -> &[Meld] {
        &self.melds
    }

    pub(crate) fn counts(&self) -> &TileCounts {
        &self.counts
    }

    pub(crate) fn has_drawn(&self) -> bool {
        self.drawn.is_some()
    }

    pub(crate) fn awaits_tile(&self) -> bool {
        self.drawn.is_none()
            && Some(self.meld_count.concealed_capacity()) == self.counts.total().next()
    }

    pub(crate) fn drawn_from_meld(&self) -> bool {
        self.drawn == Some(Drawn::Meld)
    }

    pub(crate) fn drawn_tile(&self) -> Option<Tile> {
        match self.drawn {
            Some(Drawn::Tile(tile)) => Some(tile),
            _ => None,
        }
    }

    pub(crate) fn concealed_tiles(&self) -> Vec<Tile> {
        let mut tiles = Vec::new();
        let mut reds = self.reds;
        for (kind, n) in self.counts.iter() {
            tiles.extend((0..n.get()).map(|_| match kind {
                TileKind::Number(suit, Rank::FIVE) => {
                    match reds[suit].checked_sub(TileCount::ONE) {
                        Some(left) => {
                            reds[suit] = left;
                            Tile::red_five(suit)
                        }
                        None => Tile::plain(kind),
                    }
                }
                _ => Tile::plain(kind),
            }));
        }
        tiles
    }

    pub fn to_notation(&self) -> String {
        let mut tiles = self.concealed_tiles();
        let mut separate = None;
        if let Some(Drawn::Tile(drawn)) = self.drawn
            && tiles.last() != Some(&drawn)
            && let Some(pos) = tiles.iter().position(|t| *t == drawn)
        {
            separate = Some(tiles.remove(pos));
        }

        let mut out = String::new();
        let mut current = None;
        for t in &tiles {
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
        if self.riichi {
            out.push('*');
        }
        for m in &self.melds {
            out.push(',');
            out.push_str(&m.to_string());
        }
        if self.drawn == Some(Drawn::Meld) {
            out.push(',');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(s: &str) {
        assert_eq!(Hand::from_notation(s).unwrap().to_notation(), s, "{s}");
    }

    #[test]
    fn riichi_flag() {
        let h = Hand::from_notation("m123p456s789z1122*").unwrap();
        assert!(h.is_riichi());
        assert_eq!(h.to_notation(), "m123p456s789z1122*");
        assert!(
            !Hand::from_notation("m123p456s789z1122")
                .unwrap()
                .is_riichi()
        );
    }

    #[test]
    fn red_tiles_are_preserved() {
        roundtrip("m055");
        roundtrip("m123p0s789z1122");
        roundtrip("m1234p1234s1234z1m0");
    }

    #[test]
    fn drawn_tile_is_kept_apart() {
        roundtrip("m1234p1234s123z11m5");
    }

    #[test]
    fn awaits_tile_needs_one_tile_short_of_a_full_hand() {
        assert!(
            Hand::from_notation("m123p456s789z1122")
                .unwrap()
                .awaits_tile()
        );
        assert!(
            Hand::from_notation("m123p456z1122,s7-89")
                .unwrap()
                .awaits_tile()
        );
        assert!(
            !Hand::from_notation("m123p456s789z1122z2")
                .unwrap()
                .awaits_tile()
        );
        assert!(!Hand::from_notation("m123p456s789z1").unwrap().awaits_tile());
        assert!(
            !Hand::from_notation("m123p456z11222,s7-89,")
                .unwrap()
                .awaits_tile()
        );
    }

    #[test]
    fn invalid_hands() {
        assert_eq!(Hand::from_notation("z8"), Err(ParseError::InvalidTile));
        assert_eq!(Hand::from_notation("z0"), Err(ParseError::InvalidTile));
        assert_eq!(Hand::from_notation("m1a"), Err(ParseError::InvalidTile));
        assert_eq!(Hand::from_notation("123"), Err(ParseError::InvalidTile));
        assert_eq!(Hand::from_notation("m11111"), Err(ParseError::TooMany));
        assert_eq!(Hand::from_notation("m1111,m111+"), Err(ParseError::TooMany));
        assert_eq!(
            Hand::from_notation("m123p456s789z1122m12"),
            Err(ParseError::TooMany)
        );
    }

    #[test]
    fn invalid_melds() {
        for s in ["m123,m135-", "m123,z888=", "m123,,m555=", "m123,"] {
            assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
        }
    }

    #[test]
    fn riichi_requires_closed_hand() {
        for s in [
            "m123p456s78z11*,m555=",
            "m123p456s78z11*,m1-23",
            "m123p456s78z11*,m5555+",
            "m123p456s78z11*,m555=5",
        ] {
            assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
        }
        assert!(
            Hand::from_notation("m123p456s78z11*,m5555")
                .unwrap()
                .is_riichi()
        );
    }

    #[test]
    fn chi_normalization_survives_roundtrip() {
        let a = Hand::from_notation("m123,m1-32").unwrap();
        let b = Hand::from_notation(&a.to_notation()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_notation(), "m123,m1-23");
    }

    #[test]
    fn leftover_characters_are_rejected() {
        for s in ["m123x", "m123*x", "m123 ", "m123p"] {
            assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidTile), "{s}");
        }
        for s in ["m123,m555=x", "m123,m1-23x", "m123,m5555+x", "m123,m555=5x"] {
            assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
        }
    }
}
