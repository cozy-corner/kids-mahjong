use super::hule::{self, Cause};
use super::ju::{Fengpai, Ju, OTHERS};
use super::pingju::no_shoupai;
use super::{Shared, Status, Utterance, fulou, pingju, zimo};
use crate::choice::{
    DapaiResult, Diyizimo, NengRong, allow_no_daopai, get_chi_mianzi, get_daminggang_mianzi,
    get_peng_mianzi,
};
use crate::fulou::Fulou;
use crate::fulou::{FulouMianzi, Relative};
use crate::hule::LizhiKind;
use crate::message::{self, Message, PingjuKind, Reply};
use crate::rule::SimultaneousWins;
use crate::seat::{PlayerId, Seats, Wind};
use crate::shoupai::{DapaiKind, Shoupai, ShoupaiView};
use crate::xiangting::{tingpai, xiangting};

/// 打牌を通知して、返答を待つ状態。
pub(super) struct Dapai {
    ju: Ju,
    lunban: Wind,
    dapai: crate::shoupai::Dapai,
    kind: DapaiKind,
}

pub(super) fn enter(mut ju: Ju, lunban: Wind, result: DapaiResult, shared: &mut Shared) -> Status {
    let (dapai, kind, waiting) = result.into_parts();
    ju.yifa[lunban] = false;
    ju.fengpai = ju.fengpai.dapai(ju.diyizimo, dapai.pai);
    if !ju.shoupai[lunban].is_lizhi() {
        ju.neng_rong[lunban] = NengRong::Yes;
    }
    let shoupai = Shoupai::from(waiting);
    ju.he[lunban].dapai(dapai, kind);
    if kind == DapaiKind::Lizhi {
        ju.lizhi[lunban] = Some(if ju.diyizimo == Diyizimo::Yes {
            LizhiKind::Double
        } else {
            LizhiKind::Single
        });
        ju.yifa[lunban] = shared.rule.yifa;
    }
    if let Shoupai::WaitingZimo(waiting) = &shoupai
        && xiangting(waiting).get() == 0
        && tingpai(waiting)
            .into_iter()
            .any(|pai| ju.he[lunban].find(pai))
    {
        ju.neng_rong[lunban] = NengRong::Furiten;
    }
    ju.shoupai[lunban] = shoupai;
    if ju.gang {
        ju.kaigang(shared);
    }
    let message = Message::Dapai(message::Dapai {
        menfeng: lunban,
        dapai,
        kind,
    });
    let messages = ju.to_all(&message);
    let status = Status::Dapai(Dapai {
        ju,
        lunban,
        dapai,
        kind,
    });
    shared.call_players(&status, messages);
    status
}

/// 4つ目の槓が出て、4つとも1人の槓ではない（四槓子の可能性がない）か。
fn is_four_gang_draw(ju: &Ju) -> bool {
    let n_gang = |wind| {
        ju.shoupai[wind]
            .fulou_list()
            .iter()
            .filter(|fulou| !matches!(fulou, Fulou::Chi(_) | Fulou::Peng(_)))
            .count()
    };
    ju.n_gang.is_max() && Wind::ALL.iter().all(|&wind| n_gang(wind) < 4)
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
        let pai = self.dapai.pai;
        let shoupai = &self.ju.shoupai[menfeng];
        match reply {
            Reply::None => true,
            Reply::Hule => self
                .ju
                .allow_hule(shared, menfeng, self.lunban, Cause::Dapai(pai)),
            Reply::Daopai => allow_no_daopai(&shared.rule, shoupai, paishu),
            Reply::Fulou(FulouMianzi::Chi(chi)) => {
                menfeng == self.lunban.shift(Relative::Next)
                    && get_chi_mianzi(&shared.rule, shoupai, pai, Relative::Prev, paishu)
                        .is_some_and(|chis| chis.contains(&chi))
            }
            Reply::Fulou(FulouMianzi::Peng(peng)) => get_peng_mianzi(shoupai, pai, from, paishu)
                .is_some_and(|pengs| pengs.contains(&peng)),
            Reply::Fulou(FulouMianzi::Daminggang(gang)) => {
                get_daminggang_mianzi(shoupai, pai, from, paishu, self.ju.n_gang)
                    .is_some_and(|mianzi| mianzi.contains(&gang))
            }
            Reply::Gang(_) | Reply::Dapai(..) => false,
        }
    }

    pub(super) fn next(self, shared: &mut Shared) -> Status {
        let Dapai {
            mut ju,
            lunban,
            dapai,
            kind,
        } = self;
        let hule = ju.collect_rong(shared, lunban, dapai.pai);
        for &wind in &hule {
            shared.say(wind, Utterance::Rong);
        }
        if hule.len() == 3 && shared.rule.simultaneous_wins == SimultaneousWins::Double {
            let mut shoupai = no_shoupai();
            for &wind in &hule {
                shoupai[wind] = Some(ju.shoupai[wind].clone());
            }
            return pingju::abortive(ju, PingjuKind::TripleRong, shoupai, shared);
        }
        if !hule.is_empty() {
            return hule::start(ju, lunban, Cause::Dapai(dapai.pai), hule, shared);
        }
        if kind == DapaiKind::Lizhi {
            shared.defen[ju.seating.player_id(lunban)] -= 1000;
            shared.round.jicun.lizhibang += 1;
            if shared.rule.abortive_draws && Wind::ALL.iter().all(|&wind| ju.lizhi[wind].is_some())
            {
                let shoupai = Seats::from(Wind::ALL.map(|wind| Some(ju.shoupai[wind].clone())));
                return pingju::abortive(ju, PingjuKind::FourLizhi, shoupai, shared);
            }
        }
        if ju.diyizimo == Diyizimo::Yes && lunban == Wind::North {
            ju.diyizimo = Diyizimo::No;
            if matches!(ju.fengpai, Fengpai::Same(_)) {
                return pingju::abortive(ju, PingjuKind::FourWinds, no_shoupai(), shared);
            }
        }
        if shared.rule.abortive_draws && is_four_gang_draw(&ju) {
            return pingju::abortive(ju, PingjuKind::FourGang, no_shoupai(), shared);
        }
        if ju.shan.paishu().is_empty() {
            return pingju::enter(ju, shared);
        }
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if let Reply::Fulou(fulou @ (FulouMianzi::Peng(_) | FulouMianzi::Daminggang(_))) =
                ju.reply(shared, menfeng)
            {
                let utterance = match fulou {
                    FulouMianzi::Peng(_) => Utterance::Peng,
                    _ => Utterance::Gang,
                };
                shared.say(menfeng, utterance);
                return fulou::enter(ju, menfeng, lunban, fulou, shared);
            }
        }
        let next = lunban.shift(Relative::Next);
        if let Reply::Fulou(fulou @ FulouMianzi::Chi(_)) = ju.reply(shared, next) {
            shared.say(next, Utterance::Chi);
            return fulou::enter(ju, next, lunban, fulou, shared);
        }
        zimo::zimo(ju, next, shared)
    }
}
