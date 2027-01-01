use super::ju::Ju;
use super::last;
use super::{Phase, Shared};
use crate::choice::is_tingpai;
use crate::message::{self, Message, PingjuKind, Reply};
use crate::rule::{DealerContinuation, GameLength};
use crate::seat::{Seats, Wind};
use crate::shoupai::{Shoupai, ShoupaiView};

/// 流局を通知して、返答を待つ状態。
pub(super) struct Pingju {
    ju: Ju,
    fenpei: Seats<i32>,
    lianzhuang: bool,
    no_game: bool,
}

/// 流し満貫の点数の増減。`winner` の席が満貫を得る。
fn nagashi_mangan_fenpei(winner: Wind) -> Seats<i32> {
    let mut fenpei = Seats::from([0; 4]);
    for wind in Wind::ALL {
        fenpei[wind] = if winner == Wind::East {
            if wind == winner { 12000 } else { -4000 }
        } else if wind == winner {
            8000
        } else if wind == Wind::East {
            -4000
        } else {
            -2000
        };
    }
    fenpei
}

/// 倒牌する席がない。
pub(super) fn no_shoupai() -> Seats<Option<Shoupai>> {
    Seats::from([None, None, None, None])
}

fn is_nagashi_mangan(ju: &Ju, wind: Wind) -> bool {
    ju.he[wind].iter().all(|discarded| {
        discarded.called_from.is_none() && discarded.discard.tile.kind().is_yaojiu()
    })
}

/// 流し満貫の席があれば、その点数の増減。複数の席が成立すれば合算する。
fn nagashi_mangan(ju: &Ju) -> Option<Seats<i32>> {
    let mut total = None;
    for winner in Wind::ALL {
        if !is_nagashi_mangan(ju, winner) {
            continue;
        }
        let total = total.get_or_insert(Seats::from([0; 4]));
        let one = nagashi_mangan_fenpei(winner);
        for wind in Wind::ALL {
            total[wind] += one[wind];
        }
    }
    total
}

/// 聴牌して手牌を倒す席と、親の聴牌による連荘か。
fn tingpai_shoupai(ju: &Ju, shared: &Shared) -> (Seats<Option<Shoupai>>, bool) {
    let rule = &shared.rule;
    let mut shoupai = no_shoupai();
    let mut lianzhuang = false;
    for wind in Wind::ALL {
        let seat_shoupai = &ju.shoupai[wind];
        let declared = shared.reply[ju.seating.player_id(wind)] == Reply::Daopai;
        if rule.noten_declaration && !declared && !seat_shoupai.is_lizhi() {
            continue;
        }
        if !rule.noten_penalty
            && (rule.dealer_continuation != DealerContinuation::Tingpai || wind != Wind::East)
            && !seat_shoupai.is_lizhi()
        {
            continue;
        }
        if let Shoupai::WaitingZimo(waiting) = seat_shoupai
            && is_tingpai(waiting)
        {
            shoupai[wind] = Some(seat_shoupai.clone());
            lianzhuang |=
                rule.dealer_continuation == DealerContinuation::Tingpai && wind == Wind::East;
        }
    }
    (shoupai, lianzhuang)
}

/// ノーテン罰符の点数の増減。聴牌の席が3000点を分け合う。
fn noten_penalty_fenpei(shoupai: &Seats<Option<Shoupai>>) -> Seats<i32> {
    let n_tingpai = Wind::ALL
        .into_iter()
        .filter(|&wind| shoupai[wind].is_some())
        .count() as i32;
    let mut fenpei = Seats::from([0; 4]);
    if 0 < n_tingpai && n_tingpai < 4 {
        for wind in Wind::ALL {
            fenpei[wind] = if shoupai[wind].is_some() {
                3000 / n_tingpai
            } else {
                -3000 / (4 - n_tingpai)
            };
        }
    }
    fenpei
}

/// 荒牌平局（流し満貫を含む）を通知する。
pub(super) fn enter(ju: Ju, shared: &mut Shared) -> Phase {
    let rule = &shared.rule;
    let (shoupai, mut lianzhuang) = tingpai_shoupai(&ju, shared);
    let nagashi = rule.nagashi_mangan.then(|| nagashi_mangan(&ju)).flatten();
    let (kind, fenpei) = match nagashi {
        Some(fenpei) => (PingjuKind::NagashiMangan, fenpei),
        None if rule.noten_penalty => (PingjuKind::Exhaustive, noten_penalty_fenpei(&shoupai)),
        None => (PingjuKind::Exhaustive, Seats::from([0; 4])),
    };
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
    shoupai: Seats<Option<Shoupai>>,
    shared: &mut Shared,
) -> Phase {
    announce(ju, kind, shoupai, Seats::from([0; 4]), true, true, shared)
}

fn announce(
    ju: Ju,
    kind: PingjuKind,
    shoupai: Seats<Option<Shoupai>>,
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
        shared.round.jicun.changbang += 1;
        last::last(shared, self.lianzhuang, self.no_game)
    }
}
