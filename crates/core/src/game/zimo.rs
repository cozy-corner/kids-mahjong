use super::hule::{self, Cause};
use super::ju::{Ju, zimo_shoupai};
use super::pingju::no_shoupai;
use super::{Phase, Shared, Utterance, dapai, gang, pingju};
use crate::choice::{Diyizimo, allow_lizhi_with, allow_pingju, get_dapai, get_gang_mianzi};
use crate::fulou::Fulou;
use crate::message::{Message, PingjuKind, Reply, ZimoAll};
use crate::seat::{PlayerId, Seats, Wind};
use crate::shoupai::DiscardKind;
use std::collections::VecDeque;

/// ツモ（嶺上ツモを含む）を通知して、返答を待つ状態。
pub(super) struct Zimo {
    ju: Ju,
    lunban: Wind,
    cause: Cause,
}

pub(super) fn zimo(mut ju: Ju, lunban: Wind, shared: &mut Shared) -> Phase {
    let tile = ju.shan.zimo();
    ju.shoupai[lunban] = zimo_shoupai(ju.shoupai[lunban].clone(), tile);
    let all = ZimoAll {
        menfeng: lunban,
        tile,
    };
    let messages = ju.to_each(|wind| Message::Zimo(all.view_for(wind)));
    let phase = Phase::Zimo(Zimo {
        ju,
        lunban,
        cause: Cause::Zimo,
    });
    shared.call_players(&phase, messages);
    phase
}

pub(super) fn gangzimo(mut ju: Ju, lunban: Wind, fulou: Fulou, shared: &mut Shared) -> Phase {
    ju.diyizimo = Diyizimo::No;
    ju.yifa = Seats::from([false; 4]);
    let tile = ju.shan.gangzimo();
    ju.shoupai[lunban] = zimo_shoupai(ju.shoupai[lunban].clone(), tile);
    if !shared.rule.kan_dora_delayed || matches!(fulou, Fulou::Ankan(_)) {
        ju.kaigang(shared);
    }
    let all = ZimoAll {
        menfeng: lunban,
        tile,
    };
    let messages = ju.to_each(|wind| Message::Gangzimo(all.view_for(wind)));
    let phase = Phase::Zimo(Zimo {
        ju,
        lunban,
        cause: Cause::Lingshang,
    });
    shared.call_players(&phase, messages);
    phase
}

impl Zimo {
    pub(super) fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        let menfeng = self.ju.seating.menfeng(id);
        if menfeng != self.lunban {
            return reply == Reply::None;
        }
        let shoupai = &self.ju.shoupai[menfeng];
        match reply {
            Reply::Hule => self.ju.allow_hule(shared, menfeng, self.lunban, self.cause),
            Reply::Gang(kan) => {
                get_gang_mianzi(&shared.rule, shoupai, self.ju.shan.paishu(), self.ju.n_gang)
                    .is_some_and(|kans| kans.contains(&kan))
            }
            Reply::Dapai(discard, kind) => {
                get_dapai(&shared.rule, shoupai).is_some_and(|d| d.contains(&discard))
                    && (kind == DiscardKind::Normal
                        || allow_lizhi_with(
                            &shared.rule,
                            shoupai,
                            discard,
                            self.ju.shan.paishu(),
                            shared.defen[id],
                        ))
            }
            Reply::Daopai => allow_pingju(&shared.rule, shoupai, self.ju.diyizimo),
            Reply::None | Reply::Fulou(_) => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Phase {
        let Zimo { ju, lunban, cause } = self;
        match ju.reply(shared, lunban) {
            Reply::Hule => {
                shared.say(lunban, Utterance::Zimo);
                hule::start(ju, lunban, cause, VecDeque::new(), shared)
            }
            Reply::Gang(kan) => {
                shared.say(lunban, Utterance::Gang);
                gang::enter(ju, lunban, kan, shared)
            }
            Reply::Dapai(discard, kind) => {
                if kind == DiscardKind::Riichi {
                    shared.say(lunban, Utterance::Lizhi);
                }
                dapai::enter(ju, lunban, discard, kind, shared)
            }
            Reply::Daopai => {
                let mut shoupai = no_shoupai();
                shoupai[lunban] = Some(ju.shoupai[lunban].clone());
                pingju::abortive(ju, PingjuKind::KyuushuKyuuhai, shoupai, shared)
            }
            reply => unreachable!("検査済みの返答でない: {reply:?}"),
        }
    }
}
