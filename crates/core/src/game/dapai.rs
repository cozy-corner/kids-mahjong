use super::hule::{self, Cause};
use super::ju::{Fengpai, Ju, OTHERS};
use super::pingju::no_shoupai;
use super::{Phase, Shared, Utterance, fulou, pingju, zimo};
use crate::choice::{
    Diyizimo, NengRong, allow_no_daopai, get_chi_mianzi, get_daiminkan_mianzi, get_peng_mianzi,
};
use crate::fulou::Fulou;
use crate::fulou::{Call, Relative};
use crate::hule::RiichiKind;
use crate::message::{self, Message, PingjuKind, Reply};
use crate::rule::SimultaneousWins;
use crate::seat::{PlayerId, Seats, Wind};
use crate::shoupai::{Discard, DiscardKind, Shoupai, ShoupaiView, dapai_shoupai};
use crate::xiangting::{tingpai, xiangting};

/// 打牌を通知して、返答を待つ状態。
pub(super) struct Dapai {
    ju: Ju,
    lunban: Wind,
    discard: Discard,
    kind: DiscardKind,
}

pub(super) fn enter(
    mut ju: Ju,
    lunban: Wind,
    discard: Discard,
    kind: DiscardKind,
    shared: &mut Shared,
) -> Phase {
    ju.yifa[lunban] = false;
    ju.fengpai = ju.fengpai.dapai(ju.diyizimo, discard.tile);
    if !ju.shoupai[lunban].is_riichi() {
        ju.neng_rong[lunban] = NengRong::Yes;
    }
    let shoupai = Shoupai::from(dapai_shoupai(ju.shoupai[lunban].clone(), discard, kind));
    ju.he[lunban].dapai(discard, kind);
    if kind == DiscardKind::Riichi {
        ju.lizhi[lunban] = Some(if ju.diyizimo == Diyizimo::Yes {
            RiichiKind::Double
        } else {
            RiichiKind::Single
        });
        ju.yifa[lunban] = shared.rule.ippatsu;
    }
    if let Shoupai::WaitingZimo(waiting) = &shoupai
        && xiangting(waiting).get() == 0
        && tingpai(waiting)
            .into_iter()
            .any(|tile| ju.he[lunban].find(tile))
    {
        ju.neng_rong[lunban] = NengRong::Furiten;
    }
    ju.shoupai[lunban] = shoupai;
    if ju.gang {
        ju.kaigang(shared);
    }
    let message = Message::Dapai(message::Dapai {
        menfeng: lunban,
        discard,
        kind,
    });
    let messages = ju.to_all(&message);
    let phase = Phase::Dapai(Dapai {
        ju,
        lunban,
        discard,
        kind,
    });
    shared.call_players(&phase, messages);
    phase
}

/// 4つ目の槓が出て、4つとも1人の槓ではない（四槓子の可能性がない）か。
fn is_four_kan_draw(ju: &Ju) -> bool {
    let kans = |wind| {
        ju.shoupai[wind]
            .melds()
            .iter()
            .filter(|fulou| !matches!(fulou, Fulou::Chi(_) | Fulou::Peng(_)))
            .count()
    };
    ju.n_gang.is_max() && Wind::ALL.iter().all(|&wind| kans(wind) < 4)
}

impl Dapai {
    pub(super) fn is_valid(&self, shared: &Shared, id: PlayerId, reply: Reply) -> bool {
        let menfeng = self.ju.seating.menfeng(id);
        let paishu = self.ju.shan.paishu();
        let Some(from) = menfeng.relative_to(self.lunban) else {
            return reply == Reply::None
                || (reply == Reply::Daopai
                    && allow_no_daopai(&shared.rule, &self.ju.shoupai[menfeng], paishu));
        };
        let tile = self.discard.tile;
        let shoupai = &self.ju.shoupai[menfeng];
        match reply {
            Reply::None => true,
            Reply::Hule => self
                .ju
                .allow_hule(shared, menfeng, self.lunban, Cause::Dapai(tile)),
            Reply::Daopai => allow_no_daopai(&shared.rule, shoupai, paishu),
            Reply::Fulou(Call::Chi(chi)) => {
                menfeng == self.lunban.shift(Relative::Next)
                    && get_chi_mianzi(&shared.rule, shoupai, tile, Relative::Prev, paishu)
                        .is_some_and(|chis| chis.contains(&chi))
            }
            Reply::Fulou(Call::Peng(peng)) => get_peng_mianzi(shoupai, tile, from, paishu)
                .is_some_and(|pengs| pengs.contains(&peng)),
            Reply::Fulou(Call::Daiminkan(kan)) => {
                get_daiminkan_mianzi(shoupai, tile, from, paishu, self.ju.n_gang)
                    .is_some_and(|kans| kans.contains(&kan))
            }
            Reply::Gang(_) | Reply::Dapai(..) => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Phase {
        let Dapai {
            mut ju,
            lunban,
            discard,
            kind,
        } = self;
        let winners = ju.collect_rons(shared, lunban, discard.tile);
        for &wind in &winners {
            shared.say(wind, Utterance::Rong);
        }
        if winners.len() == 3 && shared.rule.simultaneous_wins == SimultaneousWins::Double {
            let mut shoupai = no_shoupai();
            for &wind in &winners {
                shoupai[wind] = Some(ju.shoupai[wind].clone());
            }
            return pingju::abortive(ju, PingjuKind::TripleRon, shoupai, shared);
        }
        if !winners.is_empty() {
            return hule::start(ju, lunban, Cause::Dapai(discard.tile), winners, shared);
        }
        if kind == DiscardKind::Riichi {
            shared.defen[ju.seating.player_id(lunban)] -= 1000;
            shared.round.deposits.riichi_sticks += 1;
            if shared.rule.abortive_draws && Wind::ALL.iter().all(|&wind| ju.lizhi[wind].is_some())
            {
                let shoupai = Seats::from(Wind::ALL.map(|wind| Some(ju.shoupai[wind].clone())));
                return pingju::abortive(ju, PingjuKind::FourRiichi, shoupai, shared);
            }
        }
        if ju.diyizimo == Diyizimo::Yes && lunban == Wind::North {
            ju.diyizimo = Diyizimo::No;
            if matches!(ju.fengpai, Fengpai::Same(_)) {
                return pingju::abortive(ju, PingjuKind::FourWinds, no_shoupai(), shared);
            }
        }
        if shared.rule.abortive_draws && is_four_kan_draw(&ju) {
            return pingju::abortive(ju, PingjuKind::FourKan, no_shoupai(), shared);
        }
        if ju.shan.paishu().is_empty() {
            return pingju::enter(ju, shared);
        }
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if let Reply::Fulou(call @ (Call::Peng(_) | Call::Daiminkan(_))) =
                ju.reply(shared, menfeng)
            {
                let utterance = match call {
                    Call::Peng(_) => Utterance::Peng,
                    _ => Utterance::Gang,
                };
                shared.say(menfeng, utterance);
                return fulou::enter(ju, menfeng, lunban, call, shared);
            }
        }
        let next = lunban.shift(Relative::Next);
        if let Reply::Fulou(call @ Call::Chi(_)) = ju.reply(shared, next) {
            shared.say(next, Utterance::Chi);
            return fulou::enter(ju, next, lunban, call, shared);
        }
        zimo::zimo(ju, next, shared)
    }
}
