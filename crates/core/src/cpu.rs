//! CPU の席。

mod player_0102;
mod player_0201;

pub use player_0102::Player0102;
pub use player_0201::Player0201;

use crate::fulou::{FulouMianzi, Gang, Relative};
use crate::game::{self, Response};
use crate::hule::Hule;
use crate::message::{
    Dapai as DapaiMessage, Fulou as FulouMessage, Gang as GangMessage, Message, Reply, Zimo,
};
use crate::pai::Pai;
use crate::player;
use crate::seat::Feng;
use crate::shoupai::{Dapai, DapaiKind, Shoupai, WaitingZimo, dapai_shoupai};

/// CPU の判断。
pub trait Strategy {
    /// 和了するか。`hule_kind` は和了の種類で、ツモもロンも含む。
    fn select_hule(&self, player: &player::Player, hule_kind: Hule) -> bool;

    /// 九種九牌で流局にするか。
    fn select_pingju(&self, player: &player::Player) -> bool;

    /// 他家 `from` の打牌 `pai` を副露するなら、その副露。
    fn select_fulou(
        &self,
        player: &player::Player,
        pai: Pai,
        from: Relative,
    ) -> Option<FulouMianzi>;

    /// カンするなら、そのカン。
    fn select_gang(&self, player: &player::Player) -> Option<Gang>;

    /// 打牌。リーチするなら `DapaiKind::Lizhi`。
    fn select_dapai(&self, player: &player::Player) -> (Dapai, DapaiKind);

