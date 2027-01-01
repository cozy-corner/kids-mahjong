use mahjong_core::cpu;
use mahjong_core::rule::Rule;
use mahjong_core::{
    Discard, DiscardFrom, DiscardKind, Game, Message, Player, Player0201, PlayerId, Players, Reply,
    Response, Seed, State, StepError, Strategy,
};

struct Tsumogiri;

impl Player for Tsumogiri {
    fn action(&mut self, msg: &Message) -> Response {
        match msg {
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => Response::Reply(match zimo.pai {
                Some(tile) => Reply::Dapai(
                    Discard {
                        pai: tile,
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

fn play(seed: u64) -> Vec<(PlayerId, Message)> {
    let step = cpus(Rule::default(), seed).step(None).unwrap();
    assert_eq!(step.state, State::Finished);
    step.delivered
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
