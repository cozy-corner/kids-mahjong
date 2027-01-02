use super::hule::{self, Cause};
use super::ju::Ju;
use super::{Shared, Status, Utterance, zimo};
use crate::message::{self, Message, Reply};
use crate::seat::{Feng, PlayerId};
use crate::shoupai::Shoupai;
use crate::shoupai::gang_shoupai;

/// 槓を通知して、返答を待つ状態。
pub(super) struct Gang {
    ju: Ju,
    lunban: Feng,
    gang: crate::fulou::Gang,
}

pub(super) fn enter(
    mut ju: Ju,
    lunban: Feng,
    gang: crate::fulou::Gang,
    shared: &mut Shared,
) -> Status {
    let Shoupai::AfterZimo(shoupai) = ju.shoupai[lunban].clone() else {
        panic!("ツモ牌がある");
    };
    ju.shoupai[lunban] = gang_shoupai(shoupai, gang).into();
    if ju.gang {
        ju.kaigang(shared);
    }
    ju.gang = true;
    ju.n_gang = ju.n_gang.increment();
    let message = Message::Gang(message::Gang {
        menfeng: lunban,
        m: gang,
    });
    let messages = ju.to_all(&message);
    let status = Status::Gang(Gang { ju, lunban, gang });
    shared.call_players(&status, messages);
    status
}

impl Gang {
    pub(super) fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        let menfeng = self.ju.seating.menfeng(id);
        if menfeng == self.lunban {
            return reply == Reply::None;
        }
        match (reply, self.gang) {
            (Reply::None, _) => true,
            (Reply::Hule, crate::fulou::Gang::Jiagang(jiagang)) => {
                self.ju
                    .allow_hule(shared, menfeng, self.lunban, Cause::Qianggang(jiagang))
            }
            _ => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Status {
        let Gang {
            mut ju,
            lunban,
            gang,
        } = self;
        let crate::fulou::Gang::Jiagang(jiagang) = gang else {
            return zimo::gangzimo(ju, lunban, gang.into(), shared);
        };
        let hule = ju.collect_rong(shared, lunban, jiagang.added());
        for &feng in &hule {
            shared.say(feng, Utterance::Rong);
        }
        if hule.is_empty() {
            zimo::gangzimo(ju, lunban, gang.into(), shared)
        } else {
            hule::start(ju, lunban, Cause::Qianggang(jiagang), hule, shared)
        }
    }
}
