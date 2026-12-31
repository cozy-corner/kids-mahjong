//! 手牌の型と、その表記の読み書き。

use crate::meld::{Ankan, Call, Chi, Daiminkan, Kakan, Kan, Meld, MeldCount, Pon, Relative};
use crate::rule::Kuikae;
use crate::tile::{
    HONOR_LETTER, Honor, KIND_COUNT, NumberTile, ParseError, Rank, Suit, Tile, TileCount, TileKind,
};
use std::ops::{Index, IndexMut};

const FULL_HAND: usize = 14;

/// 打牌の出どころ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscardFrom {
    /// 手の内から出す（手出し）。
    Hand,
    /// ツモ牌をそのまま出す（ツモ切り）。
    Drawn,
}

/// 打牌。切る牌と、手出しかツモ切りかを持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Discard {
    /// 切る牌。
    pub tile: Tile,
    /// 手出しかツモ切りか。
    pub from: DiscardFrom,
}

/// 打牌がリーチの宣言を伴うか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscardKind {
    /// 通常の打牌。
    Normal,
    /// リーチを宣言する打牌。
    Riichi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TileCounts([TileCount; KIND_COUNT]);

impl TileCounts {
    pub(crate) fn new() -> TileCounts {
        TileCounts([TileCount::ZERO; KIND_COUNT])
    }

