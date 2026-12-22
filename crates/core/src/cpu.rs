//! CPU の席。

mod player_0201;

pub use player_0201::Player0201;

use crate::choice::Diyizimo;
use crate::game::{self, Response};
use crate::hand::{Discard, DiscardKind};
use crate::hule::{Ron, Win};
use crate::meld::{Call, Kan, Relative};
use crate::message::{Dapai, Fulou, Gang, Message, Reply, Zimo};
use crate::player;
use crate::seat::Wind;
use crate::tile::Tile;
use crate::yaku::Heavenly;

/// CPU の判断。
pub trait Strategy {
    /// 和了するか。`win` は和了の種類で、ツモもロンも含む。ロンは、その打牌（加槓）を反映する前の `player` で呼ぶ。見逃しのフリテンは、返答のあとに決まるため。
    fn select_hule(&self, player: &player::Player, win: Win) -> bool;

    /// 九種九牌で流局にするか。
    fn select_pingju(&self, player: &player::Player) -> bool;

    /// 他家 `from` の打牌 `tile` を副露するなら、その副露。
    fn select_fulou(&self, player: &player::Player, tile: Tile, from: Relative) -> Option<Call>;

    /// カンするなら、そのカン。
    fn select_gang(&self, player: &player::Player) -> Option<Kan>;

    /// 打牌。リーチするなら `DiscardKind::Riichi`。
    fn select_dapai(&self, player: &player::Player) -> (Discard, DiscardKind);

    /// 流局でノーテン宣言（倒牌）するか。
    fn select_daopai(&self, player: &player::Player) -> bool;

    /// 通知を受け取る。`player` には、この通知が反映ずみ。
    fn on_message(&mut self, _player: &player::Player, _message: &Message) {}
}

/// `Strategy` の判断で、通知に返答する席。
#[derive(Debug, Clone)]
pub struct Player<S: Strategy> {
    strategy: S,
    player: Option<player::Player>,
}

impl<S: Strategy> Player<S> {
    /// 判断 `strategy` で動く席を作る。席は、開局の通知で決まる。
    pub fn new(strategy: S) -> Player<S> {
        Player {
            strategy,
            player: None,
        }
    }
}

impl<S: Strategy> game::Player for Player<S> {
    fn action(&mut self, msg: &Message) -> Response {
        let player = match (&mut self.player, msg) {
            (slot, Message::Kaiju(kaiju)) => slot.insert(player::Player::new(kaiju)),
            (Some(player), _) => player,
            (None, _) => panic!("開局の通知の前に通知が届いた"),
        };
        let strategy = &mut self.strategy;
        Response::Reply(player.action(msg, |player| {
            strategy.on_message(player, msg);
            match msg {
                Message::Zimo(zimo) => action_zimo(strategy, player, zimo, false),
                Message::Gangzimo(zimo) => action_zimo(strategy, player, zimo, true),
                Message::Dapai(dapai) => action_dapai(strategy, player, dapai, msg),
                Message::Fulou(fulou) => action_fulou(strategy, player, fulou),
                Message::Gang(gang) => action_gang(strategy, player, gang, msg),
                _ => Reply::None,
            }
        }))
    }
}

fn action_zimo(
    strategy: &impl Strategy,
    player: &player::Player,
    zimo: &Zimo,
    gangzimo: bool,
) -> Reply {
    if zimo.menfeng != player.menfeng() {
        Reply::None
    } else if strategy.select_hule(player, zimo_win(player, gangzimo)) {
        Reply::Hule
    } else if strategy.select_pingju(player) {
        Reply::Daopai
    } else if let Some(kan) = strategy.select_gang(player) {
        Reply::Gang(kan)
    } else {
        let (discard, kind) = strategy.select_dapai(player);
        Reply::Dapai(discard, kind)
    }
}

