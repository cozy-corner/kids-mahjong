//! 手牌の型と、その表記の読み書き。

use crate::meld::{Meld, MeldCount};
use crate::tile::{
    HONOR_LETTER, Honor, KIND_COUNT, ParseError, Rank, Suit, Tile, TileCount, TileKind,
};
use std::ops::{Index, IndexMut};

const FULL_HAND: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TileCounts([TileCount; KIND_COUNT]);

impl TileCounts {
    pub(crate) fn new() -> TileCounts {
        TileCounts([TileCount::ZERO; KIND_COUNT])
    }

    fn slot(kind: TileKind) -> usize {
        let suit_start = |suit: Suit| match suit {
            Suit::Man => 0,
            Suit::Pin => Rank::ALL.len(),
            Suit::Sou => Rank::ALL.len() * 2,
        };
        match kind {
            TileKind::Number(suit, rank) => suit_start(suit) + usize::from(rank.get()) - 1,
            TileKind::Honor(honor) => {
                Rank::ALL.len() * Suit::ALL.len()
                    + match honor {
                        Honor::East => 0,
                        Honor::South => 1,
                        Honor::West => 2,
                        Honor::North => 3,
                        Honor::White => 4,
                        Honor::Green => 5,
                        Honor::Red => 6,
                    }
            }
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (TileKind, TileCount)> + '_ {
        TileKind::all().map(|kind| (kind, self[kind]))
    }

    pub(crate) fn total(&self) -> usize {
        self.0.iter().map(|n| usize::from(n.get())).sum()
    }

    pub(crate) fn suit_counts(&self, suit: Suit) -> [u8; 9] {
        Rank::ALL.map(|rank| self[TileKind::Number(suit, rank)].get())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct RedCounts {
    man: TileCount,
    pin: TileCount,
    sou: TileCount,
}

impl RedCounts {
    fn add(&mut self, suit: Suit) -> Result<(), ParseError> {
        self[suit] = self[suit]
            .checked_add(TileCount::ONE)
            .ok_or(ParseError::TooMany)?;
        Ok(())
    }

    fn take(&mut self, suit: Suit) -> bool {
        match self[suit].checked_sub(TileCount::ONE) {
            Some(rest) => {
                self[suit] = rest;
                true
            }
            None => false,
        }
    }
}

impl Index<Suit> for RedCounts {
    type Output = TileCount;

    fn index(&self, suit: Suit) -> &TileCount {
        match suit {
            Suit::Man => &self.man,
            Suit::Pin => &self.pin,
            Suit::Sou => &self.sou,
        }
    }
}

impl IndexMut<Suit> for RedCounts {
    fn index_mut(&mut self, suit: Suit) -> &mut TileCount {
        match suit {
            Suit::Man => &mut self.man,
            Suit::Pin => &mut self.pin,
            Suit::Sou => &mut self.sou,
        }
    }
}

impl Index<TileKind> for TileCounts {
    type Output = TileCount;

    fn index(&self, kind: TileKind) -> &TileCount {
        &self.0[TileCounts::slot(kind)]
    }
}

impl IndexMut<TileKind> for TileCounts {
    fn index_mut(&mut self, kind: TileKind) -> &mut TileCount {
        &mut self.0[TileCounts::slot(kind)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Drawn {
    Tile(Tile),
    Meld,
}

/// 手牌。手の内の牌・副露・ツモ牌・リーチの有無を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hand {
    counts: TileCounts,
    reds: RedCounts,
    melds: Vec<Meld>,
    meld_count: MeldCount,
    drawn: Option<Drawn>,
    riichi: bool,
}

fn capacity(melds: MeldCount) -> usize {
    FULL_HAND - usize::from(melds.get()) * 3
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
    /// 表記から手牌を読む。副露は `,` 区切りで、手牌の末尾の `*` がリーチ。
    /// 牌が不正なら `ParseError::InvalidTile`。副露が不正なとき、またはリーチなのに暗槓以外の副露があるときは `ParseError::InvalidMeld`。
    /// 手の内の枚数が副露の数に対して多すぎるとき、または同じ牌が5枚以上のときは `ParseError::TooMany`。
    pub fn from_notation(s: &str) -> Result<Hand, ParseError> {
        let mut parts = s.split(',');
        let concealed = parts.next().unwrap_or_default();
        let (concealed, riichi) = match concealed.strip_suffix('*') {
            Some(rest) => (rest, true),
            None => (concealed, false),
        };
        let tiles = parse_tiles(concealed)?;

        let mut melds = Vec::new();
        let mut drawn_meld = false;
        let rest: Vec<&str> = parts.collect();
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

        let meld_count = MeldCount::new(melds.len()).ok_or(ParseError::TooMany)?;
        let capacity = capacity(meld_count);
        if tiles.len() > capacity {
            return Err(ParseError::TooMany);
        }
        let drawn = if drawn_meld {
            if tiles.len() != capacity {
                return Err(ParseError::InvalidMeld);
            }
            Some(Drawn::Meld)
        } else if tiles.len() == capacity {
            tiles.last().copied().map(Drawn::Tile)
        } else {
            None
        };

        let mut hand = Hand {
            counts: TileCounts::new(),
            reds: RedCounts::default(),
            melds,
            meld_count,
            drawn,
            riichi,
        };
        for t in &tiles {
            hand.counts[t.kind()] = hand.counts[t.kind()]
                .checked_add(TileCount::ONE)
                .ok_or(ParseError::TooMany)?;
            if let (true, TileKind::Number(suit, _)) = (t.is_red(), t.kind()) {
                hand.reds.add(suit)?;
            }
        }
        let mut total = hand.counts;
        for m in &hand.melds {
            for t in m.tiles() {
                total[t.kind()] = total[t.kind()]
                    .checked_add(TileCount::ONE)
                    .ok_or(ParseError::TooMany)?;
            }
        }
        Ok(hand)
    }

    /// リーチをかけているか。
    pub fn is_riichi(&self) -> bool {
        self.riichi
    }

    /// 副露の列を、表記の順に返す。
    pub fn melds(&self) -> &[Meld] {
        &self.melds
    }

    pub(crate) fn meld_count(&self) -> MeldCount {
        self.meld_count
    }

    pub(crate) fn kind_counts(&self) -> &TileCounts {
        &self.counts
    }

    pub(crate) fn has_drawn(&self) -> bool {
        self.drawn.is_some()
    }

    pub(crate) fn awaits_tile(&self) -> bool {
        let concealed = self.counts.total();
        self.drawn.is_none() && capacity(self.meld_count) == concealed + 1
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
                TileKind::Number(suit, rank) if rank.get() == 5 && reds.take(suit) => {
                    Tile::red_five(suit)
                }
                _ => Tile::plain(kind),
            }));
        }
        tiles
    }

    /// 手牌を表記に書き出す。`from_notation` で読み直すと同じ手牌になる。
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

    #[test]
    fn tile_counts_hold_each_kind_separately() {
        let mut counts = TileCounts::new();
        for (i, kind) in TileKind::all().enumerate() {
            counts[kind] = TileCount::new(u8::try_from(i % 5).unwrap()).unwrap();
        }
        for (i, (kind, n)) in counts.iter().enumerate() {
            assert_eq!(n.get(), u8::try_from(i % 5).unwrap());
            assert_eq!(counts[kind], n);
        }
        assert_eq!(
            counts.total(),
            (0..KIND_COUNT).map(|i| i % 5).sum::<usize>()
        );
        let first_sou = TileKind::Number(Suit::Sou, Rank::ALL[0]);
        assert_eq!(counts.suit_counts(Suit::Sou)[0], counts[first_sou].get());
    }

    #[test]
    fn red_counts_are_kept_per_suit() {
        let mut reds = RedCounts::default();
        assert!(!reds.take(Suit::Man));
        assert_eq!(reds.add(Suit::Pin), Ok(()));
        assert_eq!(reds[Suit::Pin], TileCount::ONE);
        assert_eq!(reds[Suit::Man], TileCount::ZERO);
        assert!(reds.take(Suit::Pin));
        assert!(!reds.take(Suit::Pin));
        for _ in 0..4 {
            assert_eq!(reds.add(Suit::Sou), Ok(()));
        }
        assert_eq!(reds.add(Suit::Sou), Err(ParseError::TooMany));
    }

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
