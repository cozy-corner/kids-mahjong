use std::collections::VecDeque;

use super::ju::Ju;
use super::last;
use super::{Phase, Shared};
use crate::fulou::Kakan;
use crate::hule::{HuleParam, Lizhi, Win, hule};
use crate::message::{self, Message, Reply};
use crate::rule::{DealerContinuation, GameLength};
use crate::seat::Wind;
use crate::shoupai::Shoupai;
use crate::tile::Tile;

#[derive(Debug, Clone, Copy)]
pub(super) enum Cause {
    Zimo,
    Lingshang,
    Dapai(Tile),
    Qianggang(Kakan),
}

/// 和了を通知して、返答を待つ状態。
pub(super) struct Hule {
    ju: Ju,
    lunban: Wind,
    cause: Cause,
    fenpei: crate::seat::Seats<i32>,
    winners: VecDeque<Wind>,
    lianzhuang: bool,
}

/// 最初の和了を通知する。ツモ和了は `winners` が空で、`lunban` の席が和了する。
pub(super) fn start(
    mut ju: Ju,
    lunban: Wind,
    cause: Cause,
    winners: VecDeque<Wind>,
    shared: &mut Shared,
) -> Phase {
    ju.shan.close();
    announce(ju, lunban, cause, winners, false, shared)
}

fn announce(
    ju: Ju,
    lunban: Wind,
    cause: Cause,
    mut winners: VecDeque<Wind>,
    lianzhuang: bool,
    shared: &mut Shared,
) -> Phase {
    let menfeng = winners.pop_front().unwrap_or(lunban);
    let win = ju.win_for(menfeng, lunban, cause);
    let shoupai = ju.shoupai[menfeng].clone();
    let ura_dora = ju.shan.fubaopai().map(<[Tile]>::to_vec);
    let fubaopai = ju.lizhi[menfeng].and(ura_dora.clone());
    let lizhi = ju.lizhi[menfeng].map(|kind| Lizhi {
        kind,
        yifa: ju.yifa[menfeng],
        fubaopai: ura_dora.unwrap_or_default(),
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
    let result = hule(&shoupai, win, &param)
        .expect("和了の種類と場の条件が手牌に合う")
        .expect("和了の検査を通した手牌に役がある");
    let (shoupai, baojia) = match (shoupai, win) {
        (
            Shoupai::WaitingZimo(shoupai),
            Win::Rong(ron) | Win::Qianggang(ron) | Win::Houtei(ron),
        ) => (shoupai.zimo(ron.tile), Some(lunban)),
        (Shoupai::AfterZimo(shoupai), _) => (shoupai, None),
        _ => panic!("和了の種類が手牌に合う"),
    };
    let dealer_stays = shared.rule.dealer_continuation != DealerContinuation::None
        && menfeng == Wind::East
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
    let phase = Phase::Hule(Hule {
        ju,
        lunban,
        cause,
        fenpei,
        winners,
        lianzhuang: lianzhuang || dealer_stays,
    });
    shared.call_players(&phase, messages);
    phase
}

impl Hule {
    pub(super) fn is_valid(&self, reply: Reply) -> bool {
        reply == Reply::None
    }

    pub(super) fn next(self, shared: &mut Shared) -> Phase {
        let Hule {
            ju,
            lunban,
            cause,
            fenpei,
            winners,
            lianzhuang,
        } = self;
        shared.pay(&ju.seating, fenpei);
        shared.round.jicun.changbang = 0;
        shared.round.jicun.lizhibang = 0;
        if !winners.is_empty() {
            return announce(ju, lunban, cause, winners, lianzhuang, shared);
        }
        if lianzhuang {
            shared.round.jicun.changbang = ju.changbang + 1;
        }
        last::last(shared, lianzhuang, false)
    }
}
