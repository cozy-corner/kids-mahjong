use super::hule::{self, Cause};
use super::ju::Ju;
use super::{Shared, Status, Utterance, zimo};
use crate::fulou::Kan;
use crate::message::{self, Message, Reply};
use crate::seat::{PlayerId, Wind};
use crate::shoupai::Shoupai;
use crate::shoupai::gang_shoupai;

/// 槓を通知して、返答を待つ状態。
pub(super) struct Gang {
    ju: Ju,
    lunban: Wind,
    gang: Kan,
}

pub(super) fn enter(mut ju: Ju, lunban: Wind, kan: Kan, shared: &mut Shared) -> Status {
    let Shoupai::AfterZimo(shoupai) = ju.shoupai[lunban].clone() else {
        panic!("ツモ牌がある");
    };
    ju.shoupai[lunban] = gang_shoupai(shoupai, kan).into();
    if ju.gang {
        ju.kaigang(shared);
    }
    ju.gang = true;
    ju.n_gang = ju.n_gang.increment();
    let message = Message::Gang(message::Gang {
        menfeng: lunban,
        m: kan,
    });
    let messages = ju.to_all(&message);
    let status = Status::Gang(Gang {
        ju,
        lunban,
        gang: kan,
    });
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
            (Reply::Hule, Kan::Kakan(kakan)) => {
                self.ju
                    .allow_hule(shared, menfeng, self.lunban, Cause::Qianggang(kakan))
            }
            _ => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Status {
        let Gang {
            mut ju,
            lunban,
            gang: kan,
        } = self;
        let Kan::Kakan(kakan) = kan else {
            return zimo::gangzimo(ju, lunban, kan.into(), shared);
        };
        let winners = ju.collect_rong(shared, lunban, kakan.added());
        for &wind in &winners {
            shared.say(wind, Utterance::Rong);
        }
        if winners.is_empty() {
            zimo::gangzimo(ju, lunban, kan.into(), shared)
        } else {
            hule::start(ju, lunban, Cause::Qianggang(kakan), winners, shared)
        }
    }
}
