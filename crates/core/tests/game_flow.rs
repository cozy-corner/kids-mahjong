use mahjong_core::cpu;
use mahjong_core::rule::{GameLength, Rule};
use mahjong_core::{
    Discard, DiscardFrom, DiscardKind, Game, Message, Player, Player0102, Player0201, PlayerId,
    Players, Reply, Response, Seed, State, StepError, Strategy, Wind,
};

struct Tsumogiri;

impl Player for Tsumogiri {
    fn action(&mut self, msg: &Message) -> Response {
        match msg {
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => Response::Reply(match zimo.tile {
                Some(tile) => Reply::Dapai(
                    Discard {
                        tile,
                        from: DiscardFrom::Drawn,
                    },
                    DiscardKind::Normal,
                ),
                None => Reply::None,
            }),
            _ => Response::Reply(Reply::None),
        }
    }
}

/// 人間。常に返答を待つ。
struct Human;

impl Player for Human {
    fn action(&mut self, _: &Message) -> Response {
        Response::Pending
    }
}

fn cpus(rule: Rule, seed: u64) -> Game {
    let players = Players::from(PlayerId::ALL.map(|_| Box::new(Tsumogiri) as Box<dyn Player>));
    Game::new(rule, Seed(seed), players)
}

fn play_with(rule: Rule, seed: u64) -> Vec<(PlayerId, Message)> {
    let step = cpus(rule, seed).step(None).unwrap();
    assert_eq!(step.state, State::Finished);
    step.delivered
}

fn play(seed: u64) -> Vec<(PlayerId, Message)> {
    play_with(Rule::default(), seed)
}

/// ツモ切りだけの4人は、どの種でも終局まで進む。一局戦は、和了がなければ流局のたびに連荘して終わらないので、含めない。
/// 流局ごとの点数の移動の合計は0で、終局の持ち点の合計は開始時の持ち点の合計に等しい。
#[test]
fn tsumogiri_players_play_to_the_end_of_the_match() {
    for game_length in [GameLength::East, GameLength::EastSouth, GameLength::Full] {
        for seed in 0..20 {
            let rule = Rule {
                game_length,
                ..Rule::default()
            };
            let total = rule.starting_points.to_i32() * 4;
            let delivered = play_with(rule, seed);
            let mut jieju = Vec::new();
            for (id, message) in delivered.iter().filter(|(id, _)| id.get() == 0) {
                match message {
                    Message::Pingju(pingju) => {
                        let sum: i32 = Wind::ALL.iter().map(|&wind| pingju.fenpei[wind]).sum();
                        assert_eq!(sum, 0, "{game_length:?} seed {seed}");
                    }
                    Message::Jieju(result) => jieju.push((id, result)),
                    _ => {}
                }
            }
            assert_eq!(jieju.len(), 1, "{game_length:?} seed {seed}");
            let sum: i32 = PlayerId::ALL.iter().map(|&id| jieju[0].1.defen[id]).sum();
            assert_eq!(sum, total, "{game_length:?} seed {seed}");
        }
    }
}

fn play_cpu<S: Strategy + 'static>(
    strategy: fn() -> S,
    rule: &Rule,
    seed: u64,
) -> Vec<(PlayerId, Message)> {
    let players = Players::from(
        PlayerId::ALL.map(|_| Box::new(cpu::Player::new(strategy())) as Box<dyn Player>),
    );
    let step = Game::new(rule.clone(), Seed(seed), players)
        .step(None)
        .unwrap();
    assert_eq!(step.state, State::Finished, "seed {seed}");
    step.delivered
}

/// CPU の4人は、どの種でも終局まで進み、終局の持ち点の合計は開始時の持ち点の合計に等しい。
fn assert_plays_to_the_end<S: Strategy + 'static>(strategy: fn() -> S) {
    let rule = Rule::default();
    let total = rule.starting_points.to_i32() * 4;
    for seed in 0..100 {
        let sums: Vec<i32> = play_cpu(strategy, &rule, seed)
            .iter()
            .filter(|(id, _)| id.get() == 0)
            .filter_map(|(_, message)| match message {
                Message::Jieju(result) => {
                    Some(PlayerId::ALL.iter().map(|&id| result.defen[id]).sum())
                }
                _ => None,
            })
            .collect();
        assert_eq!(sums, [total], "seed {seed}");
    }
}

#[test]
fn cpu_0201_players_play_to_the_end_of_the_match() {
    assert_plays_to_the_end(Player0201::new);
}

#[test]
fn cpu_0102_players_play_to_the_end_of_the_match() {
    assert_plays_to_the_end(Player0102::new);
}

/// 0201 の4人も、同じ種は同じ対局になる。
#[test]
fn cpu_0201_players_play_the_same_game_for_the_same_seed() {
    let rule = Rule::default();
    assert_eq!(
        play_cpu(Player0201::new, &rule, 7),
        play_cpu(Player0201::new, &rule, 7)
    );
}

/// 同じ種は同じ対局になり、違う種は違う対局になる。
#[test]
fn the_same_seed_plays_the_same_game() {
    assert_eq!(play(7), play(7));
    assert_ne!(play(7), play(8));
}

/// 人間が許されない返答を渡すと `InvalidReply` で、卓の状態は変わらない。続けて正しい返答で進む。
#[test]
fn an_invalid_reply_from_a_human_leaves_the_game_unchanged() {
    let players = Players::from([
        Box::new(Human) as Box<dyn Player>,
        Box::new(Tsumogiri),
        Box::new(Tsumogiri),
        Box::new(Tsumogiri),
    ]);
    let mut game = Game::new(Rule::default(), Seed(0), players);
    let human = PlayerId::ALL[0];
    let step = game.step(None).unwrap();
    assert_eq!(step.state, State::Waiting(vec![human]));
    assert_eq!(step.delivered.len(), 4);

    assert_eq!(
        game.step(Some((human, Reply::Hule))),
        Err(StepError::InvalidReply)
    );
    assert_eq!(
        game.step(Some((PlayerId::ALL[1], Reply::None))),
        Err(StepError::InvalidReply)
    );

    let step = game.step(Some((human, Reply::None))).unwrap();
    assert_eq!(step.state, State::Waiting(vec![human]));
    assert_eq!(step.delivered.len(), 4);
    assert!(matches!(step.delivered[0].1, Message::Qipai(_)));
}
