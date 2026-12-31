//! 日本式リーチ麻雀のルール判定。牌・手牌・副露の型、向聴数と待ち牌、和了の役・符・点数を求める。

#![warn(missing_docs)]

pub mod board;
pub mod choice;
pub mod cpu;
pub mod fulou;
pub mod game;
pub mod he;
pub mod hule;
pub mod message;
pub mod player;
pub mod rng;
pub mod rule;
pub mod seat;
pub mod seating;
pub mod shan;
pub mod shoupai;
pub mod suanpai;
pub mod tile;
pub mod xiangting;
pub mod yaku;

pub use board::{Board, OpenHand};
pub use choice::{Diyizimo, NGang, NengRong};
pub use cpu::{Player0102, Player0201, Strategy};
pub use fulou::{
    Ankan, Call, Chi, Daiminkan, Fulou, FulouTiles, Kakan, Kan, NFulou, Peng, Relative,
};
pub use game::{Game, Player, Response, State, Step, StepError, Utterance};
pub use he::{Discarded, He};
pub use hule::{
    Deposits, Fu, HudiItem, HudiList, HudiRow, HuleDetail, HuleError, HuleParam, HuleParamError,
    HuleResult, HuleValue, Riichi, RiichiKind, Ron, Win, hule,
};
pub use message::{
    Dapai, Fulou as FulouMessage, Gang, Hule, Jieju, Kaigang, Kaiju, Message, Pingju, PingjuKind,
    Placing, Qipai, QipaiAll, Reply, Zimo, ZimoAll,
};
pub use rng::{Rng, Seed};
pub use seat::{PlayerId, Players, Seats, Wind};
pub use seating::{Jushu, Round, Seating};
pub use shan::{Shan, TilesLeft};
pub use shoupai::{
    AfterFulou, AfterZimo, Discard, DiscardFrom, DiscardKind, FulouShoupai, MenqianShoupai,
    RiichiShoupai, Shoupai, ShoupaiView, WaitingZimo, ZimoShoupai,
};
pub use suanpai::SuanPai;
pub use tile::{Honor, NumberTile, ParseError, Rank, Suit, Tile, TileKind};
pub use xiangting::{
    Shanten, tingpai, xiangting, xiangting_chiitoi, xiangting_kokushi, xiangting_regular,
};
pub use yaku::{
    Dragon, FanpaiKind, FourWinds, GuoshiWait, Han, Heavenly, JiulianWait, LastTile, SiankeWait,
    Value, Yaku, YakumanCount, YakumanMultiple,
};
