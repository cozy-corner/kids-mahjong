//! 日本式リーチ麻雀のルール判定。牌・手牌・副露の型、向聴数と待ち牌、和了の役・符・点数を求める。

#![warn(missing_docs)]

pub mod hand;
pub mod hule;
pub mod meld;
pub mod river;
pub mod rng;
pub mod rule;
pub mod seat;
pub mod tile;
pub mod wall;
pub mod xiangting;
pub mod yaku;

pub use hand::{Discard, DiscardFrom, DiscardKind, Hand};
pub use hule::{
    Deposits, Fu, HuleError, HuleParam, HuleParamError, HuleResult, HuleValue, Riichi, RiichiKind,
    Ron, Win, hule,
};
pub use meld::{
    Ankan, Call, Chi, Daiminkan, Kakan, Kan, Meld, MeldCount, MeldTiles, Pon, Relative,
};
pub use river::{River, RiverTile};
pub use rng::{Rng, Seed};
pub use seat::{Seats, Wind};
pub use tile::{Honor, NumberTile, ParseError, Rank, Suit, Tile, TileKind};
pub use wall::{TilesLeft, Wall};
pub use xiangting::{
    Shanten, tingpai, xiangting, xiangting_chiitoi, xiangting_kokushi, xiangting_regular,
};
pub use yaku::{
    Dragon, FanpaiKind, FourWinds, GuoshiWait, Han, Heavenly, JiulianWait, LastTile, SiankeWait,
    Value, Yaku, YakumanCount, YakumanMultiple,
};