    pub(crate) fn slot(kind: TileKind) -> usize {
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
pub(crate) struct RedCounts {
    man: TileCount,
    pin: TileCount,
    sou: TileCount,
}

impl RedCounts {
    pub(crate) fn new(man: TileCount, pin: TileCount, sou: TileCount) -> RedCounts {
        RedCounts { man, pin, sou }
    }

    fn add(&mut self, suit: Suit) -> Result<(), ParseError> {
        self[suit] = self[suit]
            .checked_add(TileCount::ONE)
            .ok_or(ParseError::TooMany)?;
        Ok(())
    }

    pub(crate) fn take(&mut self, suit: Suit) -> bool {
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

mod sealed {
    use super::{Drawn, Meld, MeldCount, RedCounts, TileCounts};

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Body {
        pub(super) counts: TileCounts,
        pub(super) reds: RedCounts,
        pub(super) melds: Vec<Meld>,
        pub(super) meld_count: MeldCount,
        pub(super) drawn: Option<Drawn>,
        pub(super) riichi: bool,
    }

    pub trait Sealed {
        fn body(&self) -> &Body;
    }
}

use sealed::{Body, Sealed};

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

impl Body {
    fn from_notation(s: &str) -> Result<Body, ParseError> {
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

        let mut hand = Body {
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

    fn drawn_tile(&self) -> Option<Tile> {
        match self.drawn {
            Some(Drawn::Tile(tile)) => Some(tile),
            _ => None,
        }
    }

    fn concealed_tiles(&self) -> Vec<Tile> {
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

    fn to_notation(&self) -> String {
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

impl Body {
    fn is_menqian(&self) -> bool {
        self.melds.iter().all(|m| matches!(m, Meld::Ankan(_)))
    }

    fn get_dapai(&self, forbidden: Vec<TileKind>) -> Vec<Discard> {
        let drawn_tile = self.drawn_tile();
        let mut tiles = self.concealed_tiles();
        if let Some(drawn) = drawn_tile
            && let Some(pos) = tiles.iter().position(|t| *t == drawn)
        {
            tiles.remove(pos);
        }
        tiles.dedup();
        let mut discards: Vec<Discard> = if self.riichi {
            Vec::new()
        } else {
            tiles
                .into_iter()
                .filter(|t| !forbidden.contains(&t.kind()))
                .map(|tile| Discard {
                    tile,
                    from: DiscardFrom::Hand,
                })
                .collect()
        };
        discards.extend(drawn_tile.map(|tile| Discard {
            tile,
            from: DiscardFrom::Drawn,
        }));
        discards
    }

    fn get_chi_mianzi(&self, tile: Tile, from: Relative, kuikae: Kuikae) -> Vec<Chi> {
        let Ok(called) = NumberTile::try_from(tile) else {
            return Vec::new();
        };
        let Some(after) = MeldCount::new(self.melds.len() + 1) else {
            return Vec::new();
        };
        if from != Relative::Prev || self.riichi {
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
            for x in self.number_variants(suit, a) {
                for y in self.number_variants(suit, b) {
                    if let Ok(chi) = Chi::new(called, [x, y]) {
                        chis.push(chi);
                    }
                }
            }
        }
        chis
    }

    fn get_peng_mianzi(&self, tile: Tile, from: Relative) -> Vec<Pon> {
        let kind = tile.kind();
        let count = self.counts[kind].get();
        if self.riichi || count < 2 {
            return Vec::new();
        }
        let plain = Tile::plain(kind);
        let pairs = match kind {
            TileKind::Number(suit, rank) if rank.get() == 5 => {
                let red = Tile::red_five(suit);
                let reds = self.reds[suit].get();
                let plains = count.saturating_sub(reds);
                let mut pairs = Vec::new();
                if reds >= 2 {
                    pairs.push([red, red]);
                }
                if reds >= 1 && plains >= 1 {
                    pairs.push([plain, red]);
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
            .filter_map(|own| Pon::new(own, tile, from).ok())
            .collect()
    }

    fn get_daiminkan_mianzi(&self, tile: Tile, from: Relative) -> Vec<Daiminkan> {
        let kind = tile.kind();
        if self.riichi || self.counts[kind].get() != 3 {
            return Vec::new();
        }
        let kan = <[Tile; 3]>::try_from(self.tiles_of(kind))
            .ok()
            .and_then(|own| Daiminkan::new(own, tile, from).ok());
        kan.into_iter().collect()
    }

    fn get_gang_mianzi(&self, drawn: Tile) -> Vec<Kan> {
        let mut kans = Vec::new();
        for kind in TileKind::all() {
            match self.counts[kind].get() {
                0 => {}
                4 => {
                    if !self.riichi || kind == drawn.kind() {
                        let kan = <[Tile; 4]>::try_from(self.tiles_of(kind))
                            .ok()
                            .and_then(|tiles| Ankan::new(tiles).ok());
                        kans.extend(kan.map(Kan::from));
                    }
                }
                _ if self.riichi => {}
                _ => {
                    let added = match kind {
                        TileKind::Number(suit, rank)
                            if rank.get() == 5 && self.reds[suit].get() > 0 =>
                        {
                            Tile::red_five(suit)
                        }
                        _ => Tile::plain(kind),
                    };
                    for meld in &self.melds {
                        if let Meld::Pon(pon) = meld
                            && pon.tiles()[0].kind() == kind
                            && let Ok(kan) = Kakan::new(*pon, added)
                        {
                            kans.push(Kan::from(kan));
                        }
                    }
                }
            }
        }
        kans
    }

    fn count_of(&self, suit: Suit, rank: u8) -> usize {
        Rank::new(rank).map_or(0, |rank| {
            usize::from(self.counts[TileKind::Number(suit, rank)].get())
        })
    }

    fn tiles_of(&self, kind: TileKind) -> Vec<Tile> {
        (0..self.counts[kind].get())
            .map(|i| match kind {
                TileKind::Number(suit, rank) if rank.get() == 5 && i < self.reds[suit].get() => {
                    Tile::red_five(suit)
                }
                _ => Tile::plain(kind),
            })
            .collect()
    }

    fn number_variants(&self, suit: Suit, rank: u8) -> Vec<NumberTile> {
        let Some(rank) = Rank::new(rank) else {
            return Vec::new();
        };
        let total = self.counts[TileKind::Number(suit, rank)].get();
        let reds = if rank.get() == 5 {
            self.reds[suit].get()
        } else {
            0
        };
        let mut tiles = Vec::new();
        if reds > 0 {
            tiles.extend(NumberTile::try_from(Tile::red_five(suit)).ok());
        }
        if total > reds {
            let plain = Tile::plain(TileKind::Number(suit, rank));
            tiles.extend(NumberTile::try_from(plain).ok());
        }
        tiles
    }

    fn deny(&self, kuikae: Kuikae) -> Vec<TileKind> {
        if kuikae == Kuikae::SujiAndGenbutsu {
            return Vec::new();
        }
        match self.melds.last() {
            Some(Meld::Pon(pon)) => vec![pon.tiles()[0].kind()],
            Some(Meld::Chi(chi)) => {
                let called = Tile::from(chi.called()).kind();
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
                            .map(|rank| TileKind::Number(chi.called().suit(), rank)),
                    );
                }
                forbidden
            }
            _ => Vec::new(),
        }
    }

    fn push_meld(&mut self, meld: Meld) {
        self.meld_count = MeldCount::new(self.melds.len() + 1).expect("副露は4つまで");
        self.melds.push(meld);
    }

    fn increase(&mut self, tile: Tile) {
        let kind = tile.kind();
        let count = self.counts[kind]
            .checked_add(TileCount::ONE)
            .expect("同じ牌は手の内に4枚まで");
        if let (true, TileKind::Number(suit, _)) = (tile.is_red(), kind) {
            self.reds.add(suit).expect("赤牌は手の内に4枚まで");
        }
        self.counts[kind] = count;
    }

    /// 手の内から1枚取り除く。手の内になければ、手牌を変えず false を返す。
    fn decrease(&mut self, tile: Tile) -> bool {
        let kind = tile.kind();
        let Some(rest) = self.counts[kind].checked_sub(TileCount::ONE) else {
            return false;
        };
        if let TileKind::Number(suit, rank) = kind {
            if tile.is_red() {
                if !self.reds.take(suit) {
                    return false;
                }
            } else if rank.get() == 5 && self.counts[kind] <= self.reds[suit] {
                return false;
            }
        }
        self.counts[kind] = rest;
        true
    }

    /// 全部を手の内から取り除く。1枚でも手の内になければ、手牌を変えず false を返す。
    fn decrease_all(&mut self, tiles: &[Tile]) -> bool {
        let saved = (self.counts, self.reds);
        for &tile in tiles {
            if !self.decrease(tile) {
                (self.counts, self.reds) = saved;
                return false;
            }
        }
        true
    }
}

impl Body {
    fn dapai(&mut self, discard: Discard, kind: DiscardKind) {
        assert!(self.decrease(discard.tile), "手の内にない牌");
        self.drawn = None;
        self.riichi |= kind == DiscardKind::Riichi;
    }

    fn fulou(&mut self, call: Call) {
        let drawn = match call {
            Call::Chi(chi) => {
                assert!(
                    self.decrease_all(&chi.own().map(Tile::from)),
                    "手の内にない牌"
                );
                Some(Drawn::Meld)
            }
            Call::Pon(pon) => {
                assert!(self.decrease_all(&pon.own()), "手の内にない牌");
                Some(Drawn::Meld)
            }
            Call::Daiminkan(kan) => {
                assert!(self.decrease_all(&kan.own()), "手の内にない牌");
                None
            }
        };
        self.push_meld(call.into());
        self.drawn = drawn;
    }

    fn gang(&mut self, kan: Kan) {
        match kan {
            Kan::Ankan(ankan) => {
                assert!(self.decrease_all(&ankan.tiles()), "手の内にない牌");
                self.push_meld(kan.into());
            }
            Kan::Kakan(kakan) => {
                let index = self
                    .melds
                    .iter()
                    .position(|m| *m == Meld::Pon(kakan.pon()))
                    .expect("元のポンがない");
                assert!(self.decrease(kakan.added()), "手の内にない牌");
                self.melds[index] = kan.into();
            }
        }
        self.drawn = None;
    }
}

/// ツモ待ちの手牌。牌を引く前で、ツモ牌も副露直後の牌もない。
/// 牌を引く（`zimo`）か、他家の打牌を副露する（`chi`・`pon`・`daiminkan`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingZimo(Body);

/// ツモ後の手牌。ツモ牌がある。打牌（`dapai`）か、カン（`gang`）をする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterZimo {
    body: Body,
    tile: Tile,
}

/// 副露直後の手牌。副露した牌がある。打牌（`dapai`）だけをする。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterFulou(Body);

/// 手牌。状態ごとの型のどれか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hand {
    /// ツモ待ち。
    WaitingZimo(WaitingZimo),
    /// ツモ後。
    AfterZimo(AfterZimo),
    /// 副露直後。
    AfterFulou(AfterFulou),
}

impl Hand {
    /// 表記から手牌を読む。副露は `,` 区切りで、手牌の末尾の `*` がリーチ。
    /// 牌が不正なら `ParseError::InvalidTile`。副露が不正なとき、またはリーチなのに暗槓以外の副露があるときは `ParseError::InvalidMeld`。
    /// 手の内の枚数が副露の数に対して多すぎるとき、または同じ牌が5枚以上のときは `ParseError::TooMany`。
    pub fn from_notation(s: &str) -> Result<Hand, ParseError> {
        let body = Body::from_notation(s)?;
        Ok(match body.drawn {
            None => Hand::WaitingZimo(WaitingZimo(body)),
            Some(Drawn::Tile(tile)) => Hand::AfterZimo(AfterZimo::new(body, tile)),
            Some(Drawn::Meld) => Hand::AfterFulou(AfterFulou(body)),
        })
    }
}

impl WaitingZimo {
    /// 配牌の13枚から、副露のないツモ待ちの手牌を作る。同じ牌が5枚以上なら panic する。
    pub fn new(tiles: [Tile; 13]) -> WaitingZimo {
        let mut body = Body {
            counts: TileCounts::new(),
            reds: RedCounts::default(),
            melds: Vec::new(),
            meld_count: MeldCount::ZERO,
            drawn: None,
            riichi: false,
        };
        for tile in tiles {
            body.increase(tile);
        }
        WaitingZimo(body)
    }

    /// 牌をツモる。同じ牌が手の内に4枚ある場合は panic する。
    pub fn zimo(mut self, tile: Tile) -> AfterZimo {
        self.0.increase(tile);
        AfterZimo::new(self.0, tile)
    }

    /// チー・ポン・大明槓で副露する。チー・ポンは副露直後（`AfterFulou`）、大明槓はツモ待ち（`WaitingZimo`）の手牌になる。
    /// 手の内にない牌を使う場合は panic する。
    pub fn fulou(mut self, call: Call) -> Hand {
        self.0.fulou(call);
        match call {
            Call::Daiminkan(_) => Hand::WaitingZimo(self),
            Call::Chi(_) | Call::Pon(_) => Hand::AfterFulou(AfterFulou(self.0)),
        }
    }

    /// 上家の打牌 `tile` をチーする候補。
    /// 赤5を使う候補と使わない候補は別に返す。`kuikae` で、チーの後に打てる牌がなくなる候補を除く。
    pub fn get_chi_mianzi(&self, tile: Tile, from: Relative, kuikae: Kuikae) -> Vec<Chi> {
        self.0.get_chi_mianzi(tile, from, kuikae)
    }

    /// 他家の打牌 `tile` をポンする候補。赤5を使う候補と使わない候補は別に返す。
    pub fn get_peng_mianzi(&self, tile: Tile, from: Relative) -> Vec<Pon> {
        self.0.get_peng_mianzi(tile, from)
    }

    /// 他家の打牌 `tile` を大明槓する候補。リーチ中は候補がない。
    pub fn get_daiminkan_mianzi(&self, tile: Tile, from: Relative) -> Vec<Daiminkan> {
        self.0.get_daiminkan_mianzi(tile, from)
    }
}

impl AfterZimo {
    fn new(mut body: Body, tile: Tile) -> AfterZimo {
        body.drawn = Some(Drawn::Tile(tile));
        AfterZimo { body, tile }
    }

    /// ツモ牌。
    pub fn zimo(&self) -> Tile {
        self.tile
    }

    /// 牌を打つ。`kind` が `DiscardKind::Riichi` ならリーチを宣言する。手の内にない牌なら panic する。
    /// リーチ後の打牌がツモ切りかどうかは、`get_dapai` が決める。
    pub fn dapai(mut self, discard: Discard, kind: DiscardKind) -> WaitingZimo {
        self.body.dapai(discard, kind);
        WaitingZimo(self.body)
    }

    /// 加槓・暗槓でカンする。元のポンがない加槓、または手の内にない牌を使う場合は panic する。
    pub fn gang(mut self, kan: Kan) -> WaitingZimo {
        self.body.gang(kan);
        WaitingZimo(self.body)
    }

    /// 打牌の候補を、手の内の牌の順に返し、ツモ切りを最後に置く。リーチ中の候補はツモ切りだけ。
    pub fn get_dapai(&self) -> Vec<Discard> {
        self.body.get_dapai(Vec::new())
    }

    /// ツモ牌のあとの加槓・暗槓の候補。リーチ中の暗槓は、ツモ牌と同じ牌の4枚だけ。
    pub fn get_gang_mianzi(&self) -> Vec<Kan> {
        self.body.get_gang_mianzi(self.tile)
    }
}

impl AfterFulou {
    /// 牌を打つ。`kind` が `DiscardKind::Riichi` ならリーチを宣言する。手の内にない牌なら panic する。
    pub fn dapai(mut self, discard: Discard, kind: DiscardKind) -> WaitingZimo {
        self.0.dapai(discard, kind);
        WaitingZimo(self.0)
    }

    /// 打牌の候補を、手の内の牌の順に返す。`kuikae` で許されない牌を除く。
    pub fn get_dapai(&self, kuikae: Kuikae) -> Vec<Discard> {
        self.0.get_dapai(self.0.deny(kuikae))
    }
}

/// 手牌の読み取り。状態は `WaitingZimo`・`AfterZimo`・`AfterFulou` の型で表し、状態を進める操作はその型にだけある。
pub trait HandBody: Sealed {
    /// リーチをかけているか。
    fn is_riichi(&self) -> bool {
        self.body().riichi
    }

    /// 副露の列を、表記の順に返す。
    fn melds(&self) -> Vec<Meld> {
        self.body().melds.clone()
    }

    /// 門前か。副露がないか、暗槓だけなら true。
    fn is_menqian(&self) -> bool {
        self.body().is_menqian()
    }

    /// ツモった牌。ツモ牌がない手牌と、副露直後の手牌は `None`。
    fn drawn_tile(&self) -> Option<Tile> {
        self.body().drawn_tile()
    }

    /// 副露していない牌。理牌順で、ツモ牌も含む。
    fn concealed_tiles(&self) -> Vec<Tile> {
        self.body().concealed_tiles()
    }

    /// 手牌を表記に書き出す。`from_notation` で読み直すと同じ手牌になる。
    fn to_notation(&self) -> String {
        self.body().to_notation()
    }
}

pub(crate) trait HandCounts: HandBody {
    fn meld_count(&self) -> MeldCount {
        self.body().meld_count
    }

    fn kind_counts(&self) -> &TileCounts {
        &self.body().counts
    }

    fn has_drawn(&self) -> bool {
        self.body().drawn.is_some()
    }

    fn awaits_tile(&self) -> bool {
        let body = self.body();
        body.drawn.is_none() && capacity(body.meld_count) == body.counts.total() + 1
    }

    fn drawn_from_meld(&self) -> bool {
        self.body().drawn == Some(Drawn::Meld)
    }
}

impl<T: HandBody> HandCounts for T {}

impl Sealed for WaitingZimo {
    fn body(&self) -> &Body {
        &self.0
    }
}

impl Sealed for AfterZimo {
    fn body(&self) -> &Body {
        &self.body
    }
}

impl Sealed for AfterFulou {
    fn body(&self) -> &Body {
        &self.0
    }
}

impl Sealed for Hand {
    fn body(&self) -> &Body {
        match self {
            Hand::WaitingZimo(hand) => hand.body(),
            Hand::AfterZimo(hand) => hand.body(),
            Hand::AfterFulou(hand) => hand.body(),
        }
    }
}

impl HandBody for WaitingZimo {}
impl HandBody for AfterZimo {}
impl HandBody for AfterFulou {}
impl HandBody for Hand {}

impl From<WaitingZimo> for Hand {
    fn from(hand: WaitingZimo) -> Hand {
        Hand::WaitingZimo(hand)
    }
}

impl From<AfterZimo> for Hand {
    fn from(hand: AfterZimo) -> Hand {
        Hand::AfterZimo(hand)
    }
}

impl From<AfterFulou> for Hand {
    fn from(hand: AfterFulou) -> Hand {
        Hand::AfterFulou(hand)
    }
}

/// 他のモジュールのテストが、表記から状態ごとの手牌を作るための関数。
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub(crate) fn waiting_zimo(s: &str) -> WaitingZimo {
        match Hand::from_notation(s).unwrap() {
            Hand::WaitingZimo(hand) => hand,
            _ => panic!("ツモ待ちではない: {s}"),
        }
    }

    pub(crate) fn after_zimo(s: &str) -> AfterZimo {
        match Hand::from_notation(s).unwrap() {
            Hand::AfterZimo(hand) => hand,
            _ => panic!("ツモ後ではない: {s}"),
        }
    }

    pub(crate) fn after_fulou(s: &str) -> AfterFulou {
        match Hand::from_notation(s).unwrap() {
            Hand::AfterFulou(hand) => hand,
            _ => panic!("副露直後ではない: {s}"),
        }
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

    /// 状態ごとの型の操作を、`Hand` 1つに対する操作として書くための、テスト用の窓口。
    /// 状態に合わない操作は panic し、候補は `None` にする。
    trait StateOps {
        fn zimo(&mut self, tile: Tile);
        fn dapai(&mut self, discard: Discard, kind: DiscardKind);
        fn fulou(&mut self, call: Call);
        fn gang(&mut self, kan: Kan);
        fn get_dapai(&self, kuikae: Kuikae) -> Option<Vec<Discard>>;
        fn get_chi_mianzi(&self, tile: Tile, from: Relative, kuikae: Kuikae) -> Option<Vec<Chi>>;
        fn get_peng_mianzi(&self, tile: Tile, from: Relative) -> Option<Vec<Pon>>;
        fn get_daiminkan_mianzi(&self, tile: Tile, from: Relative) -> Option<Vec<Daiminkan>>;
        fn get_gang_mianzi(&self) -> Option<Vec<Kan>>;
    }

    impl StateOps for Hand {
        fn zimo(&mut self, tile: Tile) {
            let Hand::WaitingZimo(hand) = self.clone() else {
                panic!("ツモ待ちではない");
            };
            *self = hand.zimo(tile).into();
        }

        fn dapai(&mut self, discard: Discard, kind: DiscardKind) {
            *self = match self.clone() {
                Hand::AfterZimo(hand) => hand.dapai(discard, kind).into(),
                Hand::AfterFulou(hand) => hand.dapai(discard, kind).into(),
                Hand::WaitingZimo(_) => panic!("打牌待ちではない"),
            };
        }

        fn fulou(&mut self, call: Call) {
            let Hand::WaitingZimo(hand) = self.clone() else {
                panic!("ツモ待ちではない");
            };
            *self = hand.fulou(call);
        }

        fn gang(&mut self, kan: Kan) {
            let Hand::AfterZimo(hand) = self.clone() else {
                panic!("ツモ後ではない");
            };
            *self = hand.gang(kan).into();
        }

        fn get_dapai(&self, kuikae: Kuikae) -> Option<Vec<Discard>> {
            match self {
                Hand::AfterZimo(hand) => Some(hand.get_dapai()),
                Hand::AfterFulou(hand) => Some(hand.get_dapai(kuikae)),
                Hand::WaitingZimo(_) => None,
            }
        }

        fn get_chi_mianzi(&self, tile: Tile, from: Relative, kuikae: Kuikae) -> Option<Vec<Chi>> {
            match self {
                Hand::WaitingZimo(hand) => Some(hand.get_chi_mianzi(tile, from, kuikae)),
                _ => None,
            }
        }

        fn get_peng_mianzi(&self, tile: Tile, from: Relative) -> Option<Vec<Pon>> {
            match self {
                Hand::WaitingZimo(hand) => Some(hand.get_peng_mianzi(tile, from)),
                _ => None,
            }
        }

        fn get_daiminkan_mianzi(&self, tile: Tile, from: Relative) -> Option<Vec<Daiminkan>> {
            match self {
                Hand::WaitingZimo(hand) => Some(hand.get_daiminkan_mianzi(tile, from)),
                _ => None,
            }
        }

        fn get_gang_mianzi(&self) -> Option<Vec<Kan>> {
            match self {
                Hand::AfterZimo(hand) => Some(hand.get_gang_mianzi()),
                _ => None,
            }
        }
    }

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn meld(s: &str) -> Meld {
        Meld::parse(s).unwrap()
    }

    fn call(s: &str) -> Call {
        match meld(s) {
            Meld::Chi(m) => Call::Chi(m),
            Meld::Pon(m) => Call::Pon(m),
            Meld::Daiminkan(m) => Call::Daiminkan(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn kan(s: &str) -> Kan {
        match meld(s) {
            Meld::Kakan(m) => Kan::Kakan(m),
            Meld::Ankan(m) => Kan::Ankan(m),
            m => panic!("カンではない: {m}"),
        }
    }

    fn discard(s: &str) -> Discard {
        Discard {
            tile: tile(s),
            from: DiscardFrom::Hand,
        }
    }

    fn tsumogiri(s: &str) -> Discard {
        Discard {
            tile: tile(s),
            from: DiscardFrom::Drawn,
        }
    }

    fn after(start: &str, op: impl FnOnce(&mut Hand)) -> Hand {
        let mut h = hand(start);
        op(&mut h);
        h
    }

    fn panics(start: &str, op: impl FnOnce(&mut Hand)) -> bool {
        let mut h = hand(start);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(&mut h))).is_err()
    }

    fn shown<T: ToString>(list: Option<Vec<T>>) -> Option<Vec<String>> {
        list.map(|v| v.iter().map(T::to_string).collect())
    }

    fn canon(list: &[&str]) -> Option<Vec<String>> {
        Some(list.iter().map(|s| meld(s).to_string()).collect())
    }

    fn dapai_list(h: &Hand, kuikae: Kuikae) -> Option<Vec<String>> {
        h.get_dapai(kuikae).map(|list| {
            list.iter()
                .map(|d| match d.from {
                    DiscardFrom::Hand => d.tile.to_string(),
                    DiscardFrom::Drawn => format!("{}_", d.tile),
                })
                .collect()
        })
    }

    fn strs(list: &[&str]) -> Option<Vec<String>> {
        Some(list.iter().map(|s| s.to_string()).collect())
    }

    fn chi(start: &str, called: &str, kuikae: Kuikae) -> Option<Vec<String>> {
        shown(hand(start).get_chi_mianzi(tile(called), Relative::Prev, kuikae))
    }

    /// 萬子・筒子・索子・字牌・赤牌をツモれること
    #[test]
    fn zimo_draws_every_kind_of_tile() {
        for (drawn, expected) in [
            ("m1", "m123p456s789z4567m1"),
            ("p1", "m123p456s789z4567p1"),
            ("s1", "m123p456s789z4567s1"),
            ("z1", "m123p456s789z4567z1"),
            ("m0", "m123p456s789z4567m0"),
        ] {
            let h = after("m123p456s789z4567", |h| h.zimo(tile(drawn)));
            assert_eq!(h, hand(expected), "{drawn}");
            assert_eq!(h.to_notation(), expected, "{drawn}");
        }
    }

    /// 手の内に4枚ある牌はツモれないこと
    #[test]
    fn zimo_rejects_the_fifth_tile() {
        for (s, drawn) in [("m123p456s789z1111", "z1"), ("m455556s789z1111", "m0")] {
            assert!(panics(s, |h| h.zimo(tile(drawn))), "{s}");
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
            let h = after(start, |h| h.dapai(discard(out), DiscardKind::Normal));
            assert_eq!(h, hand(expected), "{out}");
        }
    }

    /// リーチできること
    #[test]
    fn dapai_declares_riichi() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(discard("z7"), DiscardKind::Riichi)
        });
        assert!(h.is_riichi());
        assert_eq!(h, hand("m123p456s789z3456*"));
    }

    /// リーチ後にもツモ切り以外の打牌ができること(チェックしない)
    #[test]
    fn dapai_after_riichi_may_discard_from_hand() {
        let h = after("m123p456s789z11223*", |h| {
            h.dapai(discard("z1"), DiscardKind::Normal)
        });
        assert_eq!(h, hand("m123p456s789z1223*"));
    }

    /// ツモ切りで打牌できること
    #[test]
    fn dapai_discards_the_drawn_tile() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(tsumogiri("z7"), DiscardKind::Normal)
        });
        assert_eq!(h, hand("m123p456s789z3456"));
    }

    /// 手牌にない牌は打牌できないこと
    #[test]
    fn dapai_rejects_tiles_not_in_hand() {
        for (start, out) in [
            ("m123p456s789z34567", "z1"),
            ("m123p456s789z34567", "p0"),
            ("m123p406s789z34567", "p5"),
        ] {
            assert!(
                panics(start, |h| h.dapai(discard(out), DiscardKind::Normal)),
                "{start} {out}"
            );
        }
    }

    /// 暗槓だけの手牌でリーチできること
    #[test]
    fn riichi_is_allowed_with_ankan() {
        let h = after("m123p456s789z11,z7777", |h| {
            h.dapai(discard("z1"), DiscardKind::Riichi)
        });
        assert!(h.is_riichi());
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
            let h = after(start, |h| h.fulou(call(called)));
            assert_eq!(h, hand(expected), "{called}");
            assert_eq!(h.to_notation(), expected, "{called}");
        }
    }

    /// 手牌にない牌を使って副露できないこと
    #[test]
    fn fulou_rejects_tiles_not_in_hand() {
        for (start, called) in [
            ("m123p456s789z2,z111=", "z333="),
            ("m123p40s789z22,z111=", "p456-"),
            ("m123p45s789z22,z111=", "p406-"),
            ("m123p05s789z12345", "p550="),
        ] {
            assert!(panics(start, |h| h.fulou(call(called))), "{start} {called}");
        }
    }

    /// 取った牌を除く2枚を、ポンで手牌から取り除く
    #[test]
    fn pon_takes_the_tiles_besides_the_called_one() {
        let h = after("m123p055s789z1234", |h| h.fulou(call("p505=")));
        assert_eq!(h, hand("m123p5s789z1234,p505=,"));
        let h = after("m123p055s789z1234", |h| h.fulou(call("p550=")));
        assert_eq!(h, hand("m123p0s789z1234,p550=,"));
        let h = after("m123p05s789z12345", |h| h.fulou(call("p505=")));
        assert_eq!(h, hand("m123s789z12345,p505=,"));
    }

    /// 萬子・筒子・索子・字牌・赤牌で暗槓・加槓できること
    #[test]
    fn gang_makes_ankan_and_kakan_of_every_kind() {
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
            let h = after(start, |h| h.gang(kan(notation)));
            assert_eq!(h, hand(expected), "{notation}");
        }
    }

    /// リーチ後にも暗槓できること(チェックしない)
    #[test]
    fn ankan_is_allowed_in_riichi() {
        let h = after("m1111p456s789z4567*", |h| h.gang(kan("m1111")));
        assert_eq!(h, hand("p456s789z4567*,m1111"));
        assert!(h.is_riichi());
    }

    /// 手牌に4枚ない牌で暗槓できないこと
    #[test]
    fn ankan_needs_four_tiles() {
        assert!(panics("m1112p456s789z4567", |h| h.gang(kan("m1111"))));
    }

    /// 手牌にない牌で加槓できないこと
    #[test]
    fn kakan_needs_the_added_tile() {
        for (start, notation) in [
            ("m13p456s789z567,m222=", "m222=2"),
            ("m10p456s789z567,m555=", "m555=5"),
            ("m15p456s789z567,m555=", "m555=0"),
        ] {
            assert!(
                panics(start, |h| h.gang(kan(notation))),
                "{start} {notation}"
            );
        }
    }

    /// 明刻がない牌で加槓できないこと
    #[test]
    fn kakan_needs_a_pon() {
        assert!(panics("m12p456s789z567,m222=", |h| h.gang(kan("m111=1"))));
    }

    /// 副露がない場合、メンゼンと判定すること / 副露がある場合、メンゼンと判定しないこと / 暗カンを副露と判定しないこと
    #[test]
    fn menqian_ignores_only_ankan() {
        assert!(hand("m123p0s789z4567").is_menqian());
        assert!(!hand("p0s789z4567,m123-").is_menqian());
        assert!(hand("m123p0s789,z1111").is_menqian());
    }

    /// ツモ直後は任意の手牌を打牌できること(メンゼン手) / ツモ直後は任意の手牌を打牌できること(副露手)
    #[test]
    fn get_dapai_after_a_draw_lists_every_tile() {
        assert_eq!(
            dapai_list(&hand("m123p406s789z11123"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p6", "s7", "s8", "s9", "z1", "z2", "z3_"
            ])
        );
        assert_eq!(
            dapai_list(&hand("m123p406s789z12,z111+"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p6", "s7", "s8", "s9", "z1", "z2_"
            ])
        );
    }

    /// リーチ後はツモ切りしかできないこと
    #[test]
    fn get_dapai_in_riichi_is_tsumogiri_only() {
        assert_eq!(
            dapai_list(&hand("m123p456s789z1234m1*"), Kuikae::Forbidden),
            strs(&["m1_"])
        );
    }

    /// 赤牌を単独の牌として区別すること
    #[test]
    fn get_dapai_tells_the_red_tile_apart() {
        assert_eq!(
            dapai_list(&hand("m123p405s789z11123"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p5", "s7", "s8", "s9", "z1", "z2", "z3_"
            ])
        );
        assert_eq!(
            dapai_list(&hand("m123p45s789z11123p0"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p5", "s7", "s8", "s9", "z1", "z2", "z3", "p0_"
            ])
        );
    }

    /// 手出しとツモ切りを区別すること
    #[test]
    fn get_dapai_tells_tsumogiri_from_the_hand() {
        assert_eq!(
            dapai_list(&hand("m123p45s789z11123p5"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p5", "s7", "s8", "s9", "z1", "z2", "z3", "p5_"
            ])
        );
        assert_eq!(
            dapai_list(&hand("m123p405s789z1112p0"), Kuikae::Forbidden),
            strs(&[
                "m1", "m2", "m3", "p4", "p0", "p5", "s7", "s8", "s9", "z1", "z2", "p0_"
            ])
        );
    }

    /// 赤5と普通の5が手牌にあるとき、打牌の候補に両方が1つずつ出る
    #[test]
    fn get_dapai_lists_red_and_plain_five_once_each() {
        let mut h = hand("m055");
        h.zimo(tile("m5"));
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
                dapai_list(&hand(s), Kuikae::Forbidden),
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
            assert_eq!(dapai_list(&hand(s), Kuikae::Forbidden), strs(&[]), "{s}");
        }
    }

