//! 日本式リーチ麻雀のルール判定。牌・手牌・副露の型、向聴数と待ち牌、和了の役・符・点数を求める。

#![warn(missing_docs)]

pub mod board;
pub mod choice;
pub mod cpu;
pub mod fulou;
pub mod game;
pub mod he;
pub mod hule;
pub mod hupai;
pub mod message;
pub mod pai;
pub mod player;
pub mod rng;
pub mod rule;
pub mod seat;
pub mod seating;
pub mod shan;
pub mod shoupai;
pub mod suanpai;
pub mod xiangting;

pub use board::{Board, OpenShoupai};
pub use choice::{Diyizimo, NGang, NengRong};
pub use cpu::{Player0102, Player0201, Strategy};
pub use fulou::{
    Angang, Chi, Daminggang, Fulou, FulouMianzi, FulouPai, Gang, Jiagang, NFulou, Peng, Relative,
};
pub use game::{Game, Player, Response, State, Step, StepError, Utterance};
pub use he::{He, HeDapai};
pub use hule::{
    Fu, HudiItem, HudiList, HudiRow, Hule, HuleDetail, HuleError, HuleParam, HuleParamError,
    HuleResult, HuleValue, Jicun, Lizhi, LizhiKind, Rong, hule,
};
pub use hupai::{
    Damanguan, DamanguanMultiple, FanpaiKind, Fanshu, GuoshiWait, Haidi, HupaiName, JiulianWait,
    Sanyuanpai, SiankeWait, Sixihu, Tianhu, Value,
};
pub use message::{
    Dapai as DapaiMessage, Fulou as FulouMessage, Gang as GangMessage, Hule as HuleMessage, Jieju,
    Kaigang, Kaiju, Message, Pingju, PingjuKind, Placing, Qipai, QipaiAll, Reply, Zimo, ZimoAll,
};
pub use pai::{Pai, PaiKind, ParseError, Rank, Shupai, Suit, Zipai};
pub use rng::{Rng, Seed};
pub use seat::{Feng, PlayerId, Players, Seats};
pub use seating::{Jushu, Round, Seating};
pub use shan::{Paishu, Shan};
pub use shoupai::{
    AfterFulou, AfterZimo, Dapai, DapaiFrom, DapaiKind, FulouShoupai, LizhiShoupai, MenqianShoupai,
    Shoupai, ShoupaiView, WaitingZimo, ZimoShoupai,
};
pub use suanpai::SuanPai;
pub use xiangting::{
    Xiangting, tingpai, xiangting, xiangting_guoshi, xiangting_qidui, xiangting_yiban,
};