fn action_dapai(
    strategy: &impl Strategy,
    player: &player::Player,
    dapai: &Dapai,
    msg: &Message,
) -> Reply {
    let own = player.menfeng();
    if dapai.menfeng == own {
        return if declares_daopai(strategy, player) {
            Reply::Daopai
        } else {
            Reply::None
        };
    }
    let from = relative(own, dapai.menfeng);
    if wins_by_ron(strategy, player, msg) {
        Reply::Hule
    } else if let Some(call) = strategy.select_fulou(player, dapai.discard.tile, from) {
        Reply::Fulou(call)
    } else if declares_daopai(strategy, player) {
        Reply::Daopai
    } else {
        Reply::None
    }
}

fn action_fulou(strategy: &impl Strategy, player: &player::Player, fulou: &Fulou) -> Reply {
    if fulou.menfeng != player.menfeng() || matches!(fulou.meld, Call::Daiminkan(_)) {
        Reply::None
    } else {
        let (discard, kind) = strategy.select_dapai(player);
        Reply::Dapai(discard, kind)
    }
}

fn action_gang(
    strategy: &impl Strategy,
    player: &player::Player,
    gang: &Gang,
    msg: &Message,
) -> Reply {
    if gang.menfeng != player.menfeng() && wins_by_ron(strategy, player, msg) {
        Reply::Hule
    } else {
        Reply::None
    }
}

fn declares_daopai(strategy: &impl Strategy, player: &player::Player) -> bool {
    strategy.select_daopai(player) && player.allow_no_daopai(player.shoupai())
}

fn wins_by_ron(strategy: &impl Strategy, player: &player::Player, msg: &Message) -> bool {
    ron_win(player, msg).is_some_and(|win| strategy.select_hule(player, win))
}

fn ron_win(player: &player::Player, msg: &Message) -> Option<Win> {
    let own = player.menfeng();
    let ron = |tile, menfeng| Ron {
        tile,
        from: relative(own, menfeng),
    };
    match msg {
        Message::Dapai(dapai) if dapai.menfeng != own => {
            let ron = ron(dapai.discard.tile, dapai.menfeng);
            Some(if player.model().paishu().is_empty() {
                Win::Houtei(ron)
            } else {
                Win::Ron(ron)
            })
        }
        Message::Gang(gang) if gang.menfeng != own => match gang.meld {
            Kan::Kakan(kakan) => Some(Win::Chankan(ron(kakan.added(), gang.menfeng))),
            Kan::Ankan(_) => None,
        },
        _ => None,
    }
}

fn zimo_win(player: &player::Player, gangzimo: bool) -> Win {
    if gangzimo {
        Win::Rinshan
    } else if player.diyizimo() == Diyizimo::Yes {
        Win::Heavenly(if player.menfeng() == Wind::East {
            Heavenly::Tenhou
        } else {
            Heavenly::Chiihou
        })
    } else if player.model().paishu().is_empty() {
        Win::Haitei
    } else {
        Win::Tsumo
    }
}

