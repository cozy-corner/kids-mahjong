//! 人間の席がある対局。

use crate::board::{self, Board};
use crate::notation::{self, Msg, Reply, Utterance};
use crate::player as offer;
use mahjong_core::rule::Rule;
use mahjong_core::{
    Game, Message, ParseError, Player0201, PlayerId, Players, Response, Seed, State, StepError,
    cpu, game, player,
};
use serde::Serialize;
use std::fmt;
use tsify::Tsify;

/// 人間の席に届いた通知と、反映した後の卓。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
pub struct Event {
    /// 通知。
    pub msg: Msg,
    /// 卓。
    pub board: Board,
}

/// `Table::step` の結果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
#[tsify(missing_as_null)]
pub struct StepOutput {
    /// 届いた順の通知。
    pub events: Vec<Event>,
    /// 発声。
    pub utterances: Vec<Utterance>,
    /// 返答を待つ通知に返せる返答。返答を待っていなければ空。
    pub replies: Vec<Reply>,
    /// 対局が終わったか。
    pub finished: bool,
}

/// `Table::step` の誤り。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableError {
    /// 返答の表記が読めない。
    Parse(ParseError),
    /// 返答が許されない。
    Step(StepError),
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::Parse(error) => error.fmt(f),
            TableError::Step(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for TableError {}

const HUMAN: PlayerId = PlayerId::ALL[0];

/// 人間の席。返答は `Table::step` の引数で受ける。
struct Human;

impl game::Player for Human {
    fn action(&mut self, _msg: &Message) -> Response {
        Response::Pending
    }
}

/// 席0が人間、残り3席が CPU の対局。
pub struct Table {
    game: Game,
    /// 人間の席が判断に使う卓。開局の通知で作る。
    player: Option<player::Player>,
    /// 人間の返答を待っているか。
    waiting: bool,
}

impl Table {
    /// 対局を作る。起家と山は `seed` で決まる。
    pub fn new(seed: Seed) -> Table {
        let cpu = || -> Box<dyn game::Player> { Box::new(cpu::Player::new(Player0201::new())) };
        let players: [Box<dyn game::Player>; 4] = [Box::new(Human), cpu(), cpu(), cpu()];
        Table {
            game: Game::new(Rule::default(), seed, Players::from(players)),
            player: None,
            waiting: false,
        }
    }

    /// 次の返答が要るところか、終局まで進める。返答を待っているのに返答がないか、許されない返答なら `Err` を返し、状態を変えない。
    pub fn step(&mut self, reply: Option<Reply>) -> Result<StepOutput, TableError> {
        if self.waiting && reply.is_none() {
            return Err(TableError::Step(StepError::InvalidReply));
        }
        let reply = reply
            .map(|reply| notation::reply(&reply).map_err(TableError::Parse))
            .transpose()?;
        let step = self
            .game
            .step(reply.map(|reply| (HUMAN, reply)))
            .map_err(TableError::Step)?;
        let mut events = Vec::new();
        let mut replies = Vec::new();
        for (id, message) in &step.delivered {
            if *id == HUMAN {
                let (event, offered) = self.receive(message);
                events.push(event);
                replies = offered;
            }
        }
        let finished = step.state == State::Finished;
        self.waiting = !finished;
        Ok(StepOutput {
            events,
            utterances: step
                .utterances
                .into_iter()
                .map(|(menfeng, utterance)| notation::utterance(menfeng, utterance))
                .collect(),
            replies: if finished { Vec::new() } else { replies },
            finished,
        })
    }

    fn receive(&mut self, message: &Message) -> (Event, Vec<Reply>) {
        if let Message::Kaiju(kaiju) = message {
            self.player = Some(player::Player::new(kaiju));
        }
        let player = self.player.as_mut().expect("開局の通知の前");
        let replies = player.action(message, |player| offer::replies(player, message));
        let board = board::board(player.model());
        let msg = notation::msg(message, player.model().menfeng(HUMAN));
        (Event { msg, board }, replies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notation::Dash;

    /// 何もしない。できなければ、リーチせずに最後の打牌をする。
    fn pass(replies: &[Reply]) -> Reply {
        replies
            .iter()
            .find(|reply| **reply == Reply::None {})
            .or_else(|| {
                replies
                    .iter()
                    .rev()
                    .find(|reply| matches!(reply, Reply::Dapai { dapai } if !dapai.ends_with('*')))
            })
            .expect("返せる返答がある")
            .clone()
    }

    fn play(seed: u64, choose: impl Fn(usize, &[Reply]) -> Reply) -> Vec<StepOutput> {
        let mut table = Table::new(Seed(seed));
        let mut outputs = vec![table.step(None).unwrap()];
        while !outputs.last().unwrap().finished {
            assert!(outputs.len() < 10_000, "seed {seed}: 終わらない");
            let reply = choose(outputs.len(), &outputs.last().unwrap().replies);
            let output = table
                .step(Some(reply.clone()))
                .unwrap_or_else(|e| panic!("seed {seed}: {reply:?}: {e}"));
            outputs.push(output);
        }
        outputs
    }

    /// 他席の牌は、和了・流局で倒されるまで伏せてある。
    fn assert_others_hidden(seed: u64, outputs: &[StepOutput]) {
        let mut ended = false;
        for event in outputs.iter().flat_map(|output| &output.events) {
            let board = &event.board;
            let own = board.player_id.iter().position(|&id| id == 0).unwrap();
            match &event.msg {
                Msg::Qipai { shoupai, .. } => {
                    ended = false;
                    for (l, hand) in shoupai.iter().enumerate() {
                        assert_eq!(hand.is_some(), l == own, "seed {seed}");
                    }
                }
                Msg::Zimo { l, p } | Msg::Gangzimo { l, p } => {
                    assert_eq!(p.is_empty(), usize::from(*l) != own, "seed {seed}");
                }
                Msg::Hule { .. } | Msg::Pingju { .. } | Msg::Jieju { .. } => ended = true,
                _ => {}
            }
            if ended {
                continue;
            }
            for (l, hand) in board.shoupai.iter().enumerate() {
                if l != own {
                    let hidden = hand.bingpai.iter().chain(&hand.zimo).all(|p| p == "_");
                    assert!(hidden, "seed {seed}: {hand:?}");
                }
            }
        }
    }

    #[test]
    fn every_match_finishes_without_showing_the_other_hands() {
        for seed in 0..100 {
            assert_others_hidden(seed, &play(seed, |_, replies| pass(replies)));
        }
    }

    #[test]
    fn a_reply_that_is_not_allowed_leaves_the_match_as_it_was() {
        let mut table = Table::new(Seed(0));
        let first = table.step(None).unwrap();
        let unreadable = Reply::Dapai {
            dapai: "z8".to_string(),
        };
        assert!(matches!(
            table.step(Some(unreadable)),
            Err(TableError::Parse(_))
        ));
        assert_eq!(
            table.step(Some(Reply::Hule { hule: Dash::Dash })),
            Err(TableError::Step(StepError::InvalidReply))
        );
        assert!(table.step(Some(pass(&first.replies))).is_ok());
    }

    #[test]
    fn a_step_without_the_awaited_reply_is_an_error() {
        let mut table = Table::new(Seed(0));
        let first = table.step(None).unwrap();
        assert_eq!(
            table.step(None),
            Err(TableError::Step(StepError::InvalidReply))
        );
        assert!(table.step(Some(pass(&first.replies))).is_ok());
    }

    #[test]
    fn the_same_seed_and_replies_give_the_same_match() {
        let pass = |_, replies: &[Reply]| pass(replies);
        assert_eq!(play(1, pass), play(1, pass));
    }

    /// 鳴き・リーチ・和了も選んで、一覧の返答がどれも通ることを見る。
    #[test]
    fn every_offered_reply_is_accepted() {
        for seed in 0..100 {
            play(seed, |step, replies| {
                replies[(seed as usize + step * 7) % replies.len()].clone()
            });
        }
    }
}