    /// 流局でノーテン宣言（倒牌）するか。
    fn select_daopai(&self, player: &player::Player) -> bool;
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
        let strategy = &self.strategy;
        Response::Reply(player.action(msg, |player| match msg {
            Message::Zimo(zimo) => action_zimo(strategy, player, zimo, false),
            Message::Gangzimo(zimo) => action_zimo(strategy, player, zimo, true),
            Message::Dapai(dapai) => action_dapai(strategy, player, dapai, msg),
            Message::Fulou(fulou) => action_fulou(strategy, player, fulou),
            Message::Gang(gang) => action_gang(strategy, player, gang, msg),
            _ => Reply::None,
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
    } else if strategy.select_hule(player, player.zimo_hule(gangzimo)) {
        Reply::Hule
    } else if strategy.select_pingju(player) {
        Reply::Daopai
    } else if let Some(gang) = strategy.select_gang(player) {
        Reply::Gang(gang)
    } else {
        let (dapai, kind) = strategy.select_dapai(player);
        Reply::Dapai(dapai, kind)
    }
}

fn action_dapai(
    strategy: &impl Strategy,
    player: &player::Player,
    dapai: &DapaiMessage,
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
    if hule_by_rong(strategy, player, msg) {
        Reply::Hule
    } else if let Some(fulou) = strategy.select_fulou(player, dapai.dapai.pai, from) {
        Reply::Fulou(fulou)
    } else if declares_daopai(strategy, player) {
        Reply::Daopai
    } else {
        Reply::None
    }
}

fn action_fulou(strategy: &impl Strategy, player: &player::Player, fulou: &FulouMessage) -> Reply {
    if fulou.menfeng != player.menfeng() || matches!(fulou.m, FulouMianzi::Daminggang(_)) {
        Reply::None
    } else {
        let (dapai, kind) = strategy.select_dapai(player);
        Reply::Dapai(dapai, kind)
    }
}

fn action_gang(
    strategy: &impl Strategy,
    player: &player::Player,
    gang: &GangMessage,
    msg: &Message,
) -> Reply {
    if gang.menfeng != player.menfeng() && hule_by_rong(strategy, player, msg) {
        Reply::Hule
    } else {
        Reply::None
    }
}

fn declares_daopai(strategy: &impl Strategy, player: &player::Player) -> bool {
    strategy.select_daopai(player) && player.allow_no_daopai(player.shoupai())
}

fn hule_by_rong(strategy: &impl Strategy, player: &player::Player, msg: &Message) -> bool {
    player
        .rong_hule(msg)
        .is_some_and(|hule_kind| strategy.select_hule(player, hule_kind))
}

fn relative(own: Feng, other: Feng) -> Relative {
    own.relative_to(other).expect("他家")
}

fn after_dapai(shoupai: &Shoupai, dapai: Dapai) -> WaitingZimo {
    dapai_shoupai(shoupai.clone(), dapai, DapaiKind::Normal)
}

fn lizhi_seats(player: &player::Player) -> Vec<Feng> {
    Feng::ALL
        .into_iter()
        .filter(|&seat| player.model().open_shoupai(seat).is_lizhi())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::NGang;
    use crate::game::Player as _;
    use crate::message::testing::{self, fulou, fulou_mianzi, gang, gang_of, kaigang, pai, zimo};
    use crate::rule::Rule;
    use crate::shoupai::DapaiFrom;
    use crate::suanpai::SuanPai;

    const OWN: Feng = Feng::East;
    const SOUTH: Feng = Feng::South;
    const WEST: Feng = Feng::West;

    fn cpu(own_shoupai: &str) -> Player<Player0201> {
        cpu_with(Rule::default(), own_shoupai)
    }

    fn cpu_with(rule: Rule, own_shoupai: &str) -> Player<Player0201> {
        let mut cpu = Player::new(Player0201::new());
        assert_eq!(act(&mut cpu, testing::kaiju(rule)), Reply::None);
        let qipai = testing::qipai(Feng::East, 0, "m1", own_shoupai);
        assert_eq!(act(&mut cpu, qipai), Reply::None);
        cpu
    }

    fn act(cpu: &mut Player<Player0201>, message: Message) -> Reply {
        match cpu.action(&message) {
            Response::Reply(reply) => reply,
            Response::Pending => panic!("CPU は返答を待たない"),
        }
    }

    fn moqie_message(menfeng: Feng, s: &str) -> Message {
        testing::dapai(menfeng, s, DapaiFrom::Moqie, DapaiKind::Normal)
    }

    fn shouqie_dapai(s: &str) -> Reply {
        Reply::Dapai(
            Dapai {
                pai: pai(s),
                from: DapaiFrom::Shouqie,
            },
            DapaiKind::Normal,
        )
    }

    fn remaining(cpu: &Player<Player0201>, s: &str) -> u8 {
        SuanPai::new(cpu.player.as_ref().unwrap()).paishu(pai(s).kind())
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
    fn a_lingshang_draw_counts_a_gang_and_is_replied() {
        let mut cpu = cpu("m123p456s789z2,z1111");
        let lingshang = Message::Gangzimo(Zimo {
            menfeng: OWN,
            pai: Some(pai("z3")),
        });
        assert!(matches!(act(&mut cpu, lingshang), Reply::Dapai(..)));
        assert_eq!(own_n_gang(&cpu), NGang::ZERO.increment());
    }

    #[test]
    fn it_can_hule_by_tsumo() {
        let mut cpu = cpu("m123p456s789z1122");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("z2"))), Reply::Hule);
    }

    #[test]
    fn it_can_hule_by_lingshang() {
        let mut cpu = cpu("m123p456s789z1,z222=2");
        let lingshang = Message::Gangzimo(Zimo {
            menfeng: OWN,
            pai: Some(pai("z1")),
        });
        assert_eq!(act(&mut cpu, lingshang), Reply::Hule);
    }

