use super::ju::Ju;
use super::{Shared, Status, dapai, zimo};
use crate::choice::Diyizimo;
use crate::fulou::FulouMianzi;
use crate::message::{self, Message, Reply};
use crate::seat::{PlayerId, Seats, Wind};
use crate::shoupai::fulou_shoupai;
use crate::shoupai::{DapaiKind, Shoupai};

/// 副露を通知して、返答を待つ状態。
pub(super) struct Fulou {
    ju: Ju,
    lunban: Wind,
    fulou: FulouMianzi,
}

pub(super) fn enter(
    mut ju: Ju,
    menfeng: Wind,
    from: Wind,
    fulou: FulouMianzi,
    shared: &mut Shared,
) -> Status {
    ju.diyizimo = Diyizimo::No;
    ju.yifa = Seats::from([false; 4]);
    ju.he[from].fulou(fulou);
    let Shoupai::WaitingZimo(shoupai) = ju.shoupai[menfeng].clone() else {
        panic!("ツモ牌か副露直後の牌がある");
    };
    ju.shoupai[menfeng] = fulou_shoupai(shoupai, fulou);
    if matches!(fulou, FulouMianzi::Daminggang(_)) {
        ju.gang = true;
        ju.n_gang = ju.n_gang.increment();
    }
    let message = Message::Fulou(message::Fulou { menfeng, m: fulou });
    let messages = ju.to_all(&message);
    let status = Status::Fulou(Fulou {
        ju,
        lunban: menfeng,
        fulou,
    });
    shared.call_players(&status, messages);
    status
}

impl Fulou {
    pub(super) fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        let menfeng = self.ju.seating.menfeng(id);
        if matches!(self.fulou, FulouMianzi::Daminggang(_)) || menfeng != self.lunban {
            return reply == Reply::None;
        }
        match reply {
            Reply::Dapai(dapai, DapaiKind::Normal) => self
                .ju
                .try_dapai(shared, menfeng, dapai, DapaiKind::Normal)
                .is_some(),
            _ => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Status {
        let Fulou { ju, lunban, fulou } = self;
        if matches!(fulou, FulouMianzi::Daminggang(_)) {
            return zimo::gangzimo(ju, lunban, fulou.into(), shared);
        }
        match ju.reply(shared, lunban) {
            Reply::Dapai(dapai, kind) => {
                let result = ju
                    .try_dapai(shared, lunban, dapai, kind)
                    .expect("検査済みの返答");
                dapai::enter(ju, lunban, result, shared)
            }
            reply => unreachable!("検査済みの返答でない: {reply:?}"),
        }
    }
}
