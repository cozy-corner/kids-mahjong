//! 対局の進行。

mod dapai;
mod fulou;
mod gang;
mod hule;
mod ju;
mod kaiju;
mod last;
mod pingju;
mod qipai;
mod zimo;

use std::fmt;
use std::mem;

use crate::hule::Jicun;
use crate::message::{Message, Reply};
use crate::rng::{Rng, Seed};
use crate::rule::Rule;
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::{Jushu, Round, Seating};
use crate::shan::Shan;

/// 通知を受け取って返答する席。CPU は即座に `Response::Reply` を返し、人間は `Response::Pending` を返して `Game::step` の引数で返答する。
pub trait Player {
    /// 通知を受け取る。開局・配牌・和了・流局・終局の通知への返答は、`Reply::None` だけが許される。許されない返答を返すと、`Game::step` が panic する。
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

/// 発声。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Utterance {
    /// チー。
    Chi,
    /// ポン。
    Peng,
    /// カン。
    Gang,
    /// リーチ。
    Lizhi,
    /// ロン。
    Rong,
    /// ツモ。
    Zimo,
}

/// `Game::step` の結果。
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// 前の `step` の後に各席へ届けた通知を、届けた順に全席ぶん並べたもの。
    pub delivered: Vec<(PlayerId, Message)>,
    /// 前の `step` の後の発声を、発した順に並べたもの。`delivered` の、その手の通知より先に発する。
    /// 複数の手が進んだ `step` では、どの通知の前かは分からない。
    pub utterances: Vec<(Wind, Utterance)>,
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

/// 局の進行の状態。返答を待つ状態は、その状態の通知を届けた直後の値で、返答を受けて次の状態になる。
enum Status {
    Start,
    Kaiju,
    Qipai(ju::Ju),
    Zimo(zimo::Zimo),
    Dapai(dapai::Dapai),
    Fulou(fulou::Fulou),
    Gang(gang::Gang),
    Hule(hule::Hule),
    Pingju(pingju::Pingju),
    Jieju,
    Finished,
}

impl Status {
    /// 今の状態で、席 `id` の返答 `reply` が許されるか。
    fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        match self {
            Status::Start | Status::Finished => false,
            Status::Kaiju | Status::Qipai(_) | Status::Jieju => reply == Reply::None,
            Status::Zimo(state) => state.is_valid(shared, id, reply),
            Status::Dapai(state) => state.is_valid(shared, id, reply),
            Status::Fulou(state) => state.is_valid(shared, id, reply),
            Status::Gang(state) => state.is_valid(shared, id, reply),
            Status::Hule(state) => state.is_valid(reply),
            Status::Pingju(state) => state.is_valid(reply),
        }
    }

    /// 返答が揃った状態から、次の状態へ進む。
    fn next(self, shared: &mut Shared) -> Status {
        match self {
            Status::Start => kaiju::kaiju(shared),
            Status::Kaiju => qipai::qipai(shared),
            Status::Qipai(ju) => zimo::zimo(ju, Wind::East, shared),
            Status::Zimo(state) => state.next(shared),
            Status::Dapai(state) => state.next(shared),
            Status::Fulou(state) => state.next(shared),
            Status::Gang(state) => state.next(shared),
            Status::Hule(state) => state.next(shared),
            Status::Pingju(state) => state.next(shared),
            Status::Jieju => Status::Finished,
            Status::Finished => Status::Finished,
        }
    }
}

/// 状態が変わっても続く、対局の持ち物。
struct Shared {
    rule: Rule,
    rng: Rng,
    players: Players<Box<dyn Player>>,
    qijia: PlayerId,
    max_jushu: u8,
    defen: Players<i32>,
    round: Round,
    reply: Players<Reply>,
    waiting: Vec<PlayerId>,
    delivered: Vec<(PlayerId, Message)>,
    utterances: Vec<(Wind, Utterance)>,
    #[cfg(test)]
    next_shan: Option<Shan>,
}

impl Shared {
    #[cfg(test)]
    fn new_shan(&mut self) -> Shan {
        let injected = self.next_shan.take();
        injected.unwrap_or_else(|| Shan::new(&self.rule, &mut self.rng))
    }

    #[cfg(not(test))]
    fn new_shan(&mut self) -> Shan {
        Shan::new(&self.rule, &mut self.rng)
    }

