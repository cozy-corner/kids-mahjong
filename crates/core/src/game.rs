//! 対局の進行。電脳麻将の `Game` に対応する。

mod round;

use std::fmt;
use std::num::NonZeroUsize;

use crate::choice::{NGang, NengRong};
use crate::hand::{Discard, DiscardKind, Hand};
use crate::he::He;
use crate::hule::{Deposits, RiichiKind};
use crate::meld::Meld;
use crate::message::{Message, Reply};
use crate::rng::{Rng, Seed};
use crate::rule::Rule;
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::{Jushu, Round, Seating};
use crate::shan::Shan;

/// 通知を受け取って返答する席。CPU は即座に `Response::Reply` を返し、人間は `Response::Pending` を返して `Game::step` の引数で返答する。
pub trait Player {
    /// 通知を受け取る。開局・配牌・和了・流局の通知への返答は、`Reply::None` だけが許される。許されない返答を返すと、`Game::step` が panic する。
    fn action(&mut self, msg: &Message) -> Response;
}

/// `Player::action` の結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// 返答する。
    Reply(Reply),
    /// 人間の返答を待つ。
    Pending,
}

/// `Game::step` の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// 前の `step` の後に各席へ届けた通知を、届けた順に全席ぶん並べたもの。
    pub delivered: Vec<(PlayerId, Message)>,
    /// 進行の状態。
    pub state: State,
}

/// 進行の状態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// 返答がまだの席を待っている。
    Waiting(Vec<PlayerId>),
    /// 対局が終わった。
    Finished,
}

/// `Game::step` の誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepError {
    /// 返答が今の局面で許されない、または返答を待っていない席の返答。状態は変わらない。
    InvalidReply,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepError::InvalidReply => f.write_str("the reply is not allowed here"),
        }
    }
}

impl std::error::Error for StepError {}

/// 電脳麻将の `_status`。次に受け取る返答が、どの通知への返答かを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Start,
    Kaiju,
    Qipai,
    Zimo,
    Dapai,
    Fulou,
    Gang,
    Gangzimo,
    Hule,
    Pingju,
    Finished,
}

/// 搶槓・嶺上開花のどちらの和了か。通常の和了は `None`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HuleOption {
    Qianggang,
    Lingshang,
}

/// 1局の進行の状態。
struct Deal {
    seating: Seating,
    shan: Shan,
    shoupai: Seats<Hand>,
    he: Seats<He>,
    lunban: Option<Wind>,
    diyizimo: bool,
    dapai: Option<(Discard, DiscardKind)>,
    gang: Option<Meld>,
    lizhi: Seats<Option<RiichiKind>>,
    yifa: Seats<bool>,
    n_gang: NGang,
    neng_rong: Seats<NengRong>,
    hule: std::collections::VecDeque<Wind>,
    hule_option: Option<HuleOption>,
    lianzhuang: bool,
    changbang: u16,
    fenpei: Option<Seats<i32>>,
}

/// 4席の卓で進む対局。1手ずつ `step` で進め、人間の返答が要るときは待ち状態で止まる。
pub struct Game {
    rule: Rule,
    rng: Rng,
    players: Players<Box<dyn Player>>,
    qijia: PlayerId,
    defen: Players<i32>,
    round: Round,
    status: Status,
    reply: Players<Option<Reply>>,
    waiting: Vec<PlayerId>,
    delivered: Vec<(PlayerId, Message)>,
    deal: Option<Deal>,
    #[cfg(test)]
    next_shan: Option<Shan>,
}

impl Game {
    /// 対局を作る。起家と山は `seed` で決まる。
    pub fn new(rule: Rule, seed: Seed, players: Players<Box<dyn Player>>) -> Game {
        let mut rng = Rng::new(seed);
        let qijia = PlayerId::ALL[rng.below(NonZeroUsize::new(4).expect("4は0でない"))];
        let defen = Players::from([rule.starting_points.to_i32(); 4]);
        Game {
            rule,
            rng,
            players,
            qijia,
            defen,
            round: Round {
                zhuangfeng: Wind::East,
                jushu: Jushu::ALL[0],
                deposits: Deposits::default(),
            },
            status: Status::Start,
            reply: Players::from([None; 4]),
            waiting: Vec::new(),
            delivered: Vec::new(),
            deal: None,
            #[cfg(test)]
            next_shan: None,
        }
    }

    /// 全席の返答が揃うまで、またはどれかが `Response::Pending` を返すまで進める。
    /// `reply` は、待っている席の返答。許されない返答なら `Err(StepError::InvalidReply)` を返し、状態を変えない。
    pub fn step(&mut self, reply: Option<(PlayerId, Reply)>) -> Result<Step, StepError> {
        if let Some((id, reply)) = reply {
            if !self.waiting.contains(&id) || !self.is_valid(id, reply) {
                return Err(StepError::InvalidReply);
            }
            self.reply[id] = Some(reply);
            self.waiting.retain(|&waiting| waiting != id);
        }
        while self.waiting.is_empty() && self.status != Status::Finished {
            self.next();
        }
        let state = if self.status == Status::Finished {
            State::Finished
        } else {
            State::Waiting(self.waiting.clone())
        };
        Ok(Step {
            delivered: std::mem::take(&mut self.delivered),
            state,
        })
    }

    fn next(&mut self) {
        match self.status {
            Status::Start => self.kaiju(),
            Status::Kaiju => self.reply_kaiju(),
            Status::Qipai => self.reply_qipai(),
            Status::Zimo | Status::Gangzimo => self.reply_zimo(),
            Status::Dapai => self.reply_dapai(),
            Status::Fulou => self.reply_fulou(),
            Status::Gang => self.reply_gang(),
            Status::Hule => self.reply_hule(),
            Status::Pingju => self.reply_pingju(),
            Status::Finished => unreachable!("終局の後は進めない"),
        }
    }

    /// 電脳麻将の `call_players`。通知を届け、返答を集める。返答はすぐ返る席と、待つ席に分かれる。
    fn call_players(&mut self, status: Status, messages: Vec<(PlayerId, Message)>) {
        self.status = status;
        self.reply = Players::from([None; 4]);
        self.waiting.clear();
        for (id, message) in messages {
            self.delivered.push((id, message.clone()));
            match self.players[id].action(&message) {
                Response::Reply(reply) => {
                    assert!(
                        self.is_valid(id, reply),
                        "Player が許されない返答を返した: {reply:?}"
                    );
                    self.reply[id] = Some(reply);
                }
                Response::Pending => self.waiting.push(id),
            }
        }
    }

    /// 電脳麻将の `notify_players`。返答を求めない通知を届ける。
    fn notify_players(&mut self, messages: Vec<(PlayerId, Message)>) {
        for (id, message) in messages {
            self.delivered.push((id, message.clone()));
            self.players[id].action(&message);
        }
    }

    fn deal(&self) -> &Deal {
        self.deal.as_ref().expect("配牌の後")
    }

    fn deal_mut(&mut self) -> &mut Deal {
        self.deal.as_mut().expect("配牌の後")
    }

    /// 門風の順に、全席へ同じ通知を届ける組を作る。
    fn to_all(&self, message: &Message) -> Vec<(PlayerId, Message)> {
        let seating = self.deal().seating;
        Wind::ALL
            .map(|wind| (seating.player_id(wind), message.clone()))
            .to_vec()
    }
}
