use super::ju::Ju;
use super::{Phase, Shared};
use crate::choice::is_tenpai;
use crate::hand::Hand;
use crate::message::{self, Message, PingjuKind, Reply};
use crate::rule::{DealerContinuation, GameLength};
use crate::seat::{Seats, Wind};

/// 流局を通知して、返答を待つ状態。
pub(super) struct Pingju {
    ju: Ju,
    fenpei: Seats<i32>,
    #[expect(dead_code, reason = "局の移り変わり（Task 7）で使う")]
    lianzhuang: bool,
    #[expect(dead_code, reason = "局の移り変わり（Task 7）で使う")]
    no_game: bool,
}

/// 流し満貫の点数の増減。`winner` の席が満貫を得る。
fn nagashi_mangan_fenpei(winner: Wind) -> Seats<i32> {
    let mut fenpei = Seats::from([0; 4]);
    for wind in Wind::ALL {
        fenpei[wind] = match (winner == Wind::East, wind == winner, wind == Wind::East) {
            (true, true, _) => 12000,
            (true, false, _) => -4000,
            (false, true, _) => 8000,
            (false, false, true) => -4000,
            (false, false, false) => -2000,
        };
    }
    fenpei
}

/// 倒牌する席がない。
pub(super) fn no_hands() -> Seats<Option<Hand>> {
    Seats::from([None, None, None, None])
}

fn is_nagashi_mangan(ju: &Ju, wind: Wind) -> bool {
    ju.he[wind].iter().all(|discarded| {
        discarded.called_from.is_none() && discarded.discard.tile.kind().is_yaojiu()
    })
}

/// 荒牌平局（流し満貫を含む）を通知する。
pub(super) fn enter(ju: Ju, shared: &mut Shared) -> Phase {
    let rule = &shared.rule;
    let mut shoupai = no_hands();
    let mut n_tingpai = 0;
    let mut lianzhuang = false;
    for wind in Wind::ALL {
        let hand = &ju.shoupai[wind];
        let declared = shared.reply[ju.seating.player_id(wind)] == Reply::Daopai;
        if rule.noten_declaration && !declared && !hand.is_riichi() {
            continue;
        }
        if !rule.noten_penalty
            && (rule.dealer_continuation != DealerContinuation::Tenpai || wind != Wind::East)
            && !hand.is_riichi()
        {
            continue;
        }
        if let Hand::WaitingZimo(waiting) = hand
            && is_tenpai(waiting)
        {
            n_tingpai += 1;
            shoupai[wind] = Some(hand.clone());
            if rule.dealer_continuation == DealerContinuation::Tenpai && wind == Wind::East {
                lianzhuang = true;
            }
        }
    }
    let mut kind = PingjuKind::Exhaustive;
    let mut fenpei = Seats::from([0; 4]);
    if rule.nagashi_mangan {
        for winner in Wind::ALL {
            if is_nagashi_mangan(&ju, winner) {
                kind = PingjuKind::NagashiMangan;
                let one = nagashi_mangan_fenpei(winner);
                for wind in Wind::ALL {
                    fenpei[wind] += one[wind];
                }
            }
        }
    }
    if kind == PingjuKind::Exhaustive && rule.noten_penalty && 0 < n_tingpai && n_tingpai < 4 {
        for wind in Wind::ALL {
            fenpei[wind] = if shoupai[wind].is_some() {
                3000 / n_tingpai
            } else {
                -3000 / (4 - n_tingpai)
            };
        }
    }
    if rule.dealer_continuation == DealerContinuation::Noten
        || rule.game_length == GameLength::OneRound
    {
        lianzhuang = true;
    }
    announce(ju, kind, shoupai, fenpei, lianzhuang, false, shared)
}

/// 途中流局を通知する。`shoupai` は倒牌する席の手牌。
pub(super) fn abortive(
    ju: Ju,
    kind: PingjuKind,
    shoupai: Seats<Option<Hand>>,
    shared: &mut Shared,
) -> Phase {
    announce(ju, kind, shoupai, Seats::from([0; 4]), true, true, shared)
}

fn announce(
    ju: Ju,
    kind: PingjuKind,
    shoupai: Seats<Option<Hand>>,
    fenpei: Seats<i32>,
    lianzhuang: bool,
    no_game: bool,
    shared: &mut Shared,
) -> Phase {
    let message = Message::Pingju(message::Pingju {
        kind,
        shoupai,
        fenpei,
    });
    let messages = ju.to_all(&message);
    let phase = Phase::Pingju(Pingju {
        ju,
        fenpei,
        lianzhuang,
        no_game,
    });
    shared.call_players(&phase, messages);
    phase
}

impl Pingju {
    pub(super) fn is_valid(&self, reply: Reply) -> bool {
        reply == Reply::None
    }

    pub(super) fn next(self, shared: &mut Shared) -> Phase {
        shared.pay(&self.ju.seating, self.fenpei);
        shared.round.deposits.honba += 1;
        Phase::Finished
    }
}