    /// `status` の返答を待つ通知を届ける。
    fn call_players(&mut self, status: &Status, messages: Vec<(PlayerId, Message)>) {
        self.reply = Players::from([Reply::None; 4]);
        self.waiting.clear();
        for (id, message) in messages {
            self.delivered.push((id, message.clone()));
            match self.players[id].action(&message) {
                Response::Reply(reply) => {
                    assert!(
                        status.is_valid(self, id, reply),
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

    fn say(&mut self, wind: Wind, utterance: Utterance) {
        self.utterances.push((wind, utterance));
    }

    fn pay(&mut self, seating: &Seating, fenpei: Seats<i32>) {
        for wind in Wind::ALL {
            self.defen[seating.player_id(wind)] += fenpei[wind];
        }
    }
}

/// 4席の卓で進む対局。1手ずつ `step` で進め、人間の返答が要るときは待ち状態で止まる。
pub struct Game {
    shared: Shared,
    status: Status,
}

impl Game {
    /// 対局を作る。起家と山は `seed` で決まる。
    pub fn new(rule: Rule, seed: Seed, players: Players<Box<dyn Player>>) -> Game {
        let mut rng = Rng::new(seed);
        let qijia = rng.choose(PlayerId::ALL);
        let defen = Players::from([rule.starting_defen.to_i32(); 4]);
        let max_jushu = last::initial_max_jushu(rule.game_length);
        Game {
            shared: Shared {
                rule,
                rng,
                players,
                qijia,
                max_jushu,
                defen,
                round: Round {
                    zhuangfeng: Wind::East,
                    jushu: Jushu::ALL[0],
                    jicun: Jicun::default(),
                },
                reply: Players::from([Reply::None; 4]),
                waiting: Vec::new(),
                delivered: Vec::new(),
                utterances: Vec::new(),
                #[cfg(test)]
                next_shan: None,
            },
            status: Status::Start,
        }
    }

    /// 全席の返答が揃うまで、またはどれかが `Response::Pending` を返すまで進める。
    /// `reply` は、待っている席の返答。許されない返答なら `Err(StepError::InvalidReply)` を返し、状態を変えない。
    pub fn step(&mut self, reply: Option<(PlayerId, Reply)>) -> Result<Step, StepError> {
        if let Some((id, reply)) = reply {
            if !self.shared.waiting.contains(&id) || !self.status.is_valid(&self.shared, id, reply)
            {
                return Err(StepError::InvalidReply);
            }
            self.shared.reply[id] = reply;
            self.shared.waiting.retain(|&waiting| waiting != id);
        }
        while self.shared.waiting.is_empty() && !matches!(self.status, Status::Finished) {
            let status = mem::replace(&mut self.status, Status::Finished);
            self.status = status.next(&mut self.shared);
        }
        let state = if matches!(self.status, Status::Finished) {
            State::Finished
        } else {
            State::Waiting(self.shared.waiting.clone())
        };
        Ok(Step {
            delivered: std::mem::take(&mut self.shared.delivered),
            utterances: mem::take(&mut self.shared.utterances),
            state,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::{Diyizimo, NGang, NengRong};
    use crate::fulou::{FulouMianzi, Gang, Relative};
    use crate::game::{Player, Response, State, Step, StepError, Utterance};
    use crate::hule::Jicun;
    use crate::hupai::HupaiName;
    use crate::hupai::{Haidi, Tianhu};
    use crate::message::testing::{fulou_mianzi, gang_of};
    use crate::message::{Hule, PingjuKind, Zimo as ZimoMessage};
    use crate::pai::Pai;
    use crate::rng::Seed;
    use crate::rule::Lianzhuang;
    use crate::rule::{GameLength, Rule, SimultaneousWins};
    use crate::seat::Players;
    use crate::shoupai::Dapai;
    use crate::shoupai::DapaiFrom;
    use crate::shoupai::DapaiKind;
    use crate::shoupai::Shoupai;

    struct FnPlayer(Box<dyn FnMut(&Message) -> Response>);

    impl Player for FnPlayer {
        fn action(&mut self, msg: &Message) -> Response {
            (self.0)(msg)
        }
    }

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    /// `m123p4` のような表記を牌の列にする。
    fn pai_list(s: &str) -> Vec<Pai> {
        let mut suit = ' ';
        let mut out = Vec::new();
        for c in s.chars() {
            if "mpsz".contains(c) {
                suit = c;
            } else {
                out.push(pai(&format!("{suit}{c}")));
            }
        }
        out
    }

    /// 4席の配牌（表記）と、ツモ順の位置（0〜51が配牌、52からが配牌の後のツモ、122からが王牌）に置く牌を決めた山。残りの牌は並べ順に埋める。
    fn wall(shoupai: [&str; 4], placed: &[(usize, &str)]) -> Vec<Pai> {
        let mut deck: Vec<Pai> = Vec::new();
        for suit in ["m", "p", "s"] {
            for n in 1..=9 {
                for i in 0..4 {
                    let n = if n == 5 && i == 0 { 0 } else { n };
                    deck.push(pai(&format!("{suit}{n}")));
                }
            }
        }
        for n in 1..=7 {
            for _ in 0..4 {
                deck.push(pai(&format!("z{n}")));
            }
        }
        let mut slots: Vec<Option<Pai>> = vec![None; 136];
        let mut place = |slots: &mut Vec<Option<Pai>>, index: usize, t: Pai| {
            let at = deck.iter().position(|&d| d == t).unwrap();
            deck.remove(at);
            slots[index] = Some(t);
        };
        for (seat, seat_shoupai) in shoupai.iter().enumerate() {
            for (i, t) in pai_list(seat_shoupai).into_iter().enumerate() {
                place(&mut slots, seat * 13 + i, t);
            }
        }
        for &(index, t) in placed {
            place(&mut slots, index, pai(t));
        }
        let mut rest = deck.into_iter();
        slots
            .into_iter()
            .map(|slot| slot.unwrap_or_else(|| rest.next().unwrap()))
            .collect()
    }

    fn tsumogiri(msg: &Message) -> Response {
        match msg {
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => match zimo.pai {
                Some(pai) => Response::Reply(Reply::Dapai(
                    Dapai {
                        pai,
                        from: DapaiFrom::Drawn,
                    },
                    DapaiKind::Normal,
                )),
                None => Response::Reply(Reply::None),
            },
            _ => Response::Reply(Reply::None),
        }
    }

    type Behavior = Box<dyn FnMut(&Message) -> Response>;

    fn cpu() -> Behavior {
        Box::new(tsumogiri)
    }

    fn game(wall: Vec<Pai>, behaviors: [Behavior; 4]) -> Game {
        game_with(Rule::default(), wall, behaviors)
    }

    /// 1局が終わって次の局の配牌が届いた状態。各席は、次の配牌への返答を保留する。
    fn is_next_round(state: &State) -> bool {
        matches!(state, State::Waiting(waiting) if waiting.len() == 4)
    }

    /// 2回目の配牌（次の局）で止まるように包む。
    fn stop_at_second_qipai(mut behavior: Behavior) -> Behavior {
        let mut n_qipai = 0;
        Box::new(move |msg| {
            if matches!(msg, Message::Qipai(_)) {
                n_qipai += 1;
                if n_qipai == 2 {
                    return Response::Pending;
                }
            }
            behavior(msg)
        })
    }

    fn game_with(rule: Rule, wall: Vec<Pai>, behaviors: [Behavior; 4]) -> Game {
        let players = Players::from(
            behaviors.map(|b| Box::new(FnPlayer(stop_at_second_qipai(b))) as Box<dyn Player>),
        );
        let mut game = Game::new(rule, Seed(0), players);
        game.shared.qijia = PlayerId::new(0).unwrap();
        game.shared.next_shan = Some(Shan::stacked(&game.shared.rule, wall));
        game
    }

    fn hules(delivered: &[(PlayerId, Message)]) -> Vec<Hule> {
        let mut seen = Vec::new();
        for (id, message) in delivered {
            if let Message::Hule(hule) = message
                && *id == PlayerId::new(0).unwrap()
            {
                seen.push(hule.clone());
            }
        }
        seen
    }

    fn run(game: &mut Game) -> Step {
        let step = game.step(None).unwrap();
        assert!(is_next_round(&step.state));
        step
    }

    const EAST: PlayerId = PlayerId::ALL[0];
    const SOUTH: PlayerId = PlayerId::ALL[1];

    /// 親の最初のツモで和了できる配牌と山。
    fn tianhu_wall() -> Vec<Pai> {
        wall(["m123456p123s789z1", "", "", ""], &[(52, "z1")])
    }

    /// 天和: 親が最初のツモで和了する。
    #[test]
    fn tianhu_ends_the_round_with_a_win_by_the_dealer() {
        let hule_on_zimo: Behavior = Box::new(|msg| match msg {
            Message::Zimo(zimo) if zimo.pai.is_some() => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        });
        let mut game = game(tianhu_wall(), [hule_on_zimo, cpu(), cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::East, Utterance::Zimo)]);
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::East);
        assert_eq!(wins[0].baojia, None);
        let fenpei = wins[0].result.fenpei;
        assert_eq!(Wind::ALL.map(|w| fenpei[w]).iter().sum::<i32>(), 0);
        assert_eq!(game.shared.defen[EAST], 25000 + fenpei[Wind::East]);
    }

    /// 一局戦は、親が和了すると連荘せず、終局する。
    #[test]
    fn a_win_ends_a_one_round_match() {
        let hule_on_zimo: Behavior = Box::new(|msg| match msg {
            Message::Zimo(zimo) if zimo.pai.is_some() => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        });
        let rule = Rule {
            game_length: GameLength::OneRound,
            ..Rule::default()
        };
        let mut game = game_with(rule, tianhu_wall(), [hule_on_zimo, cpu(), cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Finished);
        let jieju: Vec<_> = step
            .delivered
            .iter()
            .filter(|(_, message)| matches!(message, Message::Jieju(_)))
            .collect();
        assert_eq!(jieju.len(), 4);
    }

    /// 終局の通知にも、全席の返答が揃うまで終局しない。
    #[test]
    fn the_match_ends_after_every_seat_replies_to_the_final_notice() {
        let hule_on_zimo: Behavior = Box::new(|msg| match msg {
            Message::Zimo(zimo) if zimo.pai.is_some() => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        });
        let south: Behavior = Box::new(|msg| match msg {
            Message::Jieju(_) => Response::Pending,
            _ => Response::Reply(Reply::None),
        });
        let rule = Rule {
            game_length: GameLength::OneRound,
            ..Rule::default()
        };
        let mut game = game_with(rule, tianhu_wall(), [hule_on_zimo, south, cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![SOUTH]));
        assert_eq!(
            game.step(Some((SOUTH, Reply::Hule))),
            Err(StepError::InvalidReply)
        );
        let step = game.step(Some((SOUTH, Reply::None))).unwrap();
        assert_eq!(step.state, State::Finished);
    }

    /// 白のポンで聴牌している配牌。p1・p4 を待つ。
    const WAITS_P1_P4: &str = "m123456z555p23s11";

    fn wins_on_dapai() -> Behavior {
        Box::new(|msg| match msg {
            Message::Dapai(_) => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        })
    }

    /// ロン: 親の打牌を、聴牌した南家がロンする。
    #[test]
    fn ron_pays_from_the_discarder_to_the_winner() {
        let wall = wall(["", WAITS_P1_P4, "", ""], &[(52, "p4")]);
        let mut game = game(wall, [cpu(), wins_on_dapai(), cpu(), cpu()]);
        let delivered = run(&mut game).delivered;
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(wins[0].baojia, Some(Wind::East));
        let fenpei = wins[0].result.fenpei;
        assert!(fenpei[Wind::South] > 0 && fenpei[Wind::East] < 0);
        assert_eq!(game.shared.defen[SOUTH], 25000 + fenpei[Wind::South]);
    }

    /// 見逃し: ロンを見逃した席は、自分の打牌までは、同じ待ちの別の打牌にもロンできない。
    #[test]
    fn a_missed_ron_makes_the_seat_furiten() {
        let wall = wall(["", "", "", WAITS_P1_P4], &[(52, "p4"), (53, "p1")]);
        let north: Behavior = Box::new(|msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("p1") => Response::Pending,
            _ => tsumogiri(msg),
        });
        let north_id = PlayerId::new(3).unwrap();
        let mut game = game(wall, [cpu(), cpu(), cpu(), north]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![north_id]));
        assert_eq!(
            game.step(Some((north_id, Reply::Hule))),
            Err(StepError::InvalidReply)
        );
        let step = game.step(Some((north_id, Reply::None))).unwrap();
        assert!(is_next_round(&step.state));
        assert!(hules(&step.delivered).is_empty());
    }

    /// リーチ宣言牌へのロン: リーチ棒は出ず、リーチ者の持ち点は引かれない。
    #[test]
    fn ron_on_the_lizhi_declaration_tile_keeps_the_stick() {
        let east: Behavior = Box::new(|msg| match msg {
            Message::Zimo(ZimoMessage { pai: Some(pai), .. }) => Response::Reply(Reply::Dapai(
                Dapai {
                    pai: *pai,
                    from: DapaiFrom::Drawn,
                },
                DapaiKind::Lizhi,
            )),
            _ => Response::Reply(Reply::None),
        });
        let shoupai = ["m123456p123s789z1", "m123456p123z555z2", "", ""];
        let wall = wall(shoupai, &[(52, "z2")]);
        let mut game = game(wall, [east, wins_on_dapai(), cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(
            utterances,
            [
                (Wind::East, Utterance::Lizhi),
                (Wind::South, Utterance::Rong)
            ]
        );
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
        let fenpei = wins[0].result.fenpei;
        assert_eq!(game.shared.defen[EAST], 25000 + fenpei[Wind::East]);
    }

    /// 最後の打牌（南家の70回目のツモ切り）を、西家が止めて待つ。西家は z5 と m9 のシャンポン待ち。
    fn game_at_last_dapai() -> Game {
        let shoupai = ["", "", "m123p456s789z55m99", ""];
        let wall = wall(
            shoupai,
            &[(121, "z5"), (122, "m9"), (123, "m9"), (124, "z5")],
        );
        let mut n_zimo = 0;
        let west: Behavior = Box::new(move |msg| {
            if matches!(msg, Message::Zimo(_)) {
                n_zimo += 1;
            }
            match msg {
                Message::Dapai(dapai) if n_zimo == 70 && dapai.menfeng == Wind::South => {
                    Response::Pending
                }
                _ => tsumogiri(msg),
            }
        });
        game(wall, [cpu(), cpu(), west, cpu()])
    }

    /// 山が尽きた打牌には、チー・ポン・カンができない。
    #[test]
    fn no_call_is_allowed_on_the_last_discard() {
        let mut game = game_at_last_dapai();
        let west = PlayerId::new(2).unwrap();
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![west]));
        let peng = FulouMianzi::Peng(
            crate::fulou::Peng::new([pai("z5"); 2], pai("z5"), Relative::Prev).unwrap(),
        );
        assert_eq!(
            game.step(Some((west, Reply::Fulou(peng)))),
            Err(StepError::InvalidReply)
        );
        let step = game.step(Some((west, Reply::None))).unwrap();
        assert!(is_next_round(&step.state));
        assert!(hules(&step.delivered).is_empty());
    }

    /// 山が尽きた打牌でも、ロンはできる（河底撈魚）。
    #[test]
    fn ron_is_allowed_on_the_last_discard() {
        let mut game = game_at_last_dapai();
        let west = PlayerId::new(2).unwrap();
        game.step(None).unwrap();
        let step = game.step(Some((west, Reply::Hule))).unwrap();
        assert!(is_next_round(&step.state));
        let wins = hules(&step.delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::West);
        assert_eq!(wins[0].baojia, Some(Wind::South));
    }

    fn messages_for(delivered: &[(PlayerId, Message)], id: PlayerId) -> Vec<&Message> {
        delivered
            .iter()
            .filter(|(to, _)| *to == id)
            .map(|(_, message)| message)
            .collect()
    }

    /// ポン: 南家が親の打牌をポンして、打牌する。
    #[test]
    fn peng_passes_the_turn_to_the_caller_who_discards() {
        let wall = wall(["", "m22p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let peng = FulouMianzi::Peng(
            crate::fulou::Peng::new([pai("m2"); 2], pai("m2"), Relative::Prev).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("m2") => {
                Response::Reply(Reply::Fulou(peng))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Dapai {
                    pai: pai("z6"),
                    from: DapaiFrom::Hand,
                },
                DapaiKind::Normal,
            )),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::South, Utterance::Peng)]);
        let seen = messages_for(&delivered, EAST);
        let fulou = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(f) if f.menfeng == Wind::South))
            .unwrap();
        assert!(matches!(seen[fulou - 1], Message::Dapai(d) if d.menfeng == Wind::East));
        assert!(matches!(seen[fulou + 1], Message::Dapai(d) if d.menfeng == Wind::South));
        assert!(matches!(seen[fulou + 2], Message::Zimo(z) if z.menfeng == Wind::West));
    }

    /// 暗槓: カンドラが開き、嶺上牌をツモる。
    #[test]
    fn angang_opens_a_gang_baopai_and_draws_from_the_dead_wall() {
        let wall = wall(["z111m123456p123s5", "", "", ""], &[(52, "z1")]);
        let angang = Gang::Angang(crate::fulou::Angang::new([pai("z1"); 4]).unwrap());
        let east: Behavior = Box::new(move |msg| match msg {
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            }) if *drawn == pai("z1") => Response::Reply(Reply::Gang(angang)),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [east, cpu(), cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::East, Utterance::Gang)]);
        let seen = messages_for(&delivered, EAST);
        let gang = seen
            .iter()
            .position(|m| matches!(m, Message::Gang(_)))
            .unwrap();
        assert!(matches!(seen[gang + 1], Message::Kaigang(_)));
        assert!(matches!(seen[gang + 2], Message::Gangzimo(z) if z.menfeng == Wind::East));
    }

    /// 搶槓: 加槓に、待っている北家がロンする。嶺上牌はツモられない。
    #[test]
    fn a_jiagang_can_be_robbed() {
        let wall = wall(
            ["", "m22p456s789z55m99z6", "", "m13p456s789z666z22"],
            &[(52, "m2"), (56, "m2")],
        );
        let peng = FulouMianzi::Peng(
            crate::fulou::Peng::new([pai("m2"); 2], pai("m2"), Relative::Prev).unwrap(),
        );
        let jiagang = Gang::Jiagang(
            crate::fulou::Jiagang::new(
                crate::fulou::Peng::new([pai("m2"); 2], pai("m2"), Relative::Prev).unwrap(),
                pai("m2"),
            )
            .unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("m2") => {
                Response::Reply(Reply::Fulou(peng))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Dapai {
                    pai: pai("z6"),
                    from: DapaiFrom::Hand,
                },
                DapaiKind::Normal,
            )),
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            }) if *drawn == pai("m2") => Response::Reply(Reply::Gang(jiagang)),
            _ => tsumogiri(msg),
        });
        let north: Behavior = Box::new(|msg| match msg {
            Message::Gang(_) => Response::Reply(Reply::Hule),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), north]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(
            utterances,
            [
                (Wind::South, Utterance::Peng),
                (Wind::South, Utterance::Gang),
                (Wind::North, Utterance::Rong)
            ]
        );
        let seen = messages_for(&delivered, EAST);
        assert!(!seen.iter().any(|m| matches!(m, Message::Gangzimo(_))));
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::North);
        assert_eq!(wins[0].baojia, Some(Wind::South));
    }

    fn pending_on_own_zimo() -> Behavior {
        let mut asked = false;
        Box::new(move |msg| match msg {
            Message::Zimo(ZimoMessage { pai: Some(_), .. }) if !asked => {
                asked = true;
                Response::Pending
            }
            _ => tsumogiri(msg),
        })
    }

    /// 人間がツモ番で返答するまで待ち、許されない打牌は退け、手の内の牌で進む。
    #[test]
    fn a_human_discards_after_the_draw() {
        let west = PlayerId::new(2).unwrap();
        let mut game = game(
            wall(["", "", "m123456789p123z1", ""], &[]),
            [cpu(), cpu(), pending_on_own_zimo(), cpu()],
        );
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![west]));
        let drawn = step
            .delivered
            .iter()
            .find_map(|(id, message)| match message {
                Message::Zimo(ZimoMessage { pai: Some(pai), .. }) if *id == west => Some(*pai),
                _ => None,
            })
            .unwrap();
        let absent = Dapai {
            pai: pai("z7"),
            from: DapaiFrom::Hand,
        };
        assert_eq!(
            game.step(Some((west, Reply::Dapai(absent, DapaiKind::Normal)))),
            Err(StepError::InvalidReply)
        );
        assert_ne!(drawn, pai("m1"));
        let not_drawn = Dapai {
            pai: pai("m1"),
            from: DapaiFrom::Drawn,
        };
        assert_eq!(
            game.step(Some((west, Reply::Dapai(not_drawn, DapaiKind::Normal)))),
            Err(StepError::InvalidReply)
        );
        let dapai = Dapai {
            pai: drawn,
            from: DapaiFrom::Drawn,
        };
        let step = game
            .step(Some((west, Reply::Dapai(dapai, DapaiKind::Normal))))
            .unwrap();
        assert!(is_next_round(&step.state));
    }

    /// 荒牌平局: 聴牌の1人が、ノーテンの3人から1000点ずつ受け取る。
    #[test]
    fn exhaustive_draw_moves_the_noten_penalty() {
        let noten = "m1379p1379s1379z1";
        let wall = wall(["m123456p123s789z1", noten, noten, noten], &[]);
        let mut game = game(wall, [cpu(), cpu(), cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert!(utterances.is_empty());
        let pingju = delivered
            .iter()
            .find_map(|(_, message)| match message {
                Message::Pingju(pingju) => Some(pingju.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(pingju.kind, PingjuKind::Exhaustive);
        assert!(pingju.shoupai[Wind::East].is_some());
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [3000, -1000, -1000, -1000]
        );
        assert_eq!(game.shared.defen[EAST], 28000);
        assert_eq!(game.shared.round.jicun.changbang, 1);
    }

    /// ノーテン宣言ありでは、最後の打牌をした席も、倒牌を宣言できる。
    #[test]
    fn the_last_discarder_can_declare_tenpai() {
        let rule = Rule {
            noten_declaration: true,
            ..Rule::default()
        };
        let south_shoupai = "m123456p123s789z1";
        let wall = wall(["", south_shoupai, "", ""], &[]);
        let mut n_zimo = 0;
        let south: Behavior = Box::new(move |msg| {
            if matches!(msg, Message::Zimo(_)) {
                n_zimo += 1;
            }
            match msg {
                Message::Dapai(dapai) if n_zimo == 70 && dapai.menfeng == Wind::South => {
                    Response::Pending
                }
                _ => tsumogiri(msg),
            }
        });
        let mut game = game_with(rule, wall, [cpu(), south, cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![SOUTH]));
        let step = game.step(Some((SOUTH, Reply::Daopai))).unwrap();
        assert!(is_next_round(&step.state));
        let pingju = step
            .delivered
            .iter()
            .find_map(|(_, message)| match message {
                Message::Pingju(pingju) => Some(pingju.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [-1000, 3000, -1000, -1000]
        );
    }

    fn two_hule_wall() -> Vec<Pai> {
        wall(["", WAITS_P1_P4, "m123456p23s11z666", ""], &[(52, "p4")])
    }

    fn with_jicun(mut game: Game) -> Game {
        game.shared.round.jicun = Jicun {
            changbang: 1,
            lizhibang: 1,
        };
        game
    }

    /// ダブロン: 2人が和了し、積み棒と供託は1人目だけが受け取る。
    #[test]
    fn a_double_ron_gives_the_jicun_to_the_first_winner_only() {
        let mut game = with_jicun(game(
            two_hule_wall(),
            [cpu(), wins_on_dapai(), wins_on_dapai(), cpu()],
        ));
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(
            utterances,
            [
                (Wind::South, Utterance::Rong),
                (Wind::West, Utterance::Rong)
            ]
        );
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 2);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(wins[1].menfeng, Wind::West);
        let first = wins[0].result.fenpei[Wind::South];
        let second = wins[1].result.fenpei[Wind::West];
        assert_eq!(first - second, 1000 + 300);
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
    }

    /// ダブロンの発声は、1人目の和了の通知と同じ `step` で、全員ぶん返る。
    #[test]
    fn a_double_ron_is_called_before_the_first_win_is_answered() {
        let dealer: Behavior = Box::new(|msg| match msg {
            Message::Hule(_) => Response::Pending,
            _ => tsumogiri(msg),
        });
        let mut game = game(
            two_hule_wall(),
            [dealer, wins_on_dapai(), wins_on_dapai(), cpu()],
        );
        let step = game.step(None).unwrap();
        assert_eq!(hules(&step.delivered).len(), 1);
        assert_eq!(
            step.utterances,
            [
                (Wind::South, Utterance::Rong),
                (Wind::West, Utterance::Rong)
            ]
        );
        let step = game.step(Some((EAST, Reply::None))).unwrap();
        assert_eq!(hules(&step.delivered).len(), 1);
        assert!(step.utterances.is_empty());
    }

    /// 頭ハネ: 同時にロンが重なっても、打牌した席に近い1人だけが和了する。
    #[test]
    fn head_bump_lets_only_the_nearest_winner_win() {
        let rule = Rule {
            simultaneous_wins: SimultaneousWins::HeadBump,
            ..Rule::default()
        };
        let mut game = game_with(
            rule,
            two_hule_wall(),
            [cpu(), wins_on_dapai(), wins_on_dapai(), cpu()],
        );
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::South, Utterance::Rong)]);
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
    }

    fn east_lizhi_then_zimo() -> Behavior {
        let mut turns = 0;
        Box::new(move |msg| match msg {
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            }) => {
                turns += 1;
                if turns == 1 {
                    Response::Reply(Reply::Dapai(
                        Dapai {
                            pai: *drawn,
                            from: DapaiFrom::Drawn,
                        },
                        DapaiKind::Lizhi,
                    ))
                } else {
                    Response::Reply(Reply::Hule)
                }
            }
            _ => Response::Reply(Reply::None),
        })
    }

    /// ダブルリーチと一発: 最初のツモ番のリーチを、次の自分のツモ番までに和了する。立直棒は和了者に戻る。
    #[test]
    fn double_lizhi_and_yifa_are_scored() {
        let wall = wall(["m123456p123s789z1", "", "", ""], &[(52, "z2"), (56, "z1")]);
        let mut game = game(wall, [east_lizhi_then_zimo(), cpu(), cpu(), cpu()]);
        let wins = hules(&run(&mut game).delivered);
        assert_eq!(wins.len(), 1);
        let hupai: Vec<_> = wins[0].result.hupai.iter().map(|(y, _)| *y).collect();
        assert!(hupai.contains(&HupaiName::DoubleLizhi), "{hupai:?}");
        assert!(hupai.contains(&HupaiName::Yifa), "{hupai:?}");
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
    }

    /// リーチ後の見逃しは、自分の打牌をはさんでも、フリテンのまま。
    #[test]
    fn a_lizhi_seat_that_misses_a_ron_stays_furiten() {
        let south: Behavior = {
            let mut turns = 0;
            Box::new(move |msg| match msg {
                Message::Zimo(ZimoMessage {
                    pai: Some(drawn), ..
                }) => {
                    turns += 1;
                    Response::Reply(Reply::Dapai(
                        Dapai {
                            pai: *drawn,
                            from: DapaiFrom::Drawn,
                        },
                        if turns == 1 {
                            DapaiKind::Lizhi
                        } else {
                            DapaiKind::Normal
                        },
                    ))
                }
                Message::Dapai(dapai) if dapai.dapai.pai == pai("p1") => Response::Pending,
                _ => Response::Reply(Reply::None),
            })
        };
        let wall = wall(
            ["", WAITS_P1_P4, "", ""],
            &[(53, "z7"), (54, "p4"), (57, "z7"), (58, "p1")],
        );
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![SOUTH]));
        assert_eq!(
            game.step(Some((SOUTH, Reply::Hule))),
            Err(StepError::InvalidReply)
        );
    }

    fn daminggang_order(rule: Rule) -> Vec<&'static str> {
        let wall = wall(["", "m222p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let gang = FulouMianzi::Daminggang(
            crate::fulou::Daminggang::new([pai("m2"); 3], pai("m2"), Relative::Prev).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("m2") => {
                Response::Reply(Reply::Fulou(gang))
            }
            _ => tsumogiri(msg),
        });
        let mut game = game_with(rule, wall, [cpu(), south, cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::South, Utterance::Gang)]);
        let seen = messages_for(&delivered, EAST);
        let start = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(_)))
            .unwrap();
        seen[start..start + 4]
            .iter()
            .map(|m| match m {
                Message::Fulou(_) => "fulou",
                Message::Gangzimo(_) => "gangzimo",
                Message::Kaigang(_) => "kaigang",
                Message::Dapai(_) => "dapai",
                other => panic!("{other:?}"),
            })
            .collect()
    }

    /// カンドラ後乗せ: 大明槓のカンドラは、嶺上牌の次の打牌の前に開く。
    #[test]
    fn a_delayed_gang_baopai_opens_before_the_next_discard() {
        assert_eq!(
            daminggang_order(Rule::default()),
            ["fulou", "gangzimo", "kaigang", "dapai"]
        );
    }

    /// カンドラ後乗せなし: 大明槓のカンドラは、嶺上牌をツモる前に開く。
    #[test]
    fn an_immediate_gang_baopai_opens_before_the_lingshang_draw() {
        let rule = Rule {
            gang_baopai_delayed: false,
            ..Rule::default()
        };
        assert_eq!(
            daminggang_order(rule),
            ["fulou", "kaigang", "gangzimo", "dapai"]
        );
    }

    /// チー: 南家が親の打牌をチーして、打牌する。
    #[test]
    fn chi_passes_the_turn_to_the_caller_who_discards() {
        let wall = wall(["", "m13p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let numbered = |s: &str| crate::pai::Shupai::try_from(pai(s)).unwrap();
        let chi = FulouMianzi::Chi(
            crate::fulou::Chi::new(numbered("m2"), [numbered("m1"), numbered("m3")]).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("m2") => {
                Response::Reply(Reply::Fulou(chi))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Dapai {
                    pai: pai("z6"),
                    from: DapaiFrom::Hand,
                },
                DapaiKind::Normal,
            )),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(utterances, [(Wind::South, Utterance::Chi)]);
        let seen = messages_for(&delivered, EAST);
        let fulou = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(f) if f.menfeng == Wind::South))
            .unwrap();
        assert!(matches!(seen[fulou + 1], Message::Dapai(d) if d.menfeng == Wind::South));
    }

    fn pingju_in(delivered: &[(PlayerId, Message)]) -> crate::message::Pingju {
        delivered
            .iter()
            .find_map(|(_, message)| match message {
                Message::Pingju(pingju) => Some(pingju.clone()),
                _ => None,
            })
            .unwrap()
    }

    fn without_abortive_draws() -> Rule {
        Rule {
            abortive_draws: false,
            ..Rule::default()
        }
    }

    fn shown_seats(pingju: &crate::message::Pingju) -> Vec<Wind> {
        Wind::ALL
            .into_iter()
            .filter(|&wind| pingju.shoupai[wind].is_some())
            .collect()
    }

    /// 九種九牌の配牌。幺九牌が9種類ある。
    const NINE_KINDS: &str = "m19p19s19z123m2345";

    fn kyuushu_game(rule: Rule, shoupai: &str) -> Game {
        game_with(
            rule,
            wall([shoupai, "", "", ""], &[(52, "m7")]),
            [pending_on_own_zimo(), cpu(), cpu(), cpu()],
        )
    }

    /// 九種九牌: 第一ツモで、手牌を倒して流局を宣言する。
    #[test]
    fn kyuushu_kyuuhai_ends_the_round_as_no_game() {
        let mut game = kyuushu_game(Rule::default(), NINE_KINDS);
        game.step(None).unwrap();
        let step = game.step(Some((EAST, Reply::Daopai))).unwrap();
        assert!(is_next_round(&step.state));
        let pingju = pingju_in(&step.delivered);
        assert_eq!(pingju.kind, PingjuKind::KyuushuKyuuhai);
        assert_eq!(shown_seats(&pingju), [Wind::East]);
        assert_eq!(Wind::ALL.map(|w| pingju.fenpei[w]), [0; 4]);
        assert_eq!(game.shared.round.jicun.changbang, 1);
    }

    /// 幺九牌が8種類以下では、九種九牌を宣言できない。
    #[test]
    fn kyuushu_kyuuhai_needs_nine_kinds() {
        let mut game = kyuushu_game(Rule::default(), "m19p19s19z12m23456");
        game.step(None).unwrap();
        assert_eq!(
            game.step(Some((EAST, Reply::Daopai))),
            Err(StepError::InvalidReply)
        );
    }

    /// 途中流局なしでは、九種九牌を宣言できない。
    #[test]
    fn kyuushu_kyuuhai_is_not_allowed_without_abortive_draws() {
        let mut game = kyuushu_game(without_abortive_draws(), NINE_KINDS);
        game.step(None).unwrap();
        assert_eq!(
            game.step(Some((EAST, Reply::Daopai))),
            Err(StepError::InvalidReply)
        );
    }

    /// 四風連打の山。4人が第一ツモ巡で、東をツモ切りする。
    fn four_winds_wall() -> Vec<Pai> {
        wall(
            ["", "", "", ""],
            &[(52, "z1"), (53, "z1"), (54, "z1"), (55, "z1")],
        )
    }

    /// 四風連打: 第一ツモ巡で、4人が同じ風牌を捨てる。
    #[test]
    fn four_winds_ends_the_round_as_no_game() {
        let mut game = game(four_winds_wall(), [cpu(), cpu(), cpu(), cpu()]);
        let pingju = pingju_in(&run(&mut game).delivered);
        assert_eq!(pingju.kind, PingjuKind::FourWinds);
        assert!(shown_seats(&pingju).is_empty());
        assert_eq!(game.shared.round.jicun.changbang, 1);
    }

    /// 途中流局なしでは、4人が同じ風牌を捨てても、四風連打にならない。
    #[test]
    fn four_winds_does_not_happen_without_abortive_draws() {
        let mut game = game_with(
            without_abortive_draws(),
            four_winds_wall(),
            [cpu(), cpu(), cpu(), cpu()],
        );
        assert_ne!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::FourWinds
        );
    }

    /// 風牌が揃わなければ、四風連打にならない。
    #[test]
    fn four_winds_needs_the_same_wind() {
        let wall = wall(
            ["", "", "", ""],
            &[(52, "z1"), (53, "z1"), (54, "z1"), (55, "z2")],
        );
        let mut game = game(wall, [cpu(), cpu(), cpu(), cpu()]);
        assert_ne!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::FourWinds
        );
    }

    /// 最初のツモ番にリーチして、あとはツモ切りする。
    fn lizhi_then_tsumogiri() -> Behavior {
        let mut declared = false;
        Box::new(move |msg| match msg {
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            }) if !declared => {
                declared = true;
                Response::Reply(Reply::Dapai(
                    Dapai {
                        pai: *drawn,
                        from: DapaiFrom::Drawn,
                    },
                    DapaiKind::Lizhi,
                ))
            }
            _ => tsumogiri(msg),
        })
    }

    const DANQI_Z1: &str = "m123789p123s789z1";

    fn four_lizhi_wall() -> Vec<Pai> {
        wall([DANQI_Z1; 4], &[])
    }

    fn four_lizhi_players() -> [Behavior; 4] {
        [
            lizhi_then_tsumogiri(),
            lizhi_then_tsumogiri(),
            lizhi_then_tsumogiri(),
            lizhi_then_tsumogiri(),
        ]
    }

    /// 四家立直: 4人がリーチして、リーチ棒は出したまま流局する。
    #[test]
    fn four_lizhi_ends_the_round_as_no_game() {
        let mut game = game(four_lizhi_wall(), four_lizhi_players());
        let pingju = pingju_in(&run(&mut game).delivered);
        assert_eq!(pingju.kind, PingjuKind::FourLizhi);
        assert_eq!(shown_seats(&pingju), Wind::ALL);
        assert_eq!(game.shared.round.jicun.lizhibang, 4);
        assert_eq!(game.shared.defen[EAST], 24000);
    }

    /// 途中流局なしでは、4人がリーチしても、四家立直にならない。
    #[test]
    fn four_lizhi_does_not_happen_without_abortive_draws() {
        let mut game = game_with(
            without_abortive_draws(),
            four_lizhi_wall(),
            four_lizhi_players(),
        );
        assert_ne!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::FourLizhi
        );
    }

    /// 第一ツモで、その席の4枚目の風牌を暗槓する。
    fn angang_of(name: &str) -> Behavior {
        let kind = pai(name);
        let angang = Gang::Angang(crate::fulou::Angang::new([kind; 4]).unwrap());
        Box::new(move |msg| match msg {
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            }) if *drawn == kind => Response::Reply(Reply::Gang(angang)),
            _ => tsumogiri(msg),
        })
    }

    fn four_gang_wall() -> Vec<Pai> {
        let shoupai = [
            "z111m123789p123s9",
            "z222m123789p123s9",
            "z333m123789p123s9",
            "z444m123789p123s9",
        ];
        wall(shoupai, &[(52, "z1"), (53, "z2"), (54, "z3"), (55, "z4")])
    }

    fn four_gang_players() -> [Behavior; 4] {
        [
            angang_of("z1"),
            angang_of("z2"),
            angang_of("z3"),
            angang_of("z4"),
        ]
    }

    /// 四開槓: 4人が1つずつ槓して、4つ目の槓のあとの打牌で流局する。
    #[test]
    fn four_gangs_by_different_seats_end_the_round_as_no_game() {
        let mut game = game(four_gang_wall(), four_gang_players());
        let pingju = pingju_in(&run(&mut game).delivered);
        assert_eq!(pingju.kind, PingjuKind::FourGang);
        assert!(shown_seats(&pingju).is_empty());
    }

    /// 途中流局なしでは、四開槓にならない。
    #[test]
    fn four_gangs_do_not_happen_without_abortive_draws() {
        let mut game = game_with(
            without_abortive_draws(),
            four_gang_wall(),
            four_gang_players(),
        );
        assert_ne!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::FourGang
        );
    }

    /// 風牌をツモるたびに暗槓する。
    fn angang_of_every_wind() -> Behavior {
        Box::new(|msg| match msg {
            Message::Zimo(ZimoMessage {
                pai: Some(drawn), ..
            })
            | Message::Gangzimo(ZimoMessage {
                pai: Some(drawn), ..
            }) if (1..=4).any(|n| *drawn == pai(&format!("z{n}"))) => {
                let angang = crate::fulou::Angang::new([*drawn; 4]).unwrap();
                Response::Reply(Reply::Gang(Gang::Angang(angang)))
            }
            _ => tsumogiri(msg),
        })
    }

    /// 四槓子の可能性: 1人が4つの槓をしても、四開槓にならない。
    #[test]
    fn four_gangs_by_one_seat_do_not_end_the_round() {
        let wall = wall(
            ["z111z222z333z444m1", "", "", ""],
            &[(52, "z1"), (135, "z2"), (134, "z3"), (133, "z4")],
        );
        let mut game = game(wall, [angang_of_every_wind(), cpu(), cpu(), cpu()]);
        let delivered = run(&mut game).delivered;
        let mianzi = messages_for(&delivered, EAST)
            .into_iter()
            .filter(|m| matches!(m, Message::Gang(gang) if gang.menfeng == Wind::East))
            .count();
        assert_eq!(mianzi, 4);
        assert_ne!(pingju_in(&delivered).kind, PingjuKind::FourGang);
    }

    /// 三家和: 3人が同じ打牌にロンすると、和了せずに流局する。
    #[test]
    fn triple_ron_ends_the_round_as_no_game() {
        let shoupai = ["", WAITS_P1_P4, "m123456p23s11z666", "m123456p23z11z777"];
        let mut game = game(
            wall(shoupai, &[(52, "p4")]),
            [cpu(), wins_on_dapai(), wins_on_dapai(), wins_on_dapai()],
        );
        let Step {
            delivered,
            utterances,
            ..
        } = run(&mut game);
        assert_eq!(
            utterances,
            [Wind::South, Wind::West, Wind::North].map(|w| (w, Utterance::Rong))
        );
        assert!(hules(&delivered).is_empty());
        let pingju = pingju_in(&delivered);
        assert_eq!(pingju.kind, PingjuKind::TripleRong);
        assert_eq!(shown_seats(&pingju), [Wind::South, Wind::West, Wind::North]);
        assert_eq!(game.shared.defen[EAST], 25000);
        assert_eq!(game.shared.round.jicun.changbang, 1);
    }

    /// 三家和は、途中流局なしでも、ダブロンまでのルールなら流局になる。
    #[test]
    fn triple_ron_ends_the_round_even_without_abortive_draws() {
        let shoupai = ["", WAITS_P1_P4, "m123456p23s11z666", "m123456p23z11z777"];
        let mut game = game_with(
            without_abortive_draws(),
            wall(shoupai, &[(52, "p4")]),
            [cpu(), wins_on_dapai(), wins_on_dapai(), wins_on_dapai()],
        );
        assert_eq!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::TripleRong
        );
    }

    const YAOJIU_DRAWS: [&str; 18] = [
        "z5", "z6", "z7", "z5", "z6", "z7", "z5", "z6", "z7", "z5", "z6", "z7", "m1", "m9", "p1",
        "p9", "s1", "s9",
    ];

    /// `seat`（配牌後のツモ順の0〜3）の席が、すべてのツモ牌を幺九牌にする山。
    fn yaojiu_draws_wall(seat: usize) -> Vec<Pai> {
        let placed: Vec<(usize, &str)> = YAOJIU_DRAWS
            .iter()
            .enumerate()
            .map(|(turn, &name)| (52 + seat + 4 * turn, name))
            .collect();
        wall(["", "", "", ""], &placed)
    }

    /// 流し満貫: 親の捨て牌がすべて幺九牌で、鳴かれなかった。
    #[test]
    fn nagashi_mangan_of_the_dealer_pays_twelve_thousand() {
        let mut game = game(yaojiu_draws_wall(0), [cpu(), cpu(), cpu(), cpu()]);
        let pingju = pingju_in(&run(&mut game).delivered);
        assert_eq!(pingju.kind, PingjuKind::NagashiMangan);
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [12000, -4000, -4000, -4000]
        );
        assert_eq!(game.shared.defen[EAST], 37000);
    }

    /// 流し満貫: 子は、親から4000、ほかの子から2000ずつ受け取る。
    #[test]
    fn nagashi_mangan_of_a_non_dealer_pays_from_the_others() {
        let mut game = game(yaojiu_draws_wall(1), [cpu(), cpu(), cpu(), cpu()]);
        let pingju = pingju_in(&run(&mut game).delivered);
        assert_eq!(pingju.kind, PingjuKind::NagashiMangan);
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [-4000, 8000, -2000, -2000]
        );
    }

    /// 流し満貫なしでは、幺九牌だけを捨てても、荒牌平局になる。
    #[test]
    fn nagashi_mangan_is_not_scored_when_the_rule_is_off() {
        let rule = Rule {
            nagashi_mangan: false,
            ..Rule::default()
        };
        let mut game = game_with(rule, yaojiu_draws_wall(0), [cpu(), cpu(), cpu(), cpu()]);
        assert_eq!(
            pingju_in(&run(&mut game).delivered).kind,
            PingjuKind::Exhaustive
        );
    }

    /// 捨て牌を鳴かれると、ほかの捨て牌がすべて幺九牌でも、流し満貫にならない。
    #[test]
    fn a_called_discard_cancels_nagashi_mangan() {
        let draws = [
            "z5", "z6", "z6", "z6", "z7", "z7", "z7", "z7", "m1", "m1", "m1", "m1", "p1", "p1",
            "p1", "p1", "p9", "p9",
        ];
        // 南家がポンして1回ツモを飛ばすので、親の2回目からのツモは、3つ先から4つおきになる。
        let placed: Vec<(usize, &str)> = draws
            .iter()
            .enumerate()
            .map(|(turn, &name)| (if turn == 0 { 52 } else { 51 + 4 * turn }, name))
            .collect();
        let wall = wall(["", "m22p456s789z55m99z6", "", ""], &placed);
        let peng = FulouMianzi::Peng(
            crate::fulou::Peng::new([pai("z5"); 2], pai("z5"), Relative::Prev).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.dapai.pai == pai("z5") => {
                Response::Reply(Reply::Fulou(peng))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Dapai {
                    pai: pai("z6"),
                    from: DapaiFrom::Hand,
                },
                DapaiKind::Normal,
            )),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let delivered = run(&mut game).delivered;
        let east_dapai: Vec<Pai> = messages_for(&delivered, EAST)
            .into_iter()
            .filter_map(|message| match message {
                Message::Dapai(dapai) if dapai.menfeng == Wind::East => Some(dapai.dapai.pai),
                _ => None,
            })
            .collect();
        assert!(east_dapai.len() > draws.len() - 1);
        assert!(
            messages_for(&delivered, EAST)
                .iter()
                .any(|m| matches!(m, Message::Fulou(f) if f.menfeng == Wind::South))
        );
        assert!(east_dapai.iter().all(|t| t.kind().is_yaojiu()));
        assert_ne!(pingju_in(&delivered).kind, PingjuKind::NagashiMangan);
    }

    /// 通知が伝わること
    #[test]
    fn kaiju_notifies_every_player() {
        let mut game = game(tianhu_wall(), [cpu(), cpu(), cpu(), cpu()]);
        let delivered = game.step(None).unwrap().delivered;
        for id in PlayerId::ALL {
            let kaiju = crate::message::Kaiju {
                id,
                rule: Rule::default(),
                qijia: EAST,
            };
            assert!(delivered.contains(&(id, Message::Kaiju(kaiju))));
        }
    }

    const SEATS: [Wind; 4] = Wind::ALL;

    /// 指定がない席の配牌。聴牌から遠く、刻子もない。
    const NOTEN: &str = "m1379p1379s1379z1";

    #[derive(Default)]
    struct Param {
        rule: Rule,
        /// 空の席は `NOTEN`。
        shoupai: [&'static str; 4],
        zimo: &'static [&'static str],
        gangzimo: &'static [&'static str],
        baopai: Option<&'static str>,
        /// ツモ順の位置と牌。
        placed: &'static [(usize, &'static str)],
        defen: Option<[i32; 4]>,
        jicun: Jicun,
    }

    /// 起家が席0で、配牌の返答を待っている対局。全席が返答を保留する。
    fn init_game(param: Param) -> Game {
        let mut placed: Vec<(usize, &str)> = Vec::new();
        placed.extend(param.zimo.iter().enumerate().map(|(i, &t)| (52 + i, t)));
        placed.extend(
            param
                .gangzimo
                .iter()
                .enumerate()
                .map(|(i, &t)| (135 - i, t)),
        );
        placed.extend(param.baopai.map(|t| (131, t)));
        placed.extend_from_slice(param.placed);
        let silent = || -> Behavior { Box::new(|_| Response::Pending) };
        let mut game = game_with(
            param.rule,
            wall(["", "", "", ""], &placed),
            [silent(), silent(), silent(), silent()],
        );
        game.shared.round.jicun = param.jicun;
        game.step(None).unwrap();
        next(&mut game);
        if let Some(defen) = param.defen {
            game.shared.defen = Players::from(defen);
        }
        let ju = ju(&mut game);
        for (wind, notation) in SEATS.into_iter().zip(param.shoupai) {
            let notation = if notation.is_empty() { NOTEN } else { notation };
            ju.shoupai[wind] = Shoupai::from_notation(notation).unwrap();
        }
        game
    }

    /// 配牌の返答を待っている局。
    fn ju(game: &mut Game) -> &mut ju::Ju {
        let Status::Qipai(ju) = &mut game.status else {
            panic!("配牌の返答を待っていない");
        };
        ju
    }

    /// 次のツモが `paishu` 枚目から後ろになるまで、山を減らす。
    fn drain(game: &mut Game, paishu: u8) {
        let ju = ju(game);
        while ju.shan.paishu().get() > paishu {
            ju.shan.zimo();
        }
        ju.diyizimo = Diyizimo::No;
    }

    fn player_id(game: &Game, menfeng: Wind) -> PlayerId {
        Seating::new(game.shared.qijia, game.shared.round.jushu).player_id(menfeng)
    }

    /// 全席の返答を、門風の順に渡して、次の通知まで進める。
    fn set_reply(game: &mut Game, replies: [Reply; 4]) -> Step {
        let ids = SEATS.map(|wind| player_id(game, wind));
        let mut step = None;
        for (id, reply) in ids.into_iter().zip(replies) {
            step = Some(game.step(Some((id, reply))).unwrap());
        }
        step.unwrap()
    }

    fn next(game: &mut Game) -> Step {
        set_reply(game, [Reply::None; 4])
    }

    fn reply_from(game: &mut Game, wind: Wind, reply: Reply) -> Step {
        let mut replies = [Reply::None; 4];
        replies[SEATS.iter().position(|&w| w == wind).unwrap()] = reply;
        set_reply(game, replies)
    }

    fn dapai(name: &str, from: DapaiFrom, kind: DapaiKind) -> Reply {
        let dapai = Dapai {
            pai: pai(name),
            from,
        };
        Reply::Dapai(dapai, kind)
    }

    fn tsumokiri(name: &str) -> Reply {
        dapai(name, DapaiFrom::Drawn, DapaiKind::Normal)
    }

    fn lizhi(name: &str) -> Reply {
        dapai(name, DapaiFrom::Drawn, DapaiKind::Lizhi)
    }

    /// `wind` の席がツモ切りし、ほかの席はそれを見送る。
    fn tsumokiri_passed(game: &mut Game, wind: Wind, name: &str) -> Step {
        reply_from(game, wind, tsumokiri(name));
        next(game)
    }

    fn hule_of(step: &Step) -> Hule {
        let wins = hules(&step.delivered);
        assert_eq!(wins.len(), 1, "{:?}", step.delivered);
        wins[0].clone()
    }

    fn hupai_of(step: &Step) -> Vec<HupaiName> {
        hule_of(step).result.hupai.iter().map(|(y, _)| *y).collect()
    }

    /// 南家・東家などが z1・z2 を待つ、門前の聴牌。
    const TINGPAI_Z1_Z2: &str = "m123p456s789z1122";

    /// 東家がリーチし、南家のツモ切りの z1 にロンできる局面まで進める。
    fn lizhi_then_rong(rule: Rule) -> Step {
        let mut game = init_game(Param {
            rule,
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            zimo: &["m9", "z1"],
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        reply_from(&mut game, Wind::East, lizhi("m9"));
        next(&mut game);
        reply_from(&mut game, Wind::South, tsumokiri("z1"));
        reply_from(&mut game, Wind::East, Reply::Hule)
    }

    /// 立直・一発
    #[test]
    fn lizhi_and_yifa() {
        let hupai = hupai_of(&lizhi_then_rong(Rule::default()));
        assert!(hupai.contains(&HupaiName::Lizhi), "{hupai:?}");
        assert!(hupai.contains(&HupaiName::Yifa), "{hupai:?}");
    }

    /// リーチ
    #[test]
    fn lizhi_after_the_first_round_is_not_double_lizhi() {
        let hupai = hupai_of(&lizhi_then_rong(Rule::default()));
        assert!(hupai.contains(&HupaiName::Lizhi), "{hupai:?}");
        assert!(!hupai.contains(&HupaiName::DoubleLizhi), "{hupai:?}");
    }

    /// 一発なし
    #[test]
    fn lizhi_without_yifa_by_rule() {
        let rule = Rule {
            yifa: false,
            ..Rule::default()
        };
        let hupai = hupai_of(&lizhi_then_rong(rule));
        assert!(hupai.contains(&HupaiName::Lizhi), "{hupai:?}");
        assert!(!hupai.contains(&HupaiName::Yifa), "{hupai:?}");
    }

    /// 槍槓
    #[test]
    fn robbing_a_gang_scores_qianggang() {
        let mut game = init_game(Param {
            shoupai: ["m1p1379s1379z3,m111=", "", "m23p456s789z11222", ""],
            zimo: &["z7"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111=1")));
        let hupai = hupai_of(&reply_from(&mut game, Wind::West, Reply::Hule));
        assert!(hupai.contains(&HupaiName::Qianggang), "{hupai:?}");
    }

    /// 槍槓でダブロン
    #[test]
    fn robbing_a_gang_twice_scores_qianggang_for_both() {
        let mut game = init_game(Param {
            shoupai: [
                "m1p1379s1379z5,m111=",
                "m23p456s789z11122",
                "m23p789s456z33344",
                "",
            ],
            zimo: &["z7"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111=1")));
        let first = set_reply(
            &mut game,
            [Reply::None, Reply::Hule, Reply::Hule, Reply::None],
        );
        let second = next(&mut game);
        for step in [first, second] {
            let hupai = hupai_of(&step);
            assert!(hupai.contains(&HupaiName::Qianggang), "{hupai:?}");
        }
    }

    /// 嶺上開花の配牌で、加槓して嶺上牌の s9 をツモ和了する。
    fn hupai_on_lingshang(mut game: Game) -> Vec<HupaiName> {
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111=1")));
        next(&mut game);
        hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule))
    }

    const BEFORE_LINGSHANG: &str = "m123p456s78z11,m111=";

    /// 嶺上開花
    #[test]
    fn a_win_on_the_replacement_tile_scores_lingshang() {
        let game = init_game(Param {
            shoupai: [BEFORE_LINGSHANG, "", "", ""],
            zimo: &["m4"],
            gangzimo: &["s9"],
            ..Param::default()
        });
        let hupai = hupai_on_lingshang(game);
        assert!(hupai.contains(&HupaiName::Lingshang), "{hupai:?}");
    }

    /// 最終牌で嶺上開花
    #[test]
    fn a_win_on_the_last_replacement_tile_is_not_haidimoyue() {
        let mut game = init_game(Param {
            shoupai: [BEFORE_LINGSHANG, "", "", ""],
            gangzimo: &["s9"],
            placed: &[(120, "m4")],
            ..Param::default()
        });
        drain(&mut game, 2);
        let hupai = hupai_on_lingshang(game);
        assert!(hupai.contains(&HupaiName::Lingshang), "{hupai:?}");
        assert!(
            !hupai.contains(&HupaiName::Haidi(Haidi::Haidimoyue)),
            "{hupai:?}"
        );
    }

    /// 海底摸月
    #[test]
    fn a_win_on_the_last_draw_scores_haidimoyue() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            placed: &[(121, "z2")],
            ..Param::default()
        });
        drain(&mut game, 1);
        next(&mut game);
        let hupai = hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule));
        assert!(
            hupai.contains(&HupaiName::Haidi(Haidi::Haidimoyue)),
            "{hupai:?}"
        );
    }

    /// 河底撈魚
    #[test]
    fn a_win_on_the_last_discard_scores_hedilaoyu() {
        let mut game = init_game(Param {
            shoupai: ["", "", TINGPAI_Z1_Z2, ""],
            placed: &[(121, "z2")],
            ..Param::default()
        });
        drain(&mut game, 1);
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("z2"));
        let hupai = hupai_of(&reply_from(&mut game, Wind::West, Reply::Hule));
        assert!(
            hupai.contains(&HupaiName::Haidi(Haidi::Hedilaoyu)),
            "{hupai:?}"
        );
    }

    /// 天和
    #[test]
    fn the_dealers_first_draw_scores_tianhu() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            zimo: &["z2"],
            ..Param::default()
        });
        next(&mut game);
        let hupai = hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule));
        assert!(
            hupai.contains(&HupaiName::Tianhu(Tianhu::Tianhu)),
            "{hupai:?}"
        );
    }

    /// 地和
    #[test]
    fn a_non_dealers_first_draw_scores_dihu() {
        let mut game = init_game(Param {
            shoupai: ["", TINGPAI_Z1_Z2, "", ""],
            zimo: &["m1", "z2"],
            ..Param::default()
        });
        next(&mut game);
        tsumokiri_passed(&mut game, Wind::East, "m1");
        let hupai = hupai_of(&reply_from(&mut game, Wind::South, Reply::Hule));
        assert!(
            hupai.contains(&HupaiName::Tianhu(Tianhu::Dihu)),
            "{hupai:?}"
        );
    }

    fn assert_invalid(game: &mut Game, wind: Wind, reply: Reply) {
        let id = player_id(game, wind);
        assert_eq!(game.step(Some((id, reply))), Err(StepError::InvalidReply));
    }

    fn from_hand(name: &str) -> Reply {
        dapai(name, DapaiFrom::Hand, DapaiKind::Normal)
    }

    fn has_kaigang(step: &Step) -> bool {
        step.delivered
            .iter()
            .any(|(_, message)| matches!(message, Message::Kaigang(_)))
    }

    /// リーチ後の打牌で一発の権利を失うこと
    #[test]
    fn the_own_discard_after_lizhi_ends_yifa() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            zimo: &["m9", "s5", "s6", "s7", "p9", "z1"],
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        reply_from(&mut game, Wind::East, lizhi("m9"));
        next(&mut game);
        tsumokiri_passed(&mut game, Wind::South, "s5");
        tsumokiri_passed(&mut game, Wind::West, "s6");
        tsumokiri_passed(&mut game, Wind::North, "s7");
        tsumokiri_passed(&mut game, Wind::East, "p9");
        reply_from(&mut game, Wind::South, tsumokiri("z1"));
        let hupai = hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule));
        assert!(!hupai.contains(&HupaiName::Yifa), "{hupai:?}");
    }

    /// 一発がなくなること
    #[test]
    fn a_call_ends_yifa() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "m12p1379s1379z134", "", ""],
            zimo: &["m3"],
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        reply_from(&mut game, Wind::East, lizhi("m3"));
        reply_from(&mut game, Wind::South, Reply::Fulou(fulou_mianzi("m123-")));
        reply_from(&mut game, Wind::South, from_hand("z1"));
        let hupai = hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule));
        assert!(!hupai.contains(&HupaiName::Yifa), "{hupai:?}");
    }

    /// 一発がなくなること
    #[test]
    fn a_gang_ends_yifa() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "m444p1379s1379z34", "", ""],
            zimo: &["m9", "m4"],
            gangzimo: &["z1"],
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        reply_from(&mut game, Wind::East, lizhi("m9"));
        next(&mut game);
        reply_from(&mut game, Wind::South, Reply::Gang(gang_of("m4444")));
        next(&mut game);
        reply_from(&mut game, Wind::South, tsumokiri("z1"));
        let hupai = hupai_of(&reply_from(&mut game, Wind::East, Reply::Hule));
        assert!(!hupai.contains(&HupaiName::Yifa), "{hupai:?}");
    }

    /// 国士無双十三面の聴牌の配牌。九種九牌を宣言できる。
    const NINE_KINDS_WAITING: &str = "m19p19s19z1234567";

    /// 第一ツモ巡でなくなること
    #[test]
    fn a_call_ends_the_first_round_of_draws() {
        let mut game = init_game(Param {
            shoupai: ["", "m12p1379s1379z134", NINE_KINDS_WAITING, ""],
            zimo: &["m3", "m5"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("m3"));
        reply_from(&mut game, Wind::South, Reply::Fulou(fulou_mianzi("m123-")));
        reply_from(&mut game, Wind::South, from_hand("z4"));
        next(&mut game);
        assert_invalid(&mut game, Wind::West, Reply::Daopai);
    }

    /// 第一ツモ巡でなくなること
    #[test]
    fn a_gang_ends_the_first_round_of_draws() {
        let mut game = init_game(Param {
            shoupai: ["m333p1379s1379z34", NINE_KINDS_WAITING, "", ""],
            zimo: &["m3", "m5"],
            gangzimo: &["s5"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m3333")));
        next(&mut game);
        tsumokiri_passed(&mut game, Wind::East, "s5");
        assert_invalid(&mut game, Wind::South, Reply::Daopai);
    }

    /// 4席が `dapai` を順にツモ切りして、4人目の打牌が見送られた後。
    fn after_diyizimo(mut game: Game, dapai: [&str; 4]) -> Step {
        next(&mut game);
        let mut step = None;
        for (wind, name) in SEATS.into_iter().zip(dapai) {
            step = Some(tsumokiri_passed(&mut game, wind, name));
        }
        step.unwrap()
    }

    fn assert_next_zimo(step: &Step) {
        assert!(
            step.delivered
                .iter()
                .all(|(_, message)| matches!(message, Message::Zimo(_))),
            "{:?}",
            step.delivered
        );
    }

    /// 風牌以外の打牌で四風連打中でなくなること
    #[test]
    fn a_non_wind_discard_cancels_four_winds() {
        let game = init_game(Param {
            zimo: &["m1", "z1", "z1", "z1"],
            ..Param::default()
        });
        assert_next_zimo(&after_diyizimo(game, ["m1", "z1", "z1", "z1"]));
    }

    /// 第一ツモ巡終了で四風連打中でなくなること
    #[test]
    fn four_winds_needs_the_first_round_of_draws() {
        let mut game = init_game(Param {
            zimo: &["z1", "z1", "z1", "z1"],
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        assert_next_zimo(&after_diyizimo(game, ["z1"; 4]));
    }

    const BEFORE_JIAGANG: &str = "m123p456z1122,s333=";

    /// 東家が加槓して、嶺上牌の通知が届いた状態と、その通知。
    fn after_jiagang(rule: Rule) -> (Game, Step) {
        let mut game = init_game(Param {
            rule,
            shoupai: [BEFORE_JIAGANG, "", "", ""],
            zimo: &["s3"],
            gangzimo: &["p9"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("s333=3")));
        let step = next(&mut game);
        (game, step)
    }

    /// 加槓後の打牌で開槓されること
    #[test]
    fn the_discard_after_a_jiagang_opens_the_gang_baopai() {
        let (mut game, _) = after_jiagang(Rule::default());
        let step = reply_from(&mut game, Wind::East, tsumokiri("p9"));
        assert!(has_kaigang(&step));
    }

    /// 加槓の場合、即座には開槓されないこと
    #[test]
    fn a_jiagang_does_not_open_the_gang_baopai_at_once() {
        let (_, step) = after_jiagang(Rule::default());
        assert!(!has_kaigang(&step));
    }

    /// カンドラ後乗せではない場合、加槓も即座に開槓されること
    #[test]
    fn a_jiagang_opens_the_gang_baopai_at_once_without_delay() {
        let rule = Rule {
            gang_baopai_delayed: false,
            ..Rule::default()
        };
        let (_, step) = after_jiagang(rule);
        assert!(has_kaigang(&step));
    }

    /// 後乗せの槓が開槓されること
    #[test]
    fn a_second_jiagang_opens_the_delayed_gang_baopai() {
        let mut game = init_game(Param {
            shoupai: ["m123p456z7,s222+,z111=", "", "", ""],
            zimo: &["z1"],
            gangzimo: &["s2"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("z111=1")));
        let first = next(&mut game);
        assert!(!has_kaigang(&first));
        let second = reply_from(&mut game, Wind::East, Reply::Gang(gang_of("s222+2")));
        assert!(has_kaigang(&second));
    }

    /// カンドラなしの場合、開槓しないこと
    #[test]
    fn no_gang_baopai_is_opened_without_the_rule() {
        let rule = Rule {
            gang_baopai: false,
            ..Rule::default()
        };
        let mut game = init_game(Param {
            rule,
            shoupai: ["m111p1379s1379z34", "", "", ""],
            zimo: &["m1"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m1111")));
        assert!(!has_kaigang(&next(&mut game)));
    }

    /// m1・m4 を待つ聴牌。
    const TINGPAI_M1_M4: &str = "m23p456s789z11122";

    /// 東家が `dapai` をし、南家が m4 をツモ切りした局面。東家はまだ返答していない。
    fn before_rong_on_m4(mut game: Game, dapai: Reply) -> Game {
        next(&mut game);
        reply_from(&mut game, Wind::East, dapai);
        next(&mut game);
        reply_from(&mut game, Wind::South, tsumokiri("m4"));
        game
    }

    /// テンパイ時に和了牌が河にある場合、フリテンとなること
    #[test]
    fn a_winning_tile_in_the_own_river_makes_the_seat_furiten() {
        let game = init_game(Param {
            shoupai: [TINGPAI_M1_M4, "", "", ""],
            zimo: &["m1", "m4"],
            ..Param::default()
        });
        let mut game = before_rong_on_m4(game, tsumokiri("m1"));
        assert_invalid(&mut game, Wind::East, Reply::Hule);
    }

    /// 打牌によりフリテンが解除されること
    #[test]
    fn a_discard_releases_the_furiten() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_M1_M4, "", "", ""],
            zimo: &["z5", "m4"],
            ..Param::default()
        });
        ju(&mut game).neng_rong[Wind::East] = NengRong::Furiten;
        let mut game = before_rong_on_m4(game, tsumokiri("z5"));
        let step = reply_from(&mut game, Wind::East, Reply::Hule);
        assert_eq!(hule_of(&step).menfeng, Wind::East);
    }

    /// 和了見逃しでフリテンになること
    #[test]
    fn missing_a_qianggang_makes_the_seat_furiten() {
        let mut game = init_game(Param {
            shoupai: ["m45p456s11789,m111+", "", "", "m23456p123s67899"],
            zimo: &["m1"],
            gangzimo: &["m4"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111+1")));
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("m4"));
        assert_invalid(&mut game, Wind::North, Reply::Hule);
    }

    /// 次の局の局数と本場。
    fn jushu_changbang(game: &Game) -> (u8, u16) {
        assert!(matches!(game.status, Status::Qipai(_)));
        let round = game.shared.round;
        (round.jushu.get(), round.jicun.changbang)
    }

    fn after_dealer_zimo(rule: Rule) -> Game {
        let mut game = init_game(Param {
            rule,
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            zimo: &["z1"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Hule);
        next(&mut game);
        game
    }

    /// 子の和了は輪荘
    #[test]
    fn a_non_dealers_win_rotates_the_dealer() {
        let mut game = init_game(Param {
            shoupai: ["", TINGPAI_Z1_Z2, "", ""],
            zimo: &["z1"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("z1"));
        reply_from(&mut game, Wind::South, Reply::Hule);
        next(&mut game);
        assert_eq!(jushu_changbang(&game), (1, 0));
    }

    /// 親の和了は連荘
    #[test]
    fn the_dealers_win_keeps_the_dealer() {
        assert_eq!(jushu_changbang(&after_dealer_zimo(Rule::default())), (0, 1));
    }

    /// 連荘なしの場合は親の和了があっても輪荘
    #[test]
    fn the_dealers_win_rotates_without_continuation() {
        let rule = Rule {
            lianzhuang: Lianzhuang::None,
            ..Rule::default()
        };
        assert_eq!(jushu_changbang(&after_dealer_zimo(rule)).0, 1);
    }

    fn defen_of(game: &Game) -> [i32; 4] {
        PlayerId::ALL.map(|id| game.shared.defen[id])
    }

    const ONE_JICUN_EACH: Jicun = Jicun {
        changbang: 1,
        lizhibang: 1,
    };

    /// ダブロンは親の和了があれば連荘 / ダブロンで連荘
    #[test]
    fn a_double_ron_with_the_dealer_keeps_the_dealer() {
        let mut game = init_game(Param {
            shoupai: ["m23p456s789z11122", "", "m23p789s546z33344", ""],
            zimo: &["m2", "m1"],
            baopai: Some("s9"),
            defen: Some([25000, 25000, 25000, 24000]),
            jicun: ONE_JICUN_EACH,
            ..Param::default()
        });
        next(&mut game);
        tsumokiri_passed(&mut game, Wind::East, "m2");
        reply_from(&mut game, Wind::South, tsumokiri("m1"));
        set_reply(
            &mut game,
            [Reply::Hule, Reply::None, Reply::Hule, Reply::None],
        );
        next(&mut game);
        assert_eq!(defen_of(&game), [25000, 23400, 27600, 24000]);
        assert_eq!(game.shared.round.jicun, Jicun::default());
        next(&mut game);
        assert_eq!(defen_of(&game), [28900, 19500, 27600, 24000]);
        assert_eq!(jushu_changbang(&game), (0, 2));
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
    }

    /// 親のツモ和了
    #[test]
    fn the_dealers_tsumo_moves_the_points_and_jicun() {
        let mut game = init_game(Param {
            shoupai: ["m345567p111s3368", "", "", ""],
            zimo: &["s7"],
            baopai: Some("p2"),
            defen: Some([25000, 25000, 25000, 24000]),
            jicun: ONE_JICUN_EACH,
            ..Param::default()
        });
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Hule);
        next(&mut game);
        assert_eq!(defen_of(&game), [28400, 24200, 24200, 23200]);
        assert_eq!(jushu_changbang(&game), (0, 2));
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
    }

    /// 子のロン和了
    #[test]
    fn a_non_dealers_ron_moves_the_points_and_jicun() {
        let mut game = init_game(Param {
            shoupai: ["", "m345567p111s66z11", "", ""],
            zimo: &["s7"],
            baopai: Some("p2"),
            defen: Some([25000, 25000, 25000, 24000]),
            jicun: ONE_JICUN_EACH,
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, from_hand("z1"));
        reply_from(&mut game, Wind::South, Reply::Hule);
        next(&mut game);
        assert_eq!(defen_of(&game), [23100, 27900, 25000, 24000]);
        assert_eq!(jushu_changbang(&game), (1, 0));
        assert_eq!(game.shared.round.jicun.lizhibang, 0);
    }

    /// 最後の打牌を東家がして、`daopai` の席が倒牌を宣言し、荒牌平局になる。流局の通知と、次の局の局数を返す。
    fn exhausted_pingju(
        rule: Rule,
        shoupai: [&'static str; 4],
        daopai: [Reply; 4],
    ) -> (crate::message::Pingju, u8) {
        let mut game = init_game(Param {
            rule,
            shoupai,
            placed: &[(121, "z7")],
            ..Param::default()
        });
        drain(&mut game, 1);
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("z7"));
        let pingju = pingju_in(&set_reply(&mut game, daopai).delivered);
        next(&mut game);
        (pingju, jushu_changbang(&game).0)
    }

    const SILENT: [Reply; 4] = [Reply::None; 4];

    fn without_nagashi_mangan() -> Rule {
        Rule {
            nagashi_mangan: false,
            ..Rule::default()
        }
    }

    fn fenpei_of(pingju: &crate::message::Pingju) -> [i32; 4] {
        SEATS.map(|w| pingju.fenpei[w])
    }

    const ALL_TINGPAI: [&str; 4] = [
        "m22p12366s406789",
        "m55p40s123,z111-,p678-",
        "m67p678s22,s56-7,p444-",
        "m12345p33s333,m406-",
    ];
    const ALL_NOTEN: [&str; 4] = [
        "m40789p4667s8z577",
        "m99p12306z277,m345-",
        "m3p1234689z55,s7-89",
        "m2233467p234555",
    ];
    const DEALER_AND_NORTH_TINGPAI: [&str; 4] = [
        "m22p12366s406789",
        "m99p12306z277,m345-",
        "m3p1234689z55,s7-89",
        "m12345p33s333,m406-",
    ];

    /// 全員テンパイ
    #[test]
    fn all_tenpai_moves_no_points() {
        let (pingju, _) = exhausted_pingju(without_nagashi_mangan(), ALL_TINGPAI, SILENT);
        assert_eq!(pingju.kind, PingjuKind::Exhaustive);
        assert_eq!(shown_seats(&pingju), SEATS);
        assert_eq!(fenpei_of(&pingju), [0; 4]);
    }

    /// 全員ノーテン
    #[test]
    fn all_noten_moves_no_points() {
        let (pingju, _) = exhausted_pingju(without_nagashi_mangan(), ALL_NOTEN, SILENT);
        assert_eq!(pingju.kind, PingjuKind::Exhaustive);
        assert!(shown_seats(&pingju).is_empty());
        assert_eq!(fenpei_of(&pingju), [0; 4]);
    }

    /// 2人テンパイ
    #[test]
    fn two_tenpai_split_the_penalty() {
        let (pingju, _) =
            exhausted_pingju(without_nagashi_mangan(), DEALER_AND_NORTH_TINGPAI, SILENT);
        assert_eq!(pingju.kind, PingjuKind::Exhaustive);
        assert_eq!(shown_seats(&pingju), [Wind::East, Wind::North]);
        assert_eq!(fenpei_of(&pingju), [1500, -1500, -1500, 1500]);
    }

    /// 形式テンパイとならない牌姿
    #[test]
    fn a_wait_on_a_fifth_tile_is_not_tenpai() {
        let shoupai = [
            "m123p456s789z1111",
            "m99p12306z277,m345-",
            "m3p1234689z55,s7-89",
            "m12345p33s333,m406-",
        ];
        let (pingju, _) = exhausted_pingju(without_nagashi_mangan(), shoupai, SILENT);
        assert_eq!(shown_seats(&pingju), [Wind::North]);
        assert_eq!(fenpei_of(&pingju), [-1000, -1000, -1000, 3000]);
    }

    fn noten_declaration() -> Rule {
        Rule {
            noten_declaration: true,
            ..without_nagashi_mangan()
        }
    }

    /// ノーテン宣言ありの場合、宣言なしをノーテンとみなすこと
    #[test]
    fn an_undeclared_tenpai_counts_as_noten() {
        let declared = [Reply::None, Reply::Daopai, Reply::Daopai, Reply::Daopai];
        let (pingju, _) = exhausted_pingju(noten_declaration(), ALL_TINGPAI, declared);
        assert_eq!(shown_seats(&pingju), [Wind::South, Wind::West, Wind::North]);
        assert_eq!(fenpei_of(&pingju), [-3000, 1000, 1000, 1000]);
    }

    /// ノーテン宣言であってもリーチ者の手牌は公開すること
    #[test]
    fn a_lizhi_shoupai_is_shown_without_a_declaration() {
        let shoupai = ["m22p12366s406789*", "", "", ""];
        let (pingju, _) = exhausted_pingju(noten_declaration(), shoupai, SILENT);
        assert!(pingju.shoupai[Wind::East].is_some());
    }

    fn without_noten_penalty(dealer_continuation: Lianzhuang) -> Rule {
        Rule {
            noten_penalty: false,
            lianzhuang: dealer_continuation,
            ..without_nagashi_mangan()
        }
    }

    /// ノーテン罰なし
    #[test]
    fn no_points_move_without_the_noten_penalty() {
        let rule = without_noten_penalty(Lianzhuang::Tingpai);
        let (pingju, _) = exhausted_pingju(rule, DEALER_AND_NORTH_TINGPAI, SILENT);
        assert_eq!(shown_seats(&pingju), [Wind::East]);
        assert_eq!(fenpei_of(&pingju), [0; 4]);
    }

    const LIZHI_AND_FULOU: [&str; 4] = [
        "m567999s4466777",
        "m05p123s56z333*,s8888",
        "m11p789s06,z555-,p406-",
        "",
    ];

    /// ノーテン罰なしのルールの場合、リーチ者と親以外は手牌を開かないこと
    #[test]
    fn without_the_penalty_only_lizhi_and_the_dealer_show() {
        let rule = without_noten_penalty(Lianzhuang::Tingpai);
        let (pingju, _) = exhausted_pingju(rule, LIZHI_AND_FULOU, SILENT);
        assert_eq!(shown_seats(&pingju), [Wind::East, Wind::South]);
    }

    /// ノーテン罰なしで和了連荘のルールの場合、リーチ者以外は手牌を開かないこと
    #[test]
    fn without_the_penalty_and_with_win_continuation_only_lizhi_shows() {
        let rule = without_noten_penalty(Lianzhuang::Win);
        let (pingju, _) = exhausted_pingju(rule, LIZHI_AND_FULOU, SILENT);
        assert_eq!(shown_seats(&pingju), [Wind::South]);
    }

    fn continuation(dealer_continuation: Lianzhuang) -> Rule {
        Rule {
            lianzhuang: dealer_continuation,
            ..without_nagashi_mangan()
        }
    }

    /// テンパイ連荘
    #[test]
    fn a_tenpai_dealer_continues() {
        let (_, jushu) =
            exhausted_pingju(without_nagashi_mangan(), DEALER_AND_NORTH_TINGPAI, SILENT);
        assert_eq!(jushu, 0);
    }

    /// ノーテン親流れ
    #[test]
    fn a_noten_dealer_passes_the_turn() {
        let (_, jushu) = exhausted_pingju(without_nagashi_mangan(), ALL_NOTEN, SILENT);
        assert_eq!(jushu, 1);
    }

    /// 和了連荘の場合、親のテンパイでも輪荘すること
    #[test]
    fn a_tenpai_dealer_rotates_with_win_continuation() {
        let rule = continuation(Lianzhuang::Win);
        let (_, jushu) = exhausted_pingju(rule, DEALER_AND_NORTH_TINGPAI, SILENT);
        assert_eq!(jushu, 1);
    }

    /// ノーテン連荘の場合、親がノーテンでも連荘すること
    #[test]
    fn a_noten_dealer_continues_with_noten_continuation() {
        let rule = continuation(Lianzhuang::Noten);
        let (_, jushu) = exhausted_pingju(rule, ALL_NOTEN, SILENT);
        assert_eq!(jushu, 0);
    }

    /// 一局戦の場合、親がノーテンでも連荘すること
    #[test]
    fn a_noten_dealer_continues_in_a_one_round_match() {
        let rule = Rule {
            game_length: GameLength::OneRound,
            ..without_nagashi_mangan()
        };
        let (_, jushu) = exhausted_pingju(rule, ALL_NOTEN, SILENT);
        assert_eq!(jushu, 0);
    }

    /// 2人が流し満貫
    #[test]
    fn two_seats_score_nagashi_mangan() {
        let mut game = init_game(Param {
            placed: &[(118, "z1"), (119, "m1"), (120, "p2"), (121, "s2")],
            ..Param::default()
        });
        drain(&mut game, 4);
        next(&mut game);
        let mut step = None;
        for (wind, name) in SEATS.into_iter().zip(["z1", "m1", "p2", "s2"]) {
            step = Some(tsumokiri_passed(&mut game, wind, name));
        }
        let pingju = pingju_in(&step.unwrap().delivered);
        assert_eq!(pingju.kind, PingjuKind::NagashiMangan);
        assert_eq!(fenpei_of(&pingju), [8000, 4000, -6000, -6000]);
    }

    /// ツモ和了(不正応答)
    #[test]
    fn a_tsumo_without_a_winning_tile_is_rejected() {
        let mut game = init_game(Param {
            shoupai: [TINGPAI_Z1_Z2, "", "", ""],
            zimo: &["z3"],
            ..Param::default()
        });
        next(&mut game);
        assert_invalid(&mut game, Wind::East, Reply::Hule);
    }

    const WITH_PENG_OF_S8: &str = "m123p456z1122,s888+";

    /// カン(不正応答)
    #[test]
    fn a_jiagang_without_the_tile_is_rejected() {
        let mut game = init_game(Param {
            shoupai: [WITH_PENG_OF_S8, "", "", ""],
            zimo: &["s7"],
            ..Param::default()
        });
        next(&mut game);
        assert_invalid(&mut game, Wind::East, Reply::Gang(gang_of("s888+8")));
    }

    /// 5つめのカンができないこと
    #[test]
    fn a_fifth_jiagang_is_rejected() {
        let mut game = init_game(Param {
            shoupai: [WITH_PENG_OF_S8, "", "", ""],
            zimo: &["s8"],
            ..Param::default()
        });
        ju(&mut game).n_gang = NGang::new(4).unwrap();
        next(&mut game);
        assert_invalid(&mut game, Wind::East, Reply::Gang(gang_of("s888+8")));
    }

    /// 東家が `name` をツモ切りした局面。
    fn after_the_dealers_dapai(mut game: Game, name: &str) -> Game {
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri(name));
        game
    }

    fn with_shoupai(wind: Wind, notation: &'static str, zimo: &'static [&'static str]) -> Game {
        let mut shoupai = [""; 4];
        shoupai[SEATS.iter().position(|&w| w == wind).unwrap()] = notation;
        init_game(Param {
            shoupai,
            zimo,
            ..Param::default()
        })
    }

    const CAN_GANG_M1: &str = "m111234p567s3378";

    /// カン(不正応答)
    #[test]
    fn a_daminggang_of_another_tile_is_rejected() {
        let game = with_shoupai(Wind::North, CAN_GANG_M1, &["m2"]);
        let mut game = after_the_dealers_dapai(game, "m2");
        assert_invalid(&mut game, Wind::North, Reply::Fulou(fulou_mianzi("m1111+")));
    }

    /// 5つめのカンができないこと
    #[test]
    fn a_fifth_daminggang_is_rejected() {
        let mut game = with_shoupai(Wind::North, CAN_GANG_M1, &["m1"]);
        ju(&mut game).n_gang = NGang::new(4).unwrap();
        let mut game = after_the_dealers_dapai(game, "m1");
        assert_invalid(&mut game, Wind::North, Reply::Fulou(fulou_mianzi("m1111+")));
    }

    /// ポン(不正応答)
    #[test]
    fn a_peng_of_another_tile_is_rejected() {
        let game = with_shoupai(Wind::West, "m112345p567s3378", &["m2"]);
        let mut game = after_the_dealers_dapai(game, "m2");
        assert_invalid(&mut game, Wind::West, Reply::Fulou(fulou_mianzi("m111=")));
    }

    /// チー(不正応答)
    #[test]
    fn a_chi_of_another_tile_is_rejected() {
        let game = with_shoupai(Wind::South, "m112345p567s3378", &["m5"]);
        let mut game = after_the_dealers_dapai(game, "m5");
        assert_invalid(&mut game, Wind::South, Reply::Fulou(fulou_mianzi("m456-")));
    }

    /// 対面はチーできないこと
    #[test]
    fn the_seat_across_cannot_chi() {
        let game = with_shoupai(Wind::West, "m1234p456s789z111", &["m2"]);
        let mut game = after_the_dealers_dapai(game, "m2");
        assert_invalid(&mut game, Wind::West, Reply::Fulou(fulou_mianzi("m12-3")));
        assert_invalid(&mut game, Wind::West, Reply::Fulou(fulou_mianzi("m2-34")));
    }

    /// ポンとチーの競合はポンを優先
    #[test]
    fn peng_takes_priority_over_chi() {
        let game = init_game(Param {
            shoupai: ["", "m23567p456s889z11", "m11789p123s11289", ""],
            zimo: &["m1"],
            ..Param::default()
        });
        let mut game = after_the_dealers_dapai(game, "m1");
        let step = set_reply(
            &mut game,
            [
                Reply::None,
                Reply::Fulou(fulou_mianzi("m1-23")),
                Reply::Fulou(fulou_mianzi("m111=")),
                Reply::None,
            ],
        );
        assert_eq!(step.utterances, [(Wind::West, Utterance::Peng)]);
        assert!(step.delivered.iter().all(|(_, message)| matches!(
            message,
            Message::Fulou(f) if f.menfeng == Wind::West
        )));
    }

    /// チー・ポン → 打牌(不正応答)
    #[test]
    fn a_swap_call_discard_is_rejected() {
        let game = with_shoupai(Wind::South, "m23456p456s889z11", &["m1"]);
        let mut game = after_the_dealers_dapai(game, "m1");
        reply_from(&mut game, Wind::South, Reply::Fulou(fulou_mianzi("m1-23")));
        assert_invalid(&mut game, Wind::South, from_hand("m4"));
    }

    /// ロン和了(不正応答)
    #[test]
    fn a_qianggang_without_a_wait_is_rejected() {
        let mut game = init_game(Param {
            shoupai: ["m45p456s11789,m111+", "", "", "m33456p123s67899"],
            zimo: &["m1"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111+1")));
        assert_invalid(&mut game, Wind::North, Reply::Hule);
    }

    /// 暗槓は槍槓できない
    #[test]
    fn an_angang_cannot_be_robbed() {
        let mut game = init_game(Param {
            shoupai: ["m11145p456s11789", "", "", "m23456p123s67899"],
            zimo: &["m1"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m1111")));
        assert_invalid(&mut game, Wind::North, Reply::Hule);
    }

    /// 応答なし
    #[test]
    fn an_unrobbed_jiagang_goes_on_to_the_replacement_draw() {
        let mut game = with_shoupai(Wind::East, "m45p456s11789,m111+", &["m1"]);
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m111+1")));
        let step = next(&mut game);
        assert!(
            step.delivered
                .iter()
                .any(|(_, message)| matches!(message, Message::Gangzimo(_)))
        );
    }

    /// 最初の和了の通知から、残りの和了を順に受け取り、和了した席を並べる。
    fn hule_menfengs(game: &mut Game, first: Step) -> Vec<Wind> {
        let mut hule = vec![hule_of(&first).menfeng];
        loop {
            let step = next(game);
            let wins = hules(&step.delivered);
            if wins.is_empty() {
                return hule;
            }
            hule.push(wins[0].menfeng);
        }
    }

    fn rule_with_wins(simultaneous_wins: SimultaneousWins) -> Rule {
        Rule {
            simultaneous_wins,
            ..Rule::default()
        }
    }

    /// トリロン可に変更できること
    #[test]
    fn triple_ron_can_be_allowed_by_the_rule() {
        let mut game = init_game(Param {
            rule: rule_with_wins(SimultaneousWins::Triple),
            shoupai: [
                "",
                "m23446p45688s345",
                "m34s33,s444-,s666+,p406-",
                "m23467s88,s222+,z666=",
            ],
            zimo: &["m5"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, tsumokiri("m5"));
        let first = set_reply(
            &mut game,
            [Reply::None, Reply::Hule, Reply::Hule, Reply::Hule],
        );
        assert_eq!(
            hule_menfengs(&mut game, first),
            [Wind::South, Wind::West, Wind::North]
        );
    }

    /// 東家の加槓を南家と西家がロンする。
    fn double_qianggang(rule: Rule) -> Vec<Wind> {
        let mut game = init_game(Param {
            rule,
            shoupai: [
                "m11p222s88,z666=,m505-",
                "m23446p45688s345",
                "m34s33,s444-,s666+,p406-",
                "",
            ],
            zimo: &["m5"],
            ..Param::default()
        });
        next(&mut game);
        reply_from(&mut game, Wind::East, Reply::Gang(gang_of("m505-5")));
        let first = set_reply(
            &mut game,
            [Reply::None, Reply::Hule, Reply::Hule, Reply::None],
        );
        hule_menfengs(&mut game, first)
    }

    /// ダブロン
    #[test]
    fn a_jiagang_can_be_robbed_by_two_seats() {
        assert_eq!(double_qianggang(Rule::default()), [Wind::South, Wind::West]);
    }

    /// ダブロンを頭ハネに変更できること
    #[test]
    fn head_bump_applies_to_qianggang() {
        let rule = rule_with_wins(SimultaneousWins::HeadBump);
        assert_eq!(double_qianggang(rule), [Wind::South]);
    }

    /// ハイテイ・ツモ
    #[test]
    fn haidimoyue_is_a_hupai_for_an_open_shoupai() {
        let mut game = init_game(Param {
            shoupai: ["m123p456s789z4,z333=", "", "", ""],
            placed: &[(121, "z4")],
            ..Param::default()
        });
        drain(&mut game, 1);
        next(&mut game);
        let step = reply_from(&mut game, Wind::East, Reply::Hule);
        assert_eq!(hule_of(&step).menfeng, Wind::East);
    }

    /// 南家が m1・z4 のツモ順の後で、ツモ和了する。
    fn south_zimo_of_z4(notation: &'static str) {
        let mut game = with_shoupai(Wind::South, notation, &["m1", "z4"]);
        ju(&mut game).diyizimo = Diyizimo::No;
        next(&mut game);
        tsumokiri_passed(&mut game, Wind::East, "m1");
        let step = reply_from(&mut game, Wind::South, Reply::Hule);
        assert_eq!(hule_of(&step).menfeng, Wind::South);
    }

    /// 場風のみ・ツモ
    #[test]
    fn the_zhuangfeng_alone_allows_tsumo() {
        south_zimo_of_z4("m123p456s789z4,z111=");
    }

    /// 自風のみ・ツモ
    #[test]
    fn the_menfeng_alone_allows_tsumo() {
        south_zimo_of_z4("m123p456s789z4,z222=");
    }

    /// 場風のみ・ロン
    #[test]
    fn the_zhuangfeng_alone_allows_ron() {
        let game = with_shoupai(Wind::South, "m123p456s789z4,z111=", &["z4"]);
        let mut game = after_the_dealers_dapai(game, "z4");
        let step = reply_from(&mut game, Wind::South, Reply::Hule);
        assert_eq!(hule_of(&step).menfeng, Wind::South);
    }
}
