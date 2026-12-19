//! 対局の進行。

mod round;

use std::collections::VecDeque;
use std::fmt;

use crate::choice::{Diyizimo, NGang, NengRong};
use crate::hand::{Discard, DiscardKind, Hand};
use crate::he::He;
use crate::hule::{Deposits, RiichiKind};
use crate::meld::{Call, Kakan, Kan};
use crate::message::{Message, Reply};
use crate::rng::{Rng, Seed};
use crate::rule::Rule;
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::{Jushu, Round, Seating};
use crate::shan::Shan;
use crate::tile::Tile;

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

enum Stage {
    Start,
    Kaiju,
    Round(Box<Deal>),
    Finished,
}

#[derive(Debug, Clone, Copy)]
enum Status {
    Qipai,
    Zimo {
        lunban: Wind,
    },
    Gangzimo {
        lunban: Wind,
    },
    Dapai {
        lunban: Wind,
        discard: Discard,
        kind: DiscardKind,
    },
    Fulou {
        lunban: Wind,
        call: Call,
    },
    Gang {
        lunban: Wind,
        kan: Kan,
    },
    Hule {
        lunban: Wind,
        cause: Cause,
        fenpei: Seats<i32>,
    },
    Pingju {
        fenpei: Seats<i32>,
    },
}

#[derive(Debug, Clone, Copy)]
enum Cause {
    Zimo,
    Lingshang,
    Dapai(Tile),
    Qianggang(Kakan),
}

struct Deal {
    seating: Seating,
    shan: Shan,
    shoupai: Seats<Hand>,
    he: Seats<He>,
    status: Status,
    diyizimo: Diyizimo,
    gang: bool,
    lizhi: Seats<Option<RiichiKind>>,
    yifa: Seats<bool>,
    n_gang: NGang,
    neng_rong: Seats<NengRong>,
    hule: VecDeque<Wind>,
    lianzhuang: bool,
    changbang: u16,
}

/// 4席の卓で進む対局。1手ずつ `step` で進め、人間の返答が要るときは待ち状態で止まる。
pub struct Game {
    rule: Rule,
    rng: Rng,
    players: Players<Box<dyn Player>>,
    qijia: PlayerId,
    defen: Players<i32>,
    round: Round,
    stage: Stage,
    reply: Players<Reply>,
    waiting: Vec<PlayerId>,
    delivered: Vec<(PlayerId, Message)>,
    #[cfg(test)]
    next_shan: Option<Shan>,
}

impl Game {
    /// 対局を作る。起家と山は `seed` で決まる。
    pub fn new(rule: Rule, seed: Seed, players: Players<Box<dyn Player>>) -> Game {
        let mut rng = Rng::new(seed);
        let qijia = rng.choose(PlayerId::ALL);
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
            stage: Stage::Start,
            reply: Players::from([Reply::None; 4]),
            waiting: Vec::new(),
            delivered: Vec::new(),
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
            self.reply[id] = reply;
            self.waiting.retain(|&waiting| waiting != id);
        }
        while self.waiting.is_empty() && self.next() {}
        let state = if matches!(self.stage, Stage::Finished) {
            State::Finished
        } else {
            State::Waiting(self.waiting.clone())
        };
        Ok(Step {
            delivered: std::mem::take(&mut self.delivered),
            state,
        })
    }

    fn next(&mut self) -> bool {
        match &self.stage {
            Stage::Finished => return false,
            Stage::Start => self.kaiju(),
            Stage::Kaiju => self.reply_kaiju(),
            Stage::Round(deal) => match deal.status {
                Status::Qipai => self.reply_qipai(),
                Status::Zimo { lunban } => self.reply_zimo(lunban, Cause::Zimo),
                Status::Gangzimo { lunban } => self.reply_zimo(lunban, Cause::Lingshang),
                Status::Dapai {
                    lunban,
                    discard,
                    kind,
                } => self.reply_dapai(lunban, discard, kind),
                Status::Fulou { lunban, call } => self.reply_fulou(lunban, call),
                Status::Gang { lunban, kan } => self.reply_gang(lunban, kan),
                Status::Hule {
                    lunban,
                    cause,
                    fenpei,
                } => self.reply_hule(lunban, cause, fenpei),
                Status::Pingju { fenpei } => self.reply_pingju(fenpei),
            },
        }
        true
    }

    fn call_players(&mut self, messages: Vec<(PlayerId, Message)>) {
        self.reply = Players::from([Reply::None; 4]);
        self.waiting.clear();
        for (id, message) in messages {
            self.delivered.push((id, message.clone()));
            match self.players[id].action(&message) {
                Response::Reply(reply) => {
                    assert!(
                        self.is_valid(id, reply),
                        "Player が許されない返答を返した: {reply:?}"
                    );
                    self.reply[id] = reply;
                }
                Response::Pending => self.waiting.push(id),
            }
        }
    }

    fn notify_players(&mut self, messages: Vec<(PlayerId, Message)>) {
        for (id, message) in messages {
            self.delivered.push((id, message.clone()));
            self.players[id].action(&message);
        }
    }

    fn deal(&self) -> &Deal {
        let Stage::Round(deal) = &self.stage else {
            panic!("局の中でない");
        };
        deal
    }

    fn deal_mut(&mut self) -> &mut Deal {
        let Stage::Round(deal) = &mut self.stage else {
            panic!("局の中でない");
        };
        deal
    }

    /// 門風の順に、全席へ同じ通知を届ける組を作る。
    fn to_each(&self, message: impl Fn(Wind) -> Message) -> Vec<(PlayerId, Message)> {
        let seating = self.deal().seating;
        Wind::ALL
            .map(|wind| (seating.player_id(wind), message(wind)))
            .to_vec()
    }

    fn to_all(&self, message: &Message) -> Vec<(PlayerId, Message)> {
        self.to_each(|_| message.clone())
    }
}
