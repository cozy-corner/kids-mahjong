//! 手牌の型と、その表記の読み書き。

use crate::meld::{Ankan, Chi, Daiminkan, Kakan, Meld, MeldCount, Pon, Relative};
use crate::rule::Kuikae;
use crate::tile::{
    HONOR_LETTER, Honor, KIND_COUNT, NumberTile, ParseError, Rank, Suit, Tile, TileCount, TileKind,
};
use std::fmt;
use std::ops::{Index, IndexMut};

const FULL_HAND: usize = 14;

/// 打牌の出どころ。電脳麻将の打牌候補の `p`（手出し）と `p_`（ツモ切り）に対応する。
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

/// 打牌がリーチの宣言を伴うか。電脳麻将の打牌の末尾の `*` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscardKind {
    /// 通常の打牌。
    Normal,
    /// リーチを宣言する打牌。
    Riichi,
}

/// 手牌の操作を適用できないときの誤り。誤りのとき、手牌は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandError {
    /// ツモ牌か副露直後の牌があるのに、ツモ・副露しようとした。
    AlreadyDrawn,
    /// ツモ牌がないのに、打牌・カンしようとした。
    NotDrawn,
    /// 副露の直後に、カンしようとした。
    DrawnByMeld,
    /// 同じ牌の5枚目をツモ・副露しようとした。
    FifthTile,
    /// 手の内にない牌を使おうとした。
    TileNotInHand,
    /// ツモ切りとして渡した牌が、ツモ牌と違う。
    NotTsumogiri,
    /// 副露として渡した面子が、加槓か暗槓だった。
    NotACall,
    /// カンとして渡した面子が、加槓か暗槓でなかった。
    NotAKan,
    /// 加槓の元になるポンが、副露の中にない。
    NoPonToExtend,
    /// 副露が5つになる。
    TooManyMelds,
    /// リーチ中の副露、リーチ済みの手牌のリーチ、または門前でない手牌のリーチ。
    RiichiNotAllowed,
}

impl fmt::Display for HandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            HandError::AlreadyDrawn => "a tile is already drawn",
            HandError::NotDrawn => "no tile is drawn",
            HandError::DrawnByMeld => "the drawn tile comes from a meld",
            HandError::FifthTile => "fifth tile of a kind",
            HandError::TileNotInHand => "tile is not in the hand",
            HandError::NotTsumogiri => "the discarded tile is not the drawn tile",
            HandError::NotACall => "not a called meld",
            HandError::NotAKan => "not a kan",
            HandError::NoPonToExtend => "no pon to extend",
            HandError::TooManyMelds => "too many melds",
            HandError::RiichiNotAllowed => "riichi is not allowed",
        })
    }
}

impl std::error::Error for HandError {}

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

impl Hand {
    /// 門前か。副露がないか、暗槓だけなら true。
    pub fn is_menqian(&self) -> bool {
        self.melds.iter().all(|m| matches!(m, Meld::Ankan(_)))
    }

    /// 牌をツモる。ツモ牌か副露直後の牌があれば `HandError::AlreadyDrawn`、同じ牌が5枚目になれば `HandError::FifthTile`。
    pub fn zimo(&mut self, tile: Tile) -> Result<(), HandError> {
        if self.drawn.is_some() {
            return Err(HandError::AlreadyDrawn);
        }
        self.put(tile)?;
        self.drawn = Some(Drawn::Tile(tile));
        Ok(())
    }

