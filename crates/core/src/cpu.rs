//! CPU の席。

mod v0201;

pub use v0201::Cpu0201;

use crate::choice::Diyizimo;
use crate::game::{self, Response};
use crate::hand::{Discard, DiscardKind};
use crate::hule::{Ron, Win};
use crate::meld::{Call, Kan, Relative};
use crate::message::{Message, Reply, Zimo};
use crate::player;
use crate::seat::Wind;
use crate::tile::Tile;
use crate::yaku::Heavenly;

/// CPU の判断。
pub trait Strategy {
    /// 和了するか。`win` は和了の種類で、ツモもロンも含む。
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
            (Some(player), _) => {
                player.on_message(msg);
                player
            }
            (None, _) => panic!("開局の通知の前に通知が届いた"),
        };
        self.strategy.on_message(player, msg);
        Response::Reply(reply(&self.strategy, player, msg))
    }
}

fn reply(strategy: &impl Strategy, player: &player::Player, msg: &Message) -> Reply {
    let own = player.menfeng();
    match msg {
        Message::Zimo(zimo) | Message::Gangzimo(zimo) if zimo.menfeng == own => {
            reply_to_zimo(strategy, player, zimo, matches!(msg, Message::Gangzimo(_)))
        }
        Message::Dapai(dapai) if dapai.menfeng == own => {
            if strategy.select_daopai(player) {
                Reply::Daopai
            } else {
                Reply::None
            }
        }
        Message::Dapai(dapai) => {
            let tile = dapai.discard.tile;
            let from = relative(own, dapai.menfeng);
            let ron = Ron { tile, from };
            let win = if player.model().paishu().is_empty() {
                Win::Houtei(ron)
            } else {
                Win::Ron(ron)
            };
            if strategy.select_hule(player, win) {
                Reply::Hule
            } else if let Some(call) = strategy.select_fulou(player, tile, from) {
                Reply::Fulou(call)
            } else if strategy.select_daopai(player) {
                Reply::Daopai
            } else {
                Reply::None
            }
        }
        Message::Fulou(fulou)
            if fulou.menfeng == own && !matches!(fulou.meld, Call::Daiminkan(_)) =>
        {
            let (discard, kind) = strategy.select_dapai(player);
            Reply::Dapai(discard, kind)
        }
        Message::Gang(gang) if gang.menfeng != own => match gang.meld {
            Kan::Kakan(kakan) => {
                let ron = Ron {
                    tile: kakan.added(),
                    from: relative(own, gang.menfeng),
                };
                if strategy.select_hule(player, Win::Chankan(ron)) {
                    Reply::Hule
                } else {
                    Reply::None
                }
            }
            Kan::Ankan(_) => Reply::None,
        },
        _ => Reply::None,
    }
}

fn reply_to_zimo(
    strategy: &impl Strategy,
    player: &player::Player,
    zimo: &Zimo,
    gangzimo: bool,
) -> Reply {
    debug_assert_eq!(zimo.menfeng, player.menfeng());
    if strategy.select_hule(player, zimo_win(player, gangzimo)) {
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
