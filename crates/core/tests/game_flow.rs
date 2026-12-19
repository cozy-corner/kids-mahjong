use mahjong_core::rule::Rule;
use mahjong_core::{
    Discard, DiscardFrom, DiscardKind, Game, Message, PingjuKind, Player, PlayerId, Players, Reply,
    Response, Seed, State, StepError,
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

fn cpus(seed: u64) -> Game {
    let players = Players::from(PlayerId::ALL.map(|_| Box::new(Tsumogiri) as Box<dyn Player>));
    Game::new(Rule::default(), Seed(seed), players)
}

fn play(seed: u64) -> Vec<(PlayerId, Message)> {
    let step = cpus(seed).step(None).unwrap();
    assert_eq!(step.state, State::Finished);
    step.delivered
}

/// ツモ切りだけの4人は、どの種でも荒牌平局まで進み、点数の移動の合計は0になる。
#[test]
fn tsumogiri_players_reach_an_exhaustive_draw() {
    for seed in 0..20 {
        let delivered = play(seed);
        let pingju: Vec<_> = delivered
            .iter()
            .filter_map(|(id, message)| match message {
                Message::Pingju(pingju) if id.get() == 0 => Some(pingju),
                _ => None,
            })
            .collect();
        assert_eq!(pingju.len(), 1, "seed {seed}");
        assert_eq!(pingju[0].kind, PingjuKind::Exhaustive);
        let sum: i32 = mahjong_core::Wind::ALL
            .iter()
            .map(|&wind| pingju[0].fenpei[wind])
            .sum();
        assert_eq!(sum, 0, "seed {seed}");
    }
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