    /// 牌を打つ。`kind` が `DiscardKind::Riichi` ならリーチを宣言する。
    /// ツモ牌か副露直後の牌がなければ `HandError::NotDrawn`、手の内にない牌なら `HandError::TileNotInHand`、
    /// ツモ切りの牌がツモ牌と違えば `HandError::NotTsumogiri`、リーチ済みか門前でない手牌のリーチなら `HandError::RiichiNotAllowed`。
    /// リーチ後の打牌がツモ切りかどうかは、`get_dapai` が決める。
    pub fn dapai(&mut self, discard: Discard, kind: DiscardKind) -> Result<(), HandError> {
        let drawn = self.drawn.ok_or(HandError::NotDrawn)?;
        if kind == DiscardKind::Riichi && (self.riichi || !self.is_menqian()) {
            return Err(HandError::RiichiNotAllowed);
        }
        if discard.from == DiscardFrom::Drawn && drawn != Drawn::Tile(discard.tile) {
            return Err(HandError::NotTsumogiri);
        }
        self.take(discard.tile)?;
        self.drawn = None;
        self.riichi |= kind == DiscardKind::Riichi;
        Ok(())
    }

    /// チー・ポン・大明槓で副露する。
    /// 加槓・暗槓なら `HandError::NotACall`、ツモ牌か副露直後の牌があれば `HandError::AlreadyDrawn`、リーチ中なら `HandError::RiichiNotAllowed`、
    /// 副露が5つになれば `HandError::TooManyMelds`、手の内にない牌を使えば `HandError::TileNotInHand`、
    /// 取った牌が5枚目になれば `HandError::FifthTile`。
    pub fn fulou(&mut self, meld: Meld) -> Result<(), HandError> {
        if self.drawn.is_some() {
            return Err(HandError::AlreadyDrawn);
        }
        if self.riichi {
            return Err(HandError::RiichiNotAllowed);
        }
        let meld_count = MeldCount::new(self.melds.len() + 1).ok_or(HandError::TooManyMelds)?;
        let drawn = match meld {
            Meld::Chi(chi) => {
                self.room_for(Tile::from(chi.called()).kind())?;
                self.take_all(&chi.own().map(Tile::from))?;
                Some(Drawn::Meld)
            }
            Meld::Pon(pon) => {
                let tiles = pon.tiles();
                self.room_for(tiles[0].kind())?;
                self.take_pon_own(tiles)?;
                Some(Drawn::Meld)
            }
            Meld::Daiminkan(kan) => {
                self.room_for(kan.called().kind())?;
                self.take_all(&kan.own())?;
                None
            }
            Meld::Kakan(_) | Meld::Ankan(_) => return Err(HandError::NotACall),
        };
        self.melds.push(meld);
        self.meld_count = meld_count;
        self.drawn = drawn;
        Ok(())
    }

    /// 加槓・暗槓でカンする。
    /// ツモ牌がなければ `HandError::NotDrawn`、副露の直後なら `HandError::DrawnByMeld`、
    /// チー・ポン・大明槓なら `HandError::NotAKan`、元のポンがない加槓なら `HandError::NoPonToExtend`、
    /// 手の内にない牌を使えば `HandError::TileNotInHand`、副露が5つになる暗槓なら `HandError::TooManyMelds`。
    pub fn gang(&mut self, meld: Meld) -> Result<(), HandError> {
        match self.drawn {
            None => return Err(HandError::NotDrawn),
            Some(Drawn::Meld) => return Err(HandError::DrawnByMeld),
            Some(Drawn::Tile(_)) => {}
        }
        match meld {
            Meld::Ankan(kan) => {
                let meld_count =
                    MeldCount::new(self.melds.len() + 1).ok_or(HandError::TooManyMelds)?;
                self.take_all(&kan.tiles())?;
                self.melds.push(meld);
                self.meld_count = meld_count;
            }
            Meld::Kakan(kan) => {
                let index = self
                    .melds
                    .iter()
                    .position(|m| *m == Meld::Pon(kan.pon()))
                    .ok_or(HandError::NoPonToExtend)?;
                self.take(kan.added())?;
                self.melds[index] = meld;
            }
            Meld::Chi(_) | Meld::Pon(_) | Meld::Daiminkan(_) => return Err(HandError::NotAKan),
        }
        self.drawn = None;
        Ok(())
    }

