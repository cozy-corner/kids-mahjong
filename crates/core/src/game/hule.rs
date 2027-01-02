use std::collections::VecDeque;

use super::ju::Ju;
use super::last;
use super::{Shared, Status};
use crate::fulou::Jiagang;
use crate::hule::{HuleParam, Lizhi};
use crate::message::{self, Message, Reply};
use crate::pai::Pai;
use crate::rule::{GameLength, Lianzhuang};
use crate::seat::Feng;
use crate::shoupai::Shoupai;

#[derive(Debug, Clone, Copy)]
pub(super) enum Cause {
    Zimo,
    Lingshang,
    Dapai(Pai),
    Qianggang(Jiagang),
}

/// 和了を通知して、返答を待つ状態。
pub(super) struct Hule {
    ju: Ju,
    lunban: Feng,
    cause: Cause,
    fenpei: crate::seat::Seats<i32>,
    hule: VecDeque<Feng>,
    lianzhuang: bool,
}

/// 最初の和了を通知する。ツモ和了は `hule` が空で、`lunban` の席が和了する。
pub(super) fn start(
    mut ju: Ju,
    lunban: Feng,
    cause: Cause,
    hule: VecDeque<Feng>,
    shared: &mut Shared,
) -> Status {
    ju.shan.close();
    announce(ju, lunban, cause, hule, false, shared)
}

fn announce(
    ju: Ju,
    lunban: Feng,
    cause: Cause,
    mut hule: VecDeque<Feng>,
    lianzhuang: bool,
    shared: &mut Shared,
) -> Status {
    let menfeng = hule.pop_front().unwrap_or(lunban);
    let hule_kind = ju.hule_for(menfeng, lunban, cause);
    let shoupai = ju.shoupai[menfeng].clone();
    let shan_fubaopai = ju.shan.fubaopai().map(<[Pai]>::to_vec);
    let fubaopai = ju.lizhi[menfeng].and(shan_fubaopai.clone());
    let lizhi = ju.lizhi[menfeng].map(|kind| Lizhi {
        kind,
        yifa: ju.yifa[menfeng],
        fubaopai: shan_fubaopai.unwrap_or_default(),
    });
    let param = HuleParam::new(
        shared.rule.clone(),
        shared.round.zhuangfeng,
        menfeng,
        ju.shan.baopai(),
        lizhi,
        shared.round.jicun,
    )
    .expect("場の条件がルールに合う");
    let result = crate::hule::hule(&shoupai, hule_kind, &param)
        .expect("和了の種類と場の条件が手牌に合う")
        .expect("和了の検査を通した手牌に役がある");
    let (shoupai, baojia) = match (shoupai, hule_kind) {
        (
            Shoupai::WaitingZimo(shoupai),
            crate::hule::Hule::Rong(rong)
            | crate::hule::Hule::Qianggang(rong)
            | crate::hule::Hule::Hedilaoyu(rong),
        ) => (shoupai.zimo(rong.pai), Some(lunban)),
        (Shoupai::AfterZimo(shoupai), _) => (shoupai, None),
        _ => panic!("和了の種類が手牌に合う"),
    };
    let dealer_stays = shared.rule.lianzhuang != Lianzhuang::None
        && menfeng == Feng::East
        && shared.rule.game_length != GameLength::OneRound;
    let fenpei = result.fenpei;
    let message = Message::Hule(message::Hule {
        menfeng,
        shoupai,
        baojia,
        fubaopai,
        result,
    });
    let messages = ju.to_all(&message);
    let status = Status::Hule(Hule {
        ju,
        lunban,
        cause,
        fenpei,
        hule,
        lianzhuang: lianzhuang || dealer_stays,
    });
    shared.call_players(&status, messages);
    status
}

impl Hule {
    pub(super) fn is_valid(&self, reply: Reply) -> bool {
        reply == Reply::None
    }

    pub(super) fn next(self, shared: &mut Shared) -> Status {
        let Hule {
            ju,
            lunban,
            cause,
            fenpei,
            hule,
            lianzhuang,
        } = self;
        shared.pay(&ju.seating, fenpei);
        shared.round.jicun.changbang = 0;
        shared.round.jicun.lizhibang = 0;
        if !hule.is_empty() {
            return announce(ju, lunban, cause, hule, lianzhuang, shared);
        }
        if lianzhuang {
            shared.round.jicun.changbang = ju.changbang + 1;
        }
        last::last(shared, lianzhuang, false)
    }
}
