use super::ju::Ju;
use super::{Phase, Shared};
use crate::choice::is_tenpai;
use crate::hand::Hand;
use crate::message::{self, Message, PingjuKind, Reply};
use crate::rule::{DealerContinuation, GameLength};
use crate::seat::{Seats, Wind};

/// 荒牌平局を通知して、返答を待つ状態。
pub(super) struct Pingju {
    ju: Ju,
    fenpei: Seats<i32>,
    #[expect(dead_code, reason = "局の移り変わり（Task 7）で使う")]
    lianzhuang: bool,
}

pub(super) fn enter(ju: Ju, shared: &mut Shared) -> Phase {
    let rule = &shared.rule;
    let mut shoupai: Seats<Option<Hand>> = Seats::from([None, None, None, None]);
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
    let mut fenpei = Seats::from([0; 4]);
    if rule.noten_penalty && 0 < n_tingpai && n_tingpai < 4 {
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
    let message = Message::Pingju(message::Pingju {
        kind: PingjuKind::Exhaustive,
        shoupai,
        fenpei,
    });
    let messages = ju.to_all(&message);
    let phase = Phase::Pingju(Pingju {
        ju,
        fenpei,
        lianzhuang,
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