    /// 打牌の候補を、手の内の牌の順に返し、ツモ切りを最後に置く。ツモ牌か副露直後の牌がなければ `None`。
    /// リーチ中の候補はツモ切りだけ。副露直後は、`kuikae` で許されない牌を除く。
    pub fn get_dapai(&self, kuikae: Kuikae) -> Option<Vec<Discard>> {
        self.drawn?;
        let drawn_tile = self.drawn_tile();
        let mut tiles = self.concealed_tiles();
        if let Some(drawn) = drawn_tile
            && let Some(pos) = tiles.iter().position(|t| *t == drawn)
        {
            tiles.remove(pos);
        }
        tiles.dedup();
        let forbidden = self.kuikae_forbidden(kuikae);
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
        Some(discards)
    }

    /// 上家の打牌 `tile` をチーする候補。ツモ牌か副露直後の牌があれば `None`。
    /// 赤5を使う候補と使わない候補は別に返す。`kuikae` で、チーの後に打てる牌がなくなる候補を除く。
    pub fn get_chi_mianzi(&self, tile: Tile, from: Relative, kuikae: Kuikae) -> Option<Vec<Chi>> {
        if self.drawn.is_some() {
            return None;
        }
        let Ok(called) = NumberTile::try_from(tile) else {
            return Some(Vec::new());
        };
        let Some(after) = MeldCount::new(self.melds.len() + 1) else {
            return Some(Vec::new());
        };
        if from != Relative::Prev || self.riichi {
            return Some(Vec::new());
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
        Some(chis)
    }

    /// 他家の打牌 `tile` をポンする候補。ツモ牌か副露直後の牌があれば `None`。
    /// 赤5を使う候補と使わない候補は別に返す。
    pub fn get_peng_mianzi(&self, tile: Tile, from: Relative) -> Option<Vec<Pon>> {
        if self.drawn.is_some() {
            return None;
        }
        let kind = tile.kind();
        let count = self.counts[kind].get();
        if self.riichi || count < 2 {
            return Some(Vec::new());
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
        Some(
            pairs
                .into_iter()
                .filter_map(|[a, b]| Pon::new([a, b, tile], from).ok())
                .collect(),
        )
    }

    /// カンの候補。`called` が `Some` なら、他家の打牌を大明槓する候補。`None` なら、ツモ牌のあとの加槓・暗槓の候補。
    /// ツモ牌か副露直後の牌がある（`Some`）、またはない・副露直後（`None`）なら `None`。
    /// リーチ中の暗槓は、ツモ牌と同じ牌の4枚だけ。
    pub fn get_gang_mianzi(&self, called: Option<(Tile, Relative)>) -> Option<Vec<Meld>> {
        let Some((tile, from)) = called else {
            return self.get_own_gang_mianzi();
        };
        if self.drawn.is_some() {
            return None;
        }
        let kind = tile.kind();
        if self.riichi || self.counts[kind].get() != 3 {
            return Some(Vec::new());
        }
        let kan = <[Tile; 3]>::try_from(self.tiles_of(kind))
            .ok()
            .and_then(|own| Daiminkan::new(own, tile, from).ok());
        Some(kan.map(Meld::Daiminkan).into_iter().collect())
    }

    fn get_own_gang_mianzi(&self) -> Option<Vec<Meld>> {
        let drawn = self.drawn_tile()?;
        let mut melds = Vec::new();
        for kind in TileKind::all() {
            match self.counts[kind].get() {
                0 => {}
                4 => {
                    if !self.riichi || kind == drawn.kind() {
                        let kan = <[Tile; 4]>::try_from(self.tiles_of(kind))
                            .ok()
                            .and_then(|tiles| Ankan::new(tiles).ok());
                        melds.extend(kan.map(Meld::Ankan));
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
                            melds.push(Meld::Kakan(kan));
                        }
                    }
                }
            }
        }
        Some(melds)
    }

    fn count_of(&self, suit: Suit, rank: u8) -> usize {
        Rank::new(rank).map_or(0, |rank| {
            usize::from(self.counts[TileKind::Number(suit, rank)].get())
        })
    }

    fn kind_in_melds(&self, kind: TileKind) -> usize {
        self.melds
            .iter()
            .flat_map(|m| m.tiles())
            .filter(|t| t.kind() == kind)
            .count()
    }

    fn room_for(&self, kind: TileKind) -> Result<(), HandError> {
        if usize::from(self.counts[kind].get()) + self.kind_in_melds(kind) < 4 {
            Ok(())
        } else {
            Err(HandError::FifthTile)
        }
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

    fn kuikae_forbidden(&self, kuikae: Kuikae) -> Vec<TileKind> {
        if kuikae == Kuikae::SujiAndGenbutsu || self.drawn != Some(Drawn::Meld) {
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

    fn put(&mut self, tile: Tile) -> Result<(), HandError> {
        let kind = tile.kind();
        self.room_for(kind)?;
        let count = self.counts[kind]
            .checked_add(TileCount::ONE)
            .ok_or(HandError::FifthTile)?;
        if let (true, TileKind::Number(suit, _)) = (tile.is_red(), kind) {
            self.reds.add(suit).map_err(|_| HandError::FifthTile)?;
        }
        self.counts[kind] = count;
        Ok(())
    }

    fn take(&mut self, tile: Tile) -> Result<(), HandError> {
        let kind = tile.kind();
        let rest = self.counts[kind]
            .checked_sub(TileCount::ONE)
            .ok_or(HandError::TileNotInHand)?;
        if let TileKind::Number(suit, rank) = kind {
            if tile.is_red() {
                if !self.reds.take(suit) {
                    return Err(HandError::TileNotInHand);
                }
            } else if rank.get() == 5 && self.counts[kind] <= self.reds[suit] {
                return Err(HandError::TileNotInHand);
            }
        }
        self.counts[kind] = rest;
        Ok(())
    }

    fn take_all(&mut self, tiles: &[Tile]) -> Result<(), HandError> {
        let saved = (self.counts, self.reds);
        for &tile in tiles {
            if let Err(e) = self.take(tile) {
                (self.counts, self.reds) = saved;
                return Err(e);
            }
        }
        Ok(())
    }

    // 取った牌は `Pon` から決まらない。赤を複数持つルールでは、手牌から取り除く牌が実際とずれることがある。今は扱わない。
    fn take_pon_own(&mut self, tiles: [Tile; 3]) -> Result<(), HandError> {
        let [a, b, c] = tiles;
        let mut result = Err(HandError::TileNotInHand);
        for own in [[a, b], [a, c], [b, c]] {
            result = self.take_all(&own);
            if result.is_ok() {
                break;
            }
        }
        result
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

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn meld(s: &str) -> Meld {
        Meld::parse(s).unwrap()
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

    fn after(
        start: &str,
        op: impl FnOnce(&mut Hand) -> Result<(), HandError>,
    ) -> Result<Hand, HandError> {
        let mut h = hand(start);
        op(&mut h).map(|()| h)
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
            let h = after("m123p456s789z4567", |h| h.zimo(tile(drawn))).unwrap();
            assert_eq!(h, hand(expected), "{drawn}");
            assert_eq!(h.to_notation(), expected, "{drawn}");
        }
    }

    /// ツモの直後・副露の直後にはツモれないこと
    #[test]
    fn zimo_needs_no_drawn_tile() {
        for s in ["m123p456s789z34567", "m123p456z34567,s789-,"] {
            assert_eq!(
                after(s, |h| h.zimo(tile("m1"))),
                Err(HandError::AlreadyDrawn),
                "{s}"
            );
        }
    }

    /// 5枚目の牌はツモれないこと
    #[test]
    fn zimo_rejects_the_fifth_tile() {
        for (s, drawn) in [
            ("m123p456s789z1111", "z1"),
            ("m455556s789z1111", "m0"),
            ("m123p456s789z1,z111=", "z1"),
        ] {
            assert_eq!(
                after(s, |h| h.zimo(tile(drawn))),
                Err(HandError::FifthTile),
                "{s}"
            );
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
            let h = after(start, |h| h.dapai(discard(out), DiscardKind::Normal)).unwrap();
            assert_eq!(h, hand(expected), "{out}");
        }
    }

    /// リーチできること
    #[test]
    fn dapai_declares_riichi() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(discard("z7"), DiscardKind::Riichi)
        })
        .unwrap();
        assert!(h.is_riichi());
        assert_eq!(h, hand("m123p456s789z3456*"));
    }

    /// リーチ後にもツモ切り以外の打牌ができること(チェックしない)
    #[test]
    fn dapai_after_riichi_may_discard_from_hand() {
        let h = after("m123p456s789z11223*", |h| {
            h.dapai(discard("z1"), DiscardKind::Normal)
        })
        .unwrap();
        assert_eq!(h, hand("m123p456s789z1223*"));
    }

    /// ツモ切りは、ツモ牌と同じ牌でなければできない
    #[test]
    fn tsumogiri_must_be_the_drawn_tile() {
        let h = after("m123p456s789z34567", |h| {
            h.dapai(tsumogiri("z7"), DiscardKind::Normal)
        })
        .unwrap();
        assert_eq!(h, hand("m123p456s789z3456"));
        assert_eq!(
            after("m123p456s789z34567", |h| h
                .dapai(tsumogiri("m1"), DiscardKind::Normal)),
            Err(HandError::NotTsumogiri)
        );
        assert_eq!(
            after("m123p456z34567,s789-,", |h| h
                .dapai(tsumogiri("z7"), DiscardKind::Normal)),
            Err(HandError::NotTsumogiri)
        );
    }

    /// 打牌の直後には打牌できないこと
    #[test]
    fn dapai_needs_a_drawn_tile() {
        assert_eq!(
            after("m123p456s789z4567", |h| h
                .dapai(discard("m1"), DiscardKind::Normal)),
            Err(HandError::NotDrawn)
        );
    }

    /// 手牌にない牌は打牌できないこと
    #[test]
    fn dapai_rejects_tiles_not_in_hand() {
        for (start, out) in [
            ("m123p456s789z34567", "z1"),
            ("m123p456s789z34567", "p0"),
            ("m123p406s789z34567", "p5"),
        ] {
            assert_eq!(
                after(start, |h| h.dapai(discard(out), DiscardKind::Normal)),
                Err(HandError::TileNotInHand),
                "{start} {out}"
            );
        }
    }

    /// リーチ済み・副露のある手牌では、リーチを宣言できない
    #[test]
    fn riichi_needs_a_closed_hand_not_yet_in_riichi() {
        for s in ["m123p456s789z11223*", "m123p456z11223,s789-"] {
            assert_eq!(
                after(s, |h| h.dapai(discard("z1"), DiscardKind::Riichi)),
                Err(HandError::RiichiNotAllowed),
                "{s}"
            );
        }
        let h = after("m123p456s789z11,z7777", |h| {
            h.dapai(discard("z1"), DiscardKind::Riichi)
        })
        .unwrap();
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
            let h = after(start, |h| h.fulou(meld(called))).unwrap();
            assert_eq!(h, hand(expected), "{called}");
            assert_eq!(h.to_notation(), expected, "{called}");
        }
    }

    /// リーチ後にも副露できること(チェックしない)
    #[test]
    fn fulou_is_rejected_in_riichi() {
        assert_eq!(
            after("m123p456s789z4567*", |h| h.fulou(meld("m1-23"))),
            Err(HandError::RiichiNotAllowed)
        );
    }

    /// 暗槓は副露ではない / 加槓は副露ではない
    #[test]
    fn kakan_and_ankan_are_not_calls() {
        for m in ["m1111", "m111+1"] {
            assert_eq!(
                after("m1111p456s789z456", |h| h.fulou(meld(m))),
                Err(HandError::NotACall),
                "{m}"
            );
        }
    }

    /// ツモの直後に副露できないこと / 副露の直後に副露できないこと
    #[test]
    fn fulou_needs_no_drawn_tile() {
        assert_eq!(
            after("m123p456s789z11567", |h| h.fulou(meld("z111="))),
            Err(HandError::AlreadyDrawn)
        );
        assert_eq!(
            after("m123p456s789z22,z111=,", |h| h.fulou(meld("z222="))),
            Err(HandError::AlreadyDrawn)
        );
    }

    /// 手牌にない牌を使って副露できないこと
    #[test]
    fn fulou_rejects_tiles_not_in_hand() {
        for (start, called) in [
            ("m123p456s789z2,z111=", "z333="),
            ("m123p40s789z22,z111=", "p456-"),
            ("m123p45s789z22,z111=", "p406-"),
        ] {
            assert_eq!(
                after(start, |h| h.fulou(meld(called))),
                Err(HandError::TileNotInHand),
                "{start} {called}"
            );
        }
    }

    /// 手牌に合うほうの2枚を、ポンで手牌から取り除く
    #[test]
    fn pon_takes_the_own_tiles_that_the_hand_has() {
        let h = after("m123p055s789z1234", |h| h.fulou(meld("p550="))).unwrap();
        assert_eq!(h, hand("m123p0s789z1234,p550=,"));
        let h = after("m123p05s789z12345", |h| h.fulou(meld("p550="))).unwrap();
        assert_eq!(h, hand("m123s789z12345,p550=,"));
    }

    /// 萬子・筒子・索子・字牌・赤牌で暗槓・加槓できること
    #[test]
    fn gang_makes_ankan_and_kakan_of_every_kind() {
        for (start, kan, expected) in [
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
            let h = after(start, |h| h.gang(meld(kan))).unwrap();
            assert_eq!(h, hand(expected), "{kan}");
        }
    }

    /// リーチ後にも暗槓できること(チェックしない)
    #[test]
    fn ankan_is_allowed_in_riichi() {
        let h = after("m1111p456s789z4567*", |h| h.gang(meld("m1111"))).unwrap();
        assert_eq!(h, hand("p456s789z4567*,m1111"));
        assert!(h.is_riichi());
    }

    /// 順子で槓できないこと / 刻子で槓できないこと
    #[test]
    fn gang_rejects_melds_that_are_not_kans() {
        for m in ["m456-", "m111+"] {
            assert_eq!(
                after("m1112456s789z4567", |h| h.gang(meld(m))),
                Err(HandError::NotAKan),
                "{m}"
            );
        }
    }

    /// 打牌の直後に槓できないこと / 副露の直後に槓できないこと / 槓の直後に槓できないこと
    #[test]
    fn gang_needs_a_drawn_tile_not_from_a_meld() {
        assert_eq!(
            after("m1111p456s789z456", |h| h.gang(meld("m1111"))),
            Err(HandError::NotDrawn)
        );
        assert_eq!(
            after("m1111s789z4567,p456-,", |h| h.gang(meld("m1111"))),
            Err(HandError::DrawnByMeld)
        );
        let mut h = hand("m1111p4444s789z567");
        h.gang(meld("m1111")).unwrap();
        assert_eq!(h.gang(meld("p4444")), Err(HandError::NotDrawn));
    }

    /// 手牌に4枚ない牌で暗槓できないこと
    #[test]
    fn ankan_needs_four_tiles() {
        assert_eq!(
            after("m1112p456s789z4567", |h| h.gang(meld("m1111"))),
            Err(HandError::TileNotInHand)
        );
    }

    /// 手牌にない牌で加槓できないこと
    #[test]
    fn kakan_needs_the_added_tile() {
        for (start, kan) in [
            ("m13p456s789z567,m222=", "m222=2"),
            ("m10p456s789z567,m555=", "m555=5"),
            ("m15p456s789z567,m555=", "m555=0"),
        ] {
            assert_eq!(
                after(start, |h| h.gang(meld(kan))),
                Err(HandError::TileNotInHand),
                "{start} {kan}"
            );
        }
    }

    /// 明刻がない牌で加槓できないこと
    #[test]
    fn kakan_needs_a_pon() {
        assert_eq!(
            after("m12p456s789z567,m222=", |h| h.gang(meld("m111=1"))),
            Err(HandError::NoPonToExtend)
        );
    }

    /// 副露が5つになる操作はできない
    #[test]
    fn a_fifth_meld_is_rejected() {
        assert_eq!(
            after("m2,p456-,s789-,z111+,z222+", |h| h.fulou(meld("m1-23"))),
            Err(HandError::TooManyMelds)
        );
    }

    /// 誤りのとき、手牌は変わらないこと
    #[test]
    fn a_failed_operation_leaves_the_hand_unchanged() {
        let start = hand("m123p40s789z22,z111=");
        let mut h = start.clone();
        assert_eq!(h.fulou(meld("p456-")), Err(HandError::TileNotInHand));
        assert_eq!(h, start);
        let start = hand("m1p456s789z4567,m111+");
        let mut h = start.clone();
        assert_eq!(h.gang(meld("m1111")), Err(HandError::TileNotInHand));
        assert_eq!(h, start);
    }

    /// 副露がない場合、メンゼンと判定すること / 副露がある場合、メンゼンと判定しないこと / 暗カンを副露と判定しないこと
    #[test]
    fn menqian_ignores_only_ankan() {
        assert!(hand("m123p0s789z4567").is_menqian());
        assert!(!hand("p0s789z4567,m123-").is_menqian());
        assert!(hand("m123p0s789,z1111").is_menqian());
    }

    /// ツモ直後または副露直後以外は打牌できないこと
    #[test]
    fn get_dapai_needs_a_drawn_tile() {
        for s in ["m123p406s789z4567", "m123p406s789z2,z111+"] {
            assert_eq!(dapai_list(&hand(s), Kuikae::Forbidden), None, "{s}");
        }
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
        h.zimo(tile("m5")).unwrap();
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

    /// ツモ直後と副露の直後にチーできないこと
    #[test]
    fn get_chi_mianzi_needs_no_drawn_tile() {
        for s in ["m123p456s789z12345", "m123p456s789z12,z333=,"] {
            assert_eq!(chi(s, "m1", Kuikae::Forbidden), None, "{s}");
        }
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

    /// ツモ直後と副露の直後にポンできないこと
    #[test]
    fn get_peng_mianzi_needs_no_drawn_tile() {
        for s in ["m112p456s789z12345", "m112p456s789z12,z333=,"] {
            assert_eq!(peng(s, "m1", Relative::Next), None, "{s}");
        }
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
        shown(hand(start).get_gang_mianzi(Some((tile(called), from))))
    }

    fn own_gang(start: &str) -> Option<Vec<String>> {
        shown(hand(start).get_gang_mianzi(None))
    }

    /// ツモ直後と副露の直後に大明槓できないこと
    #[test]
    fn daiminkan_needs_no_drawn_tile() {
        for s in ["m111p456s789z12345", "m111p456s789z12,z333=,"] {
            assert_eq!(daiminkan(s, "m1", Relative::Next), None, "{s}");
        }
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

    /// 打牌と副露の直後には暗槓できないこと
    #[test]
    fn own_gang_needs_a_drawn_tile_not_from_a_meld() {
        for s in [
            "m1111p555s999z123",
            "m1111p555s999,z333=",
            "m11112p555s999,z333=,",
        ] {
            assert_eq!(own_gang(s), None, "{s}");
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

    /// 打牌と副露の直後には加槓できないこと
    #[test]
    fn kakan_candidates_need_a_drawn_tile_not_from_a_meld() {
        for s in [
            "m1p555s999z123,m111-",
            "m1p555s999,z333=,m111-",
            "m12p555s999,z333=,m111-,",
        ] {
            assert_eq!(own_gang(s), None, "{s}");
        }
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
}