    #[test]
    fn it_aborts_with_nine_kinds() {
        let mut cpu = cpu("m19p234s56z123456");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("z7"))), Reply::Daopai);
    }

    #[test]
    fn it_declares_a_gang() {
        let mut cpu = cpu("m123p456s789z1222");
        assert_eq!(
            act(&mut cpu, zimo(OWN, Some("z2"))),
            Reply::Gang(gang_of("z2222"))
        );
    }

    #[test]
    fn it_discards() {
        let mut cpu = cpu("m26789p24s2449z57");
        assert_eq!(act(&mut cpu, zimo(OWN, Some("m4"))), shouqie_dapai("z7"));
    }

    #[test]
    fn the_own_discard_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, zimo(OWN, Some("z1")));
        assert_eq!(act(&mut cpu, moqie_message(OWN, "z1")), Reply::None);
    }

    #[test]
    fn another_seats_discard_is_counted() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, zimo(SOUTH, None));
        act(&mut cpu, moqie_message(SOUTH, "z1"));
        assert_eq!(remaining(&cpu, "z1"), 1);
    }

    #[test]
    fn it_can_hule_by_ron() {
        let mut cpu = cpu("m123p456s789z1122");
        assert_eq!(act(&mut cpu, moqie_message(SOUTH, "z1")), Reply::Hule);
    }

    #[test]
    fn it_calls_a_discard() {
        let mut cpu = cpu("m123p456s578z1122");
        assert_eq!(
            act(&mut cpu, moqie_message(SOUTH, "z1")),
            Reply::Fulou(fulou_mianzi("z111+"))
        );
    }

    fn at_the_end_of_the_wall(cpu: &mut Player<Player0201>, draws: u8) {
        for _ in 0..draws {
            act(cpu, zimo(SOUTH, None));
        }
    }

    fn declaring(own_shoupai: &str) -> Player<Player0201> {
        let rule = Rule {
            noten_declaration: true,
            ..Rule::default()
        };
        cpu_with(rule, own_shoupai)
    }

    #[test]
    fn it_declares_tenpai_at_the_end_on_its_own_discard() {
        let mut cpu = declaring("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 69);
        act(&mut cpu, zimo(OWN, Some("z3")));
        assert_eq!(act(&mut cpu, moqie_message(OWN, "z3")), Reply::Daopai);
    }

    #[test]
    fn it_declares_tenpai_at_the_end_on_another_seats_discard() {
        let mut cpu = declaring("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 70);
        assert_eq!(act(&mut cpu, moqie_message(SOUTH, "z3")), Reply::Daopai);
    }

    #[test]
    fn it_does_not_declare_tenpai_when_the_rule_does_not_allow_it() {
        let mut cpu = cpu("m123p456s789z1122");
        at_the_end_of_the_wall(&mut cpu, 70);
        assert_eq!(act(&mut cpu, moqie_message(SOUTH, "z3")), Reply::None);
    }

    #[test]
    fn it_discards_after_its_own_call() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, moqie_message(SOUTH, "z1"));
        assert_eq!(act(&mut cpu, fulou(OWN, "z111+")), shouqie_dapai("z3"));
        assert_eq!(remaining(&cpu, "z1"), 1);
    }

    #[test]
    fn it_does_not_discard_after_its_own_daminggang() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, moqie_message(SOUTH, "z1"));
        assert_eq!(act(&mut cpu, fulou(OWN, "z1111+")), Reply::None);
    }

    #[test]
    fn another_seats_call_is_counted() {
        let mut cpu = cpu("m123p456s789z1123");
        act(&mut cpu, moqie_message(WEST, "z3"));
        assert_eq!(act(&mut cpu, fulou(SOUTH, "z333+")), Reply::None);
        assert_eq!(remaining(&cpu, "z3"), 0);
    }

    #[test]
    fn the_own_gang_gets_no_reply() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, zimo(OWN, Some("z1")));
        assert_eq!(act(&mut cpu, gang(OWN, "z1111")), Reply::None);
    }

    #[test]
    fn another_seats_gang_is_counted() {
        let mut cpu = cpu("m123p456s789z1112");
        act(&mut cpu, zimo(SOUTH, None));
        assert_eq!(act(&mut cpu, gang(SOUTH, "z3333")), Reply::None);
        assert_eq!(remaining(&cpu, "z3"), 0);
    }

    #[test]
    fn it_can_hule_by_qianggang() {
        let mut cpu = cpu("m13p456s789z12,z222=");
        act(&mut cpu, moqie_message(WEST, "m2"));
        act(&mut cpu, fulou(SOUTH, "m222+"));
        act(&mut cpu, zimo(OWN, Some("z1")));
        let tingpai = testing::dapai(OWN, "z2", DapaiFrom::Shouqie, DapaiKind::Normal);
        act(&mut cpu, tingpai);
        assert_eq!(act(&mut cpu, gang(SOUTH, "m222+2")), Reply::Hule);
    }

    #[test]
    fn it_does_not_hule_by_qianggang_on_an_angang() {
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
