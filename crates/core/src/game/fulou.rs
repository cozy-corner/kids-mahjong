use super::ju::Ju;
use super::{Phase, Shared, dapai, zimo};
use crate::choice::{Diyizimo, get_dapai};
use crate::hand::fulou_shoupai;
use crate::hand::{DiscardKind, Hand};
use crate::message::{self, Message, Reply};
use crate::mianzi::Call;
use crate::seat::{PlayerId, Seats, Wind};

/// 副露を通知して、返答を待つ状態。
pub(super) struct Fulou {
    ju: Ju,
    lunban: Wind,
    call: Call,
}

pub(super) fn enter(
    mut ju: Ju,
    menfeng: Wind,
    from: Wind,
    call: Call,
    shared: &mut Shared,
) -> Phase {
    ju.diyizimo = Diyizimo::No;
    ju.yifa = Seats::from([false; 4]);
    ju.he[from].fulou(call);
    let Hand::WaitingZimo(hand) = ju.shoupai[menfeng].clone() else {
        panic!("ツモ牌か副露直後の牌がある");
    };
    ju.shoupai[menfeng] = fulou_shoupai(hand, call);
    if matches!(call, Call::Daiminkan(_)) {
        ju.gang = true;
        ju.n_gang = ju.n_gang.increment();
    }
    let message = Message::Fulou(message::Fulou {
        menfeng,
        mianzi: call,
    });
    let messages = ju.to_all(&message);
    let phase = Phase::Fulou(Fulou {
        ju,
        lunban: menfeng,
        call,
    });
    shared.call_players(&phase, messages);
    phase
}

impl Fulou {
    pub(super) fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        let menfeng = self.ju.seating.menfeng(id);
        if matches!(self.call, Call::Daiminkan(_)) || menfeng != self.lunban {
            return reply == Reply::None;
        }
        match reply {
            Reply::Dapai(discard, DiscardKind::Normal) => {
                get_dapai(&shared.rule, &self.ju.shoupai[menfeng])
                    .is_some_and(|d| d.contains(&discard))
            }
            _ => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Phase {
        let Fulou { ju, lunban, call } = self;
        if matches!(call, Call::Daiminkan(_)) {
            return zimo::gangzimo(ju, lunban, call.into(), shared);
        }
        match ju.reply(shared, lunban) {
            Reply::Dapai(discard, kind) => dapai::enter(ju, lunban, discard, kind, shared),
            reply => unreachable!("検査済みの返答でない: {reply:?}"),
        }
    }
}