    /// 喰い替えを許すこともできること
    #[test]
    fn get_dapai_may_allow_kuikae() {
        assert_eq!(
            dapai_list(&hand("m145p406s789z23,m1-23,"), Kuikae::SujiAndGenbutsu),
            strs(&[
                "m1", "m4", "m5", "p4", "p0", "p6", "s7", "s8", "s9", "z2", "z3"
            ])
        );
        assert_eq!(
            dapai_list(&hand("m145p406s789z23,m1-23,"), Kuikae::Suji),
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
                shown(hand("m123p456s789z1234").get_chi_mianzi(
                    tile("m1"),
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
        shown(hand(start).get_peng_mianzi(tile(called), from))
    }

    /// ポンできるメンツがない場合 / 下家からポンできること / 対面からポンできること / 上家からポンできること
    #[test]
    fn get_peng_mianzi_pons_from_any_seat() {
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
    fn get_peng_mianzi_pons_the_red_tile() {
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
    fn get_peng_mianzi_also_offers_pons_without_the_red() {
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
    fn get_peng_mianzi_is_empty_in_riichi() {
        assert_eq!(peng("m112p456s789z1234*", "m1", Relative::Next), strs(&[]));
    }

    fn daiminkan(start: &str, called: &str, from: Relative) -> Option<Vec<String>> {
        shown(hand(start).get_daiminkan_mianzi(tile(called), from))
    }

    fn own_gang(start: &str) -> Option<Vec<String>> {
        shown(
            hand(start)
                .get_gang_mianzi()
                .map(|kans| kans.into_iter().map(Meld::from).collect::<Vec<_>>()),
        )
    }

    /// 大明槓できるメンツがない場合 / 下家・対面・上家から大明槓できること / リーチ後は大明槓できないこと
    #[test]
    fn get_gang_mianzi_calls_a_daiminkan() {
        assert_eq!(
            daiminkan("m123p456s789z1122", "z1", Relative::Next),
            strs(&[])
        );
        assert_eq!(
            daiminkan("m111p456s789z1234", "m1", Relative::Next),
            canon(&["m1111+"])
        );
        assert_eq!(
            daiminkan("m123p444s789z1234", "p4", Relative::Across),
            canon(&["p4444="])
        );
        assert_eq!(
            daiminkan("m123p456s777z1234", "s7", Relative::Prev),
            canon(&["s7777-"])
        );
        assert_eq!(
            daiminkan("m111p456s789z1234*", "m1", Relative::Next),
            strs(&[])
        );
    }

    /// 赤牌で大明槓できること / 赤牌入りの大明槓ができること
    #[test]
    fn get_gang_mianzi_calls_a_daiminkan_with_red_tiles() {
        assert_eq!(
            daiminkan("m123p555s789z1234", "p0", Relative::Next),
            canon(&["p5550+"])
        );
        for (s, expected) in [
            ("m123p055s789z1234", "p5505+"),
            ("m123p005s789z1234", "p5005+"),
            ("m123p000s789z1234", "p0005+"),
        ] {
            assert_eq!(
                daiminkan(s, "p5", Relative::Next),
                canon(&[expected]),
                "{s}"
            );
        }
    }

    /// 暗槓できるメンツがない場合 / 萬子・筒子・索子・字牌で暗槓できること / 暗槓できるメンツが複数の場合
    #[test]
    fn get_gang_mianzi_makes_an_ankan() {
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
    fn get_gang_mianzi_makes_an_ankan_with_red_tiles() {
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
    fn get_gang_mianzi_in_riichi_keeps_the_waits() {
        assert_eq!(own_gang("m111p456s789z1122m1*"), canon(&["m1111"]));
        assert_eq!(own_gang("m111123p456s78z11m4*"), strs(&[]));
    }

    /// 加槓できるメンツがない場合 / 萬子・筒子・索子・字牌・赤牌・赤牌入りで加槓できること
    #[test]
    fn get_gang_mianzi_makes_a_kakan() {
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
    fn get_gang_mianzi_lists_several_kans() {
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
        let mut h = hand("m23p456s789z34567");
        let chi = h.get_chi_mianzi(tile("m1"), Relative::Prev, Kuikae::Forbidden);
        h.fulou(chi.unwrap()[0].into());
        assert_eq!(h, hand("p456s789z34567,m1-23,"));

        let mut h = hand("m1111p456s789z4567");
        let kan = h.get_gang_mianzi().unwrap()[0];
        h.gang(kan);
        assert_eq!(h, hand("p456s789z4567,m1111"));
    }

    #[test]
    fn from_notation_tells_the_state() {
        assert!(matches!(hand("m123p456s789z1122"), Hand::WaitingZimo(_)));
        assert!(matches!(hand("m123p456s789z1122z2"), Hand::AfterZimo(_)));
        assert!(matches!(hand("m123p456z11222,s7-89,"), Hand::AfterFulou(_)));
        assert_eq!(
            testing::after_zimo("m123p456s789z1122z2").zimo(),
            tile("z2")
        );
    }

    #[test]
    fn operations_move_the_hand_between_states() {
        let after_zimo = testing::waiting_zimo("m123p456s789z1122").zimo(tile("z3"));
        assert_eq!(after_zimo.to_notation(), "m123p456s789z11223");
        let waiting_zimo = after_zimo.dapai(tsumogiri("z3"), DiscardKind::Normal);
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z1122");

        let Hand::AfterFulou(after_fulou) =
            testing::waiting_zimo("m123p456s789z1122").fulou(call("z111="))
        else {
            panic!()
        };
        assert_eq!(after_fulou.to_notation(), "m123p456s789z22,z111=,");
        let waiting_zimo = after_fulou.dapai(discard("z2"), DiscardKind::Normal);
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z2,z111=");

        let Hand::WaitingZimo(waiting_zimo) =
            testing::waiting_zimo("m123p456s789z111").fulou(call("z1111="))
        else {
            panic!()
        };
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789,z1111=");

        let waiting_zimo =
            testing::after_fulou("m123p456z11222,s7-89,").dapai(discard("z2"), DiscardKind::Normal);
        assert_eq!(waiting_zimo.to_notation(), "m123p456z1122,s7-89");

        let after_zimo = testing::after_zimo("m123p456s789z1111z2");
        let waiting_zimo = after_zimo.gang(kan("z1111"));
        assert_eq!(waiting_zimo.to_notation(), "m123p456s789z2,z1111");
    }

    /// 5枚目の牌を含む配牌で例外が発生すること
    #[test]
    #[should_panic(expected = "同じ牌は手の内に4枚まで")]
    fn a_deal_with_a_fifth_tile_panics() {
        let tiles = [
            "m1", "m1", "m1", "m1", "m1", "p1", "p2", "p3", "s1", "s2", "s3", "z1", "z1",
        ];
        WaitingZimo::new(tiles.map(tile));
    }

    /// 副露なしの場合にインスタンスが生成できること
    #[test]
    fn a_hand_is_read_in_any_order() {
        assert_eq!(hand("z7654s987p654m321").to_notation(), "m123p456s789z4567");
    }

    /// ツモ牌を再現してインスタンスを生成すること(副露あり)
    #[test]
    fn the_drawn_tile_is_kept_beside_a_meld() {
        roundtrip("m12p345s678z23m3,z111=");
    }

    /// 副露面子を正規化してインスタンスを生成すること(チー)
    #[test]
    fn a_chi_in_a_hand_is_normalized() {
        for (given, want) in [("m403-", "m3-40"), ("m304-", "m34-0"), ("m345-", "m345-")] {
            let h = hand(&format!("m123p456s789z2,{given}"));
            assert_eq!(h.to_notation(), format!("m123p456s789z2,{want}"));
        }
    }

    /// 副露面子を正規化してインスタンスを生成すること(カン)
    #[test]
    fn a_kan_in_a_hand_is_normalized() {
        for (given, want) in [
            ("s0555=", "s5505="),
            ("s0050=", "s5000="),
            ("s0505", "s5500"),
        ] {
            let h = hand(&format!("m123p456s789z2,{given}"));
            assert_eq!(h.to_notation(), format!("m123p456s789z2,{want}"));
        }
    }

    /// リーチ後にも副露できること(チェックしない)
    #[test]
    fn fulou_after_riichi_is_not_checked() {
        let h = after("m123p456s789z4567*", |h| h.fulou(call("m1-23")));
        assert_eq!(h.to_notation(), "m1p456s789z4567*,m1-23,");
    }
}