fn relative(own: Wind, other: Wind) -> Relative {
    own.relative_to(other).expect("他家")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::NGang;
    use crate::game::Player as _;
    use crate::hand::DiscardFrom;
    use crate::message::testing::{self, call, fulou, gang, kaigang, kan, tile, zimo};
    use crate::rule::Rule;

    const OWN: Wind = Wind::East;
    const SOUTH: Wind = Wind::South;
    const WEST: Wind = Wind::West;

    fn cpu(own_hand: &str) -> Player<Player0201> {
        cpu_with(Rule::default(), own_hand)
    }

    fn cpu_with(rule: Rule, own_hand: &str) -> Player<Player0201> {
        let mut cpu = Player::new(Player0201::new());
        assert_eq!(act(&mut cpu, testing::kaiju(rule)), Reply::None);
        let qipai = testing::qipai(Wind::East, 0, "m1", own_hand);
        assert_eq!(act(&mut cpu, qipai), Reply::None);
        cpu
    }

    fn act(cpu: &mut Player<Player0201>, message: Message) -> Reply {
        match cpu.action(&message) {
            Response::Reply(reply) => reply,
            Response::Pending => panic!("CPU は返答を待たない"),
        }
    }

    fn discard(menfeng: Wind, s: &str) -> Message {
        testing::dapai(menfeng, s, DiscardFrom::Drawn, DiscardKind::Normal)
    }

    fn hand_discard(s: &str) -> Reply {
        Reply::Dapai(
            Discard {
                tile: tile(s),
                from: DiscardFrom::Hand,
            },
            DiscardKind::Normal,
        )
    }

    fn remaining(cpu: &Player<Player0201>, s: &str) -> u8 {
        cpu.strategy.suanpai().paishu(tile(s).kind())
    }

    fn own_n_gang(cpu: &Player<Player0201>) -> NGang {
        cpu.player.as_ref().unwrap().n_gang()
    }

    #[test]
    fn a_message_before_the_start_of_the_match_panics() {
        let result = std::panic::catch_unwind(|| {
            let mut cpu = Player::new(Player0201::new());
            cpu.action(&zimo(OWN, None));
        });
        assert!(result.is_err());
    }

    #[test]
    fn the_start_and_the_deal_count_the_visible_tiles() {
        let cpu = cpu("m123p456s789z1123");
        assert_eq!(remaining(&cpu, "m1"), 2);
        assert_eq!(remaining(&cpu, "z1"), 2);
        assert_eq!(remaining(&cpu, "z2"), 3);
    }

    #[test]
    fn another_seats_draw_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1123");
        assert_eq!(act(&mut cpu, zimo(SOUTH, None)), Reply::None);
    }

    #[test]
    fn the_own_draw_is_counted_and_replied() {
        let mut cpu = cpu("m123p456s789z1123");
        assert_ne!(act(&mut cpu, zimo(OWN, Some("z1"))), Reply::None);
        assert_eq!(remaining(&cpu, "z1"), 1);
    }

    #[test]
    fn a_rinshan_draw_counts_a_kan_and_is_replied() {
        let mut cpu = cpu("m123p456s789z2,z1111");
        let rinshan = Message::Gangzimo(Zimo {
            menfeng: OWN,
            tile: Some(tile("z3")),
        });
        assert!(matches!(act(&mut cpu, rinshan), Reply::Dapai(..)));
        assert_eq!(own_n_gang(&cpu), NGang::ZERO.increment());
    }

    #[test]
    fn it_wins_by_tsumo() {
        let mut cpu = cpu("m123p456s789z1122");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("z2"))), Reply::Hule);
    }

    #[test]
    fn it_wins_by_rinshan() {
        let mut cpu = cpu("m123p456s789z1,z222=2");
        let rinshan = Message::Gangzimo(Zimo {
            menfeng: OWN,
            tile: Some(tile("z1")),
        });
        assert_eq!(act(&mut cpu, rinshan), Reply::Hule);
    }

    #[test]
    fn it_aborts_with_nine_kinds() {
        let mut cpu = cpu("m19p234s56z123456");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("z7"))), Reply::Daopai);
    }

    #[test]
    fn it_declares_a_kan() {
        let mut cpu = cpu("m123p456s789z1222");
        assert_eq!(
            act(&mut cpu, zimo(OWN, Some("z2"))),
            Reply::Gang(kan("z2222"))
        );
    }

    #[test]
    fn it_discards() {
        let mut cpu = cpu("m26789p24s2449z57");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("m4"))), hand_discard("z7"));
    }

    #[test]
    fn the_own_discard_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, zimo(OWN, Some("z1")));
        assert_eq!(act(&mut cpu, discard(OWN, "z1")), Reply::None);
    }

    #[test]
    fn another_seats_discard_is_counted() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, zimo(SOUTH, None));
        act(&mut cpu, discard(SOUTH, "z1"));
        assert_eq!(remaining(&cpu, "z1"), 1);
    }

    #[test]
    fn it_wins_by_ron() {
        let mut cpu = cpu("m123p456s789z1122");
        assert_eq!(act(&mut cpu, discard(SOUTH, "z1")), Reply::Hule);
    }

    #[test]
    fn it_calls_a_discard() {
        let mut cpu = cpu("m123p456s578z1122");
        assert_eq!(
            act(&mut cpu, discard(SOUTH, "z1")),
            Reply::Fulou(call("z111+"))
        );
    }

    fn at_the_end_of_the_wall(cpu: &mut Player<Player0201>, draws: u8) {
        for _ in 0..draws {
            act(cpu, zimo(SOUTH, None));
        }
    }

    fn declaring(own_hand: &str) -> Player<Player0201> {
        let rule = Rule {
            noten_declaration: true,
            ..Rule::default()
        };
        cpu_with(rule, own_hand)
    }

    #[test]
    fn it_declares_tenpai_at_the_end_on_its_own_discard() {
        let mut cpu = declaring("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 69);
        act(&mut cpu, zimo(OWN, Some("z3")));
        assert_eq!(act(&mut cpu, discard(OWN, "z3")), Reply::Daopai);
    }

    #[test]
    fn it_declares_tenpai_at_the_end_on_another_seats_discard() {
        let mut cpu = declaring("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 70);
        assert_eq!(act(&mut cpu, discard(SOUTH, "z3")), Reply::Daopai);
    }

    #[test]
    fn it_does_not_declare_tenpai_when_the_rule_does_not_allow_it() {
        let mut cpu = cpu("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 70);
        assert_eq!(act(&mut cpu, discard(SOUTH, "z3")), Reply::None);
    }

    #[test]
    fn it_discards_after_its_own_call() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, discard(SOUTH, "z1"));
        assert_eq!(act(&mut cpu, fulou(OWN, "z111+")), hand_discard("z3"));
        assert_eq!(remaining(&cpu, "z1"), 1);
    }

    #[test]
    fn it_does_not_discard_after_its_own_daiminkan() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, discard(SOUTH, "z1"));
        assert_eq!(act(&mut cpu, fulou(OWN, "z1111+")), Reply::None);
    }

    #[test]
    fn another_seats_call_is_counted() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, discard(WEST, "z3"));
        assert_eq!(act(&mut cpu, fulou(SOUTH, "z333+")), Reply::None);
        assert_eq!(remaining(&cpu, "z3"), 0);
    }

    #[test]
    fn the_own_kan_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, zimo(OWN, Some("z1")));
        assert_eq!(act(&mut cpu, gang(OWN, "z1111")), Reply::None);
    }

    #[test]
    fn another_seats_kan_is_counted() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, zimo(SOUTH, None));
        assert_eq!(act(&mut cpu, gang(SOUTH, "z3333")), Reply::None);
        assert_eq!(remaining(&cpu, "z3"), 0);
    }

    #[test]
    fn it_wins_by_chankan() {
        let mut cpu = cpu("m13p456s789z12,z222=");
        act(&mut cpu, discard(WEST, "m2"));
        act(&mut cpu, fulou(SOUTH, "m222+"));
        act(&mut cpu, zimo(OWN, Some("z1")));
        let tenpai = testing::dapai(OWN, "z2", DiscardFrom::Hand, DiscardKind::Normal);
        act(&mut cpu, tenpai);
        assert_eq!(act(&mut cpu, gang(SOUTH, "m222+2")), Reply::Hule);
    }

    #[test]
    fn it_does_not_win_by_chankan_on_an_ankan() {
        let mut cpu = cpu("m13p456s789z11,z222=");
        act(&mut cpu, zimo(SOUTH, None));
        assert_eq!(act(&mut cpu, gang(SOUTH, "m2222")), Reply::None);
    }

    #[test]
    fn the_new_dora_indicator_is_counted_and_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1123");
        assert_eq!(act(&mut cpu, kaigang("z1")), Reply::None);
        assert_eq!(remaining(&cpu, "z1"), 1);
    }
}
