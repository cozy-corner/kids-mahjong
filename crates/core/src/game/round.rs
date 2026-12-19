use std::collections::VecDeque;

use super::{Cause, Deal, Game, Stage, Status};
use crate::choice::{
    Diyizimo, NGang, NengRong, allow_hule, allow_lizhi_with, allow_no_daopai, get_chi_mianzi,
    get_daiminkan_mianzi, get_dapai, get_gang_mianzi, get_peng_mianzi,
};
use crate::hand::{Discard, DiscardKind, Hand, WaitingZimo};
use crate::he::He;
use crate::hule::{HuleParam, Riichi, RiichiKind, Ron, Win, hule};
use crate::meld::{Call, Kan, Relative};
use crate::message::{
    Dapai, Fulou, Gang, Hule, Kaigang, Kaiju, Message, Pingju, PingjuKind, QipaiAll, Reply, ZimoAll,
};
use crate::rule::{DealerContinuation, GameLength, SimultaneousWins};
use crate::seat::{PlayerId, Seats, Wind};
use crate::seating::Seating;
use crate::shan::Shan;
use crate::tile::Tile;
use crate::xiangting::{tingpai, xiangting};
use crate::yaku::Heavenly;

const OTHERS: [Relative; 3] = [Relative::Next, Relative::Across, Relative::Prev];

fn relative(from: Wind, to: Wind) -> Relative {
    match (to as usize + 4 - from as usize) % 4 {
        1 => Relative::Next,
        2 => Relative::Across,
        3 => Relative::Prev,
        _ => panic!("同じ席の相対位置はない"),
    }
}

fn zimo_hand(hand: Hand, tile: Tile) -> Hand {
    let Hand::WaitingZimo(hand) = hand else {
        panic!("ツモ牌か副露直後の牌がある");
    };
    hand.zimo(tile).into()
}

fn dapai_hand(hand: Hand, discard: Discard, kind: DiscardKind) -> Hand {
    match hand {
        Hand::AfterZimo(hand) => hand.dapai(discard, kind).into(),
        Hand::AfterFulou(hand) => hand.dapai(discard, kind).into(),
        Hand::WaitingZimo(_) => panic!("ツモ牌か副露直後の牌がない"),
    }
}

fn is_tenpai(hand: &WaitingZimo) -> bool {
    xiangting(hand).get() == 0 && !tingpai(hand).is_empty()
}

impl Game {
    fn get_reply(&self, menfeng: Wind) -> Reply {
        self.reply[self.deal().seating.player_id(menfeng)]
    }

    fn win_for(&self, deal: &Deal, menfeng: Wind, lunban: Wind, cause: Cause) -> Win {
        let last = deal.shan.paishu().is_empty();
        match cause {
            Cause::Zimo if deal.diyizimo == Diyizimo::Yes => {
                Win::Heavenly(if menfeng == Wind::East {
                    Heavenly::Tenhou
                } else {
                    Heavenly::Chiihou
                })
            }
            Cause::Zimo if last => Win::Haitei,
            Cause::Zimo => Win::Tsumo,
            Cause::Lingshang => Win::Rinshan,
            Cause::Dapai(tile) => {
                let ron = Ron {
                    tile,
                    from: relative(menfeng, lunban),
                };
                if last {
                    Win::Houtei(ron)
                } else {
                    Win::Ron(ron)
                }
            }
            Cause::Qianggang(kakan) => Win::Chankan(Ron {
                tile: kakan.added(),
                from: relative(menfeng, lunban),
            }),
        }
    }

    fn allow_hule(&self, deal: &Deal, menfeng: Wind, lunban: Wind, cause: Cause) -> bool {
        allow_hule(
            &self.rule,
            &deal.shoupai[menfeng],
            self.win_for(deal, menfeng, lunban, cause),
            self.round.zhuangfeng,
            menfeng,
            deal.lizhi[menfeng],
            deal.neng_rong[menfeng],
        )
    }

    /// 今の局面で、席 `id` の返答 `reply` が許されるか。
    pub(super) fn is_valid(&self, id: PlayerId, reply: Reply) -> bool {
        match &self.stage {
            Stage::Start | Stage::Finished => false,
            Stage::Kaiju => reply == Reply::None,
            Stage::Round(deal) => {
                let menfeng = deal.seating.menfeng(id);
                match deal.status {
                    Status::Qipai | Status::Hule { .. } | Status::Pingju { .. } => {
                        reply == Reply::None
                    }
                    Status::Zimo { lunban } => {
                        self.is_valid_zimo(deal, id, menfeng, lunban, Cause::Zimo, reply)
                    }
                    Status::Gangzimo { lunban } => {
                        self.is_valid_zimo(deal, id, menfeng, lunban, Cause::Lingshang, reply)
                    }
                    Status::Dapai {
                        lunban, discard, ..
                    } => self.is_valid_dapai(deal, menfeng, lunban, discard.tile, reply),
                    Status::Fulou { lunban, call } => {
                        self.is_valid_fulou(deal, menfeng, lunban, call, reply)
                    }
                    Status::Gang { lunban, kan } => {
                        self.is_valid_gang(deal, menfeng, lunban, kan, reply)
                    }
                }
            }
        }
    }

    fn is_valid_zimo(
        &self,
        deal: &Deal,
        id: PlayerId,
        menfeng: Wind,
        lunban: Wind,
        cause: Cause,
        reply: Reply,
    ) -> bool {
        if menfeng != lunban {
            return reply == Reply::None;
        }
        let hand = &deal.shoupai[menfeng];
        match reply {
            Reply::Hule => self.allow_hule(deal, menfeng, lunban, cause),
            Reply::Gang(kan) => get_gang_mianzi(&self.rule, hand, deal.shan.paishu(), deal.n_gang)
                .is_some_and(|kans| kans.contains(&kan)),
            Reply::Dapai(discard, kind) => {
                get_dapai(&self.rule, hand).is_some_and(|d| d.contains(&discard))
                    && (kind == DiscardKind::Normal
                        || allow_lizhi_with(
                            &self.rule,
                            hand,
                            discard,
                            deal.shan.paishu(),
                            self.defen[id],
                        ))
            }
            Reply::None | Reply::Daopai | Reply::Fulou(_) => false,
        }
    }

    fn is_valid_dapai(
        &self,
        deal: &Deal,
        menfeng: Wind,
        lunban: Wind,
        tile: Tile,
        reply: Reply,
    ) -> bool {
        let paishu = deal.shan.paishu();
        if menfeng == lunban {
            return reply == Reply::None
                || (reply == Reply::Daopai
                    && allow_no_daopai(&self.rule, &deal.shoupai[menfeng], paishu));
        }
        let hand = &deal.shoupai[menfeng];
        let from = relative(menfeng, lunban);
        match reply {
            Reply::None => true,
            Reply::Hule => self.allow_hule(deal, menfeng, lunban, Cause::Dapai(tile)),
            Reply::Daopai => allow_no_daopai(&self.rule, hand, paishu),
            Reply::Fulou(Call::Chi(chi)) => {
                menfeng == lunban.shift(Relative::Next)
                    && get_chi_mianzi(&self.rule, hand, tile, Relative::Prev, paishu)
                        .is_some_and(|chis| chis.contains(&chi))
            }
            Reply::Fulou(Call::Pon(pon)) => {
                get_peng_mianzi(hand, tile, from, paishu).is_some_and(|pons| pons.contains(&pon))
            }
            Reply::Fulou(Call::Daiminkan(kan)) => {
                get_daiminkan_mianzi(hand, tile, from, paishu, deal.n_gang)
                    .is_some_and(|kans| kans.contains(&kan))
            }
            Reply::Gang(_) | Reply::Dapai(..) => false,
        }
    }

    fn is_valid_fulou(
        &self,
        deal: &Deal,
        menfeng: Wind,
        lunban: Wind,
        call: Call,
        reply: Reply,
    ) -> bool {
        if matches!(call, Call::Daiminkan(_)) || menfeng != lunban {
            return reply == Reply::None;
        }
        match reply {
            Reply::Dapai(discard, DiscardKind::Normal) => {
                get_dapai(&self.rule, &deal.shoupai[menfeng]).is_some_and(|d| d.contains(&discard))
            }
            _ => false,
        }
    }

    fn is_valid_gang(
        &self,
        deal: &Deal,
        menfeng: Wind,
        lunban: Wind,
        kan: Kan,
        reply: Reply,
    ) -> bool {
        if menfeng == lunban {
            return reply == Reply::None;
        }
        match (reply, kan) {
            (Reply::None, _) => true,
            (Reply::Hule, Kan::Kakan(kakan)) => {
                self.allow_hule(deal, menfeng, lunban, Cause::Qianggang(kakan))
            }
            _ => false,
        }
    }

    pub(super) fn kaiju(&mut self) {
        let messages = PlayerId::ALL
            .map(|id| {
                let kaiju = Kaiju {
                    id,
                    rule: self.rule.clone(),
                    qijia: self.qijia,
                };
                (id, Message::Kaiju(kaiju))
            })
            .to_vec();
        self.stage = Stage::Kaiju;
        self.call_players(messages);
    }

    pub(super) fn reply_kaiju(&mut self) {
        self.qipai();
    }

    #[cfg(test)]
    fn new_shan(&mut self) -> Shan {
        let injected = self.next_shan.take();
        injected.unwrap_or_else(|| Shan::new(&self.rule, &mut self.rng))
    }

    #[cfg(not(test))]
    fn new_shan(&mut self) -> Shan {
        Shan::new(&self.rule, &mut self.rng)
    }

    fn qipai(&mut self) {
        let mut shan = self.new_shan();
        let seating = Seating::new(self.qijia, self.round.jushu);
        let waiting: Seats<WaitingZimo> =
            Seats::from(Wind::ALL.map(|_| WaitingZimo::new(std::array::from_fn(|_| shan.zimo()))));
        let defen = Seats::from(Wind::ALL.map(|wind| self.defen[seating.player_id(wind)]));
        let all = QipaiAll {
            round: self.round,
            defen,
            baopai: shan.baopai()[0],
            shoupai: waiting.clone(),
        };
        self.stage = Stage::Round(Box::new(Deal {
            seating,
            shan,
            shoupai: Seats::from(Wind::ALL.map(|wind| Hand::from(waiting[wind].clone()))),
            he: Seats::from_fn(He::new),
            status: Status::Qipai,
            diyizimo: Diyizimo::Yes,
            gang: false,
            lizhi: Seats::from([None; 4]),
            yifa: Seats::from([false; 4]),
            n_gang: NGang::ZERO,
            neng_rong: Seats::from([NengRong::Yes; 4]),
            hule: VecDeque::new(),
            lianzhuang: false,
            changbang: self.round.deposits.honba,
        }));
        let messages = Wind::ALL
            .map(|wind| (seating.player_id(wind), Message::Qipai(all.view_for(wind))))
            .to_vec();
        self.call_players(messages);
    }

    pub(super) fn reply_qipai(&mut self) {
        self.zimo(Wind::East);
    }

    fn zimo(&mut self, lunban: Wind) {
        let deal = self.deal_mut();
        deal.status = Status::Zimo { lunban };
        let tile = deal.shan.zimo();
        deal.shoupai[lunban] = zimo_hand(deal.shoupai[lunban].clone(), tile);
        let all = ZimoAll {
            menfeng: lunban,
            tile,
        };
        let seating = deal.seating;
        let messages = Wind::ALL
            .map(|wind| (seating.player_id(wind), Message::Zimo(all.view_for(wind))))
            .to_vec();
        self.call_players(messages);
    }

    fn dapai(&mut self, lunban: Wind, discard: Discard, kind: DiscardKind) {
        let ippatsu = self.rule.ippatsu;
        let deal = self.deal_mut();
        deal.yifa[lunban] = false;
        if !deal.shoupai[lunban].is_riichi() {
            deal.neng_rong[lunban] = NengRong::Yes;
        }
        let hand = dapai_hand(deal.shoupai[lunban].clone(), discard, kind);
        deal.he[lunban].dapai(discard, kind);
        if kind == DiscardKind::Riichi {
            deal.lizhi[lunban] = Some(if deal.diyizimo == Diyizimo::Yes {
                RiichiKind::Double
            } else {
                RiichiKind::Single
            });
            deal.yifa[lunban] = ippatsu;
        }
        if let Hand::WaitingZimo(waiting) = &hand
            && is_tenpai(waiting)
            && tingpai(waiting)
                .into_iter()
                .any(|tile| deal.he[lunban].find(tile))
        {
            deal.neng_rong[lunban] = NengRong::Furiten;
        }
        deal.shoupai[lunban] = hand;
        if deal.gang {
            self.kaigang();
        }
        self.deal_mut().status = Status::Dapai {
            lunban,
            discard,
            kind,
        };
        let message = Message::Dapai(Dapai {
            menfeng: lunban,
            discard,
            kind,
        });
        let messages = self.to_all(&message);
        self.call_players(messages);
    }

    fn fulou(&mut self, menfeng: Wind, from: Wind, call: Call) {
        let deal = self.deal_mut();
        deal.diyizimo = Diyizimo::No;
        deal.yifa = Seats::from([false; 4]);
        deal.he[from].fulou(call);
        let Hand::WaitingZimo(hand) = deal.shoupai[menfeng].clone() else {
            panic!("ツモ牌か副露直後の牌がある");
        };
        deal.shoupai[menfeng] = hand.fulou(call);
        if matches!(call, Call::Daiminkan(_)) {
            deal.gang = true;
            deal.n_gang = deal.n_gang.increment();
        }
        deal.status = Status::Fulou {
            lunban: menfeng,
            call,
        };
        let message = Message::Fulou(Fulou {
            menfeng,
            meld: call,
        });
        let messages = self.to_all(&message);
        self.call_players(messages);
    }

    fn gang(&mut self, lunban: Wind, kan: Kan) {
        let deal = self.deal_mut();
        let Hand::AfterZimo(hand) = deal.shoupai[lunban].clone() else {
            panic!("ツモ牌がある");
        };
        deal.shoupai[lunban] = hand.gang(kan).into();
        if deal.gang {
            self.kaigang();
        }
        let deal = self.deal_mut();
        deal.gang = true;
        deal.n_gang = deal.n_gang.increment();
        deal.status = Status::Gang { lunban, kan };
        let message = Message::Gang(Gang {
            menfeng: lunban,
            meld: kan,
        });
        let messages = self.to_all(&message);
        self.call_players(messages);
    }

    fn gangzimo(&mut self, lunban: Wind, ankan: bool) {
        let deal = self.deal_mut();
        deal.diyizimo = Diyizimo::No;
        deal.yifa = Seats::from([false; 4]);
        let tile = deal.shan.gangzimo();
        deal.shoupai[lunban] = zimo_hand(deal.shoupai[lunban].clone(), tile);
        if !self.rule.kan_dora_delayed || ankan {
            self.kaigang();
        }
        let deal = self.deal_mut();
        deal.status = Status::Gangzimo { lunban };
        let all = ZimoAll {
            menfeng: lunban,
            tile,
        };
        let seating = deal.seating;
        let messages = Wind::ALL
            .map(|wind| {
                (
                    seating.player_id(wind),
                    Message::Gangzimo(all.view_for(wind)),
                )
            })
            .to_vec();
        self.call_players(messages);
    }

    fn kaigang(&mut self) {
        let kan_dora = self.rule.kan_dora;
        let deal = self.deal_mut();
        deal.gang = false;
        if !kan_dora {
            return;
        }
        deal.shan.kaigang();
        let baopai = *deal.shan.baopai().last().expect("ドラ表示牌がある");
        let message = Message::Kaigang(Kaigang { baopai });
        let messages = self.to_all(&message);
        self.notify_players(messages);
    }

    fn start_hule(&mut self, lunban: Wind, cause: Cause) {
        self.deal_mut().shan.close();
        self.hule(lunban, cause);
    }

    fn hule(&mut self, lunban: Wind, cause: Cause) {
        let menfeng = self.deal_mut().hule.pop_front().unwrap_or(lunban);
        let deal = self.deal();
        let win = self.win_for(deal, menfeng, lunban, cause);
        let hand = deal.shoupai[menfeng].clone();
        let fubaopai = deal.lizhi[menfeng]
            .and(deal.shan.fubaopai())
            .map(<[Tile]>::to_vec);
        let riichi = deal.lizhi[menfeng].map(|kind| Riichi {
            kind,
            ippatsu: deal.yifa[menfeng],
            ura_dora: deal
                .shan
                .fubaopai()
                .map(<[Tile]>::to_vec)
                .unwrap_or_default(),
        });
        let param = HuleParam::new(
            self.rule.clone(),
            self.round.zhuangfeng,
            menfeng,
            deal.shan.baopai(),
            riichi,
            self.round.deposits,
        )
        .expect("場の条件がルールに合う");
        let result = hule(&hand, win, &param)
            .expect("和了の種類と場の条件が手牌に合う")
            .expect("和了の検査を通した手牌に役がある");
        let (shoupai, baojia) = match (hand, win) {
            (Hand::WaitingZimo(hand), Win::Ron(ron) | Win::Chankan(ron) | Win::Houtei(ron)) => {
                (hand.zimo(ron.tile), Some(lunban))
            }
            (Hand::AfterZimo(hand), _) => (hand, None),
            _ => panic!("和了の種類が手牌に合う"),
        };
        let mut lianzhuang =
            self.rule.dealer_continuation != DealerContinuation::None && menfeng == Wind::East;
        if self.rule.game_length == GameLength::OneRound {
            lianzhuang = false;
        }
        let deal = self.deal_mut();
        deal.lianzhuang |= lianzhuang;
        deal.status = Status::Hule {
            lunban,
            cause,
            fenpei: result.fenpei,
        };
        let message = Message::Hule(Hule {
            menfeng,
            shoupai,
            baojia,
            fubaopai,
            result,
        });
        let messages = self.to_all(&message);
        self.call_players(messages);
    }

    fn pingju(&mut self) {
        let rule = &self.rule;
        let deal = self.deal();
        let mut shoupai: Seats<Option<Hand>> = Seats::from([None, None, None, None]);
        let mut n_tingpai = 0;
        let mut lianzhuang = deal.lianzhuang;
        for wind in Wind::ALL {
            let hand = &deal.shoupai[wind];
            let declared = self.reply[deal.seating.player_id(wind)] == Reply::Daopai;
            if rule.noten_declaration && !declared && !hand.is_riichi() {
                continue;
            }
            if !rule.noten_penalty
                && (rule.dealer_continuation != DealerContinuation::Tenpai || wind != Wind::East)
                && !hand.is_riichi()
            {
                continue;
            }
            if let Hand::WaitingZimo(waiting) = hand
                && is_tenpai(waiting)
            {
                n_tingpai += 1;
                shoupai[wind] = Some(hand.clone());
                if rule.dealer_continuation == DealerContinuation::Tenpai && wind == Wind::East {
                    lianzhuang = true;
                }
            }
        }
        let mut fenpei = Seats::from([0; 4]);
        if rule.noten_penalty && 0 < n_tingpai && n_tingpai < 4 {
            for wind in Wind::ALL {
                fenpei[wind] = if shoupai[wind].is_some() {
                    3000 / n_tingpai
                } else {
                    -3000 / (4 - n_tingpai)
                };
            }
        }
        if rule.dealer_continuation == DealerContinuation::Noten
            || rule.game_length == GameLength::OneRound
        {
            lianzhuang = true;
        }
        let deal = self.deal_mut();
        deal.lianzhuang = lianzhuang;
        deal.status = Status::Pingju { fenpei };
        let message = Message::Pingju(Pingju {
            kind: PingjuKind::Exhaustive,
            shoupai,
            fenpei,
        });
        let messages = self.to_all(&message);
        self.call_players(messages);
    }

    fn miss_ron(&mut self, menfeng: Wind, tile: Tile) {
        let deal = self.deal_mut();
        let Hand::WaitingZimo(hand) = &deal.shoupai[menfeng] else {
            panic!("ツモ牌か副露直後の牌がない");
        };
        if xiangting(&hand.clone().zimo(tile)).get() == -1 {
            deal.neng_rong[menfeng] = NengRong::Furiten;
        }
    }

    pub(super) fn reply_zimo(&mut self, lunban: Wind, cause: Cause) {
        match self.get_reply(lunban) {
            Reply::Hule => self.start_hule(lunban, cause),
            Reply::Gang(kan) => self.gang(lunban, kan),
            Reply::Dapai(discard, kind) => self.dapai(lunban, discard, kind),
            reply => unreachable!("検査済みの返答でない: {reply:?}"),
        }
    }

    pub(super) fn reply_dapai(&mut self, lunban: Wind, discard: Discard, kind: DiscardKind) {
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if self.get_reply(menfeng) == Reply::Hule {
                if self.rule.simultaneous_wins == SimultaneousWins::HeadBump
                    && !self.deal().hule.is_empty()
                {
                    continue;
                }
                self.deal_mut().hule.push_back(menfeng);
            } else {
                self.miss_ron(menfeng, discard.tile);
            }
        }
        if self.deal().hule.len() == 3 && self.rule.simultaneous_wins == SimultaneousWins::Double {
            unimplemented!("三家和は途中流局（計画2 Task 6）");
        }
        if !self.deal().hule.is_empty() {
            return self.start_hule(lunban, Cause::Dapai(discard.tile));
        }
        if kind == DiscardKind::Riichi {
            let id = self.deal().seating.player_id(lunban);
            self.defen[id] -= 1000;
            self.round.deposits.riichi_sticks += 1;
        }
        if self.deal().diyizimo == Diyizimo::Yes && lunban == Wind::North {
            self.deal_mut().diyizimo = Diyizimo::No;
        }
        if self.deal().shan.paishu().is_empty() {
            return self.pingju();
        }
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if let Reply::Fulou(call @ (Call::Pon(_) | Call::Daiminkan(_))) =
                self.get_reply(menfeng)
            {
                return self.fulou(menfeng, lunban, call);
            }
        }
        let next = lunban.shift(Relative::Next);
        if let Reply::Fulou(call @ Call::Chi(_)) = self.get_reply(next) {
            return self.fulou(next, lunban, call);
        }
        self.zimo(next);
    }

    pub(super) fn reply_fulou(&mut self, lunban: Wind, call: Call) {
        if matches!(call, Call::Daiminkan(_)) {
            return self.gangzimo(lunban, false);
        }
        match self.get_reply(lunban) {
            Reply::Dapai(discard, kind) => self.dapai(lunban, discard, kind),
            reply => unreachable!("検査済みの返答でない: {reply:?}"),
        }
    }

    pub(super) fn reply_gang(&mut self, lunban: Wind, kan: Kan) {
        let Kan::Kakan(kakan) = kan else {
            return self.gangzimo(lunban, true);
        };
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if self.get_reply(menfeng) == Reply::Hule {
                if self.rule.simultaneous_wins == SimultaneousWins::HeadBump
                    && !self.deal().hule.is_empty()
                {
                    continue;
                }
                self.deal_mut().hule.push_back(menfeng);
            } else {
                self.miss_ron(menfeng, kakan.added());
            }
        }
        if self.deal().hule.is_empty() {
            self.gangzimo(lunban, false);
        } else {
            self.start_hule(lunban, Cause::Qianggang(kakan));
        }
    }

    pub(super) fn reply_hule(&mut self, lunban: Wind, cause: Cause, fenpei: Seats<i32>) {
        self.pay(fenpei);
        self.round.deposits.honba = 0;
        self.round.deposits.riichi_sticks = 0;
        if !self.deal().hule.is_empty() {
            return self.hule(lunban, cause);
        }
        if self.deal().lianzhuang {
            self.round.deposits.honba = self.deal().changbang + 1;
        }
        self.last();
    }

    pub(super) fn reply_pingju(&mut self, fenpei: Seats<i32>) {
        self.pay(fenpei);
        self.round.deposits.honba += 1;
        self.last();
    }

    fn pay(&mut self, fenpei: Seats<i32>) {
        let seating = self.deal().seating;
        for wind in Wind::ALL {
            self.defen[seating.player_id(wind)] += fenpei[wind];
        }
    }

    fn last(&mut self) {
        self.stage = Stage::Finished;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Player, Response, State, StepError};
    use crate::hand::DiscardFrom;
    use crate::hule::Deposits;
    use crate::message::Zimo;
    use crate::rng::Seed;
    use crate::rule::{Rule, SimultaneousWins};
    use crate::seat::Players;
    use crate::yaku::Yaku;

    struct FnPlayer(Box<dyn FnMut(&Message) -> Response>);

    impl Player for FnPlayer {
        fn action(&mut self, msg: &Message) -> Response {
            (self.0)(msg)
        }
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    /// `m123p4` のような表記を牌の列にする。
    fn tiles(s: &str) -> Vec<Tile> {
        let mut suit = ' ';
        let mut out = Vec::new();
        for c in s.chars() {
            if "mpsz".contains(c) {
                suit = c;
            } else {
                out.push(tile(&format!("{suit}{c}")));
            }
        }
        out
    }

    /// 4席の配牌（表記）と、ツモ順の位置（0〜51が配牌、52からが配牌の後のツモ、122からが王牌）に置く牌を決めた山。残りの牌は並べ順に埋める。
    fn wall(hands: [&str; 4], placed: &[(usize, &str)]) -> Vec<Tile> {
        let mut deck: Vec<Tile> = Vec::new();
        for suit in ["m", "p", "s"] {
            for n in 1..=9 {
                for i in 0..4 {
                    let n = if n == 5 && i == 0 { 0 } else { n };
                    deck.push(tile(&format!("{suit}{n}")));
                }
            }
        }
        for n in 1..=7 {
            for _ in 0..4 {
                deck.push(tile(&format!("z{n}")));
            }
        }
        let mut slots: Vec<Option<Tile>> = vec![None; 136];
        let mut place = |slots: &mut Vec<Option<Tile>>, index: usize, t: Tile| {
            let at = deck.iter().position(|&d| d == t).expect("牌が残っている");
            deck.remove(at);
            slots[index] = Some(t);
        };
        for (seat, hand) in hands.iter().enumerate() {
            for (i, t) in tiles(hand).into_iter().enumerate() {
                place(&mut slots, seat * 13 + i, t);
            }
        }
        for &(index, t) in placed {
            place(&mut slots, index, tile(t));
        }
        let mut rest = deck.into_iter();
        slots
            .into_iter()
            .map(|slot| slot.unwrap_or_else(|| rest.next().expect("牌が足りる")))
            .collect()
    }

    fn tsumogiri(msg: &Message) -> Response {
        match msg {
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => match zimo.tile {
                Some(tile) => Response::Reply(Reply::Dapai(
                    Discard {
                        tile,
                        from: DiscardFrom::Drawn,
                    },
                    DiscardKind::Normal,
                )),
                None => Response::Reply(Reply::None),
            },
            _ => Response::Reply(Reply::None),
        }
    }

    type Behavior = Box<dyn FnMut(&Message) -> Response>;

    fn cpu() -> Behavior {
        Box::new(tsumogiri)
    }

    fn game(wall: Vec<Tile>, behaviors: [Behavior; 4]) -> Game {
        game_with(Rule::default(), wall, behaviors)
    }

    fn game_with(rule: Rule, wall: Vec<Tile>, behaviors: [Behavior; 4]) -> Game {
        let players = Players::from(behaviors.map(|b| Box::new(FnPlayer(b)) as Box<dyn Player>));
        let mut game = Game::new(rule, Seed(0), players);
        game.qijia = PlayerId::new(0).unwrap();
        game.next_shan = Some(Shan::stacked(&game.rule, wall));
        game
    }

    fn hules(delivered: &[(PlayerId, Message)]) -> Vec<Hule> {
        let mut seen = Vec::new();
        for (id, message) in delivered {
            if let Message::Hule(hule) = message
                && *id == PlayerId::new(0).unwrap()
            {
                seen.push(hule.clone());
            }
        }
        seen
    }

    fn run(game: &mut Game) -> Vec<(PlayerId, Message)> {
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Finished);
        step.delivered
    }

    const EAST: PlayerId = PlayerId::ALL[0];
    const SOUTH: PlayerId = PlayerId::ALL[1];

    /// 親の最初のツモで和了できる配牌と山。
    fn tenhou_wall() -> Vec<Tile> {
        wall(["m123456p123s789z1", "", "", ""], &[(52, "z1")])
    }

    /// 天和: 親が最初のツモで和了する。
    #[test]
    fn tenhou_ends_the_round_with_a_win_by_the_dealer() {
        let hule_on_zimo: Behavior = Box::new(|msg| match msg {
            Message::Zimo(zimo) if zimo.tile.is_some() => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        });
        let mut game = game(tenhou_wall(), [hule_on_zimo, cpu(), cpu(), cpu()]);
        let delivered = run(&mut game);
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::East);
        assert_eq!(wins[0].baojia, None);
        let fenpei = wins[0].result.fenpei;
        assert_eq!(Wind::ALL.map(|w| fenpei[w]).iter().sum::<i32>(), 0);
        assert_eq!(game.defen[EAST], 25000 + fenpei[Wind::East]);
    }

    /// 白のポンで聴牌している配牌。p1・p4 を待つ。
    const WAITS_P1_P4: &str = "m123456z555p23s11";

    fn wins_on_dapai() -> Behavior {
        Box::new(|msg| match msg {
            Message::Dapai(_) => Response::Reply(Reply::Hule),
            _ => Response::Reply(Reply::None),
        })
    }

    /// ロン: 親の打牌を、聴牌した南家がロンする。
    #[test]
    fn ron_pays_from_the_discarder_to_the_winner() {
        let wall = wall(["", WAITS_P1_P4, "", ""], &[(52, "p4")]);
        let mut game = game(wall, [cpu(), wins_on_dapai(), cpu(), cpu()]);
        let delivered = run(&mut game);
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(wins[0].baojia, Some(Wind::East));
        let fenpei = wins[0].result.fenpei;
        assert!(fenpei[Wind::South] > 0 && fenpei[Wind::East] < 0);
        assert_eq!(game.defen[SOUTH], 25000 + fenpei[Wind::South]);
    }

    /// 見逃し: ロンを見逃した席は、自分の打牌までは、同じ待ちの別の打牌にもロンできない。
    #[test]
    fn a_missed_ron_makes_the_seat_furiten() {
        let wall = wall(["", "", "", WAITS_P1_P4], &[(52, "p4"), (53, "p1")]);
        let north: Behavior = Box::new(|msg| match msg {
            Message::Dapai(dapai) if dapai.discard.tile == tile("p1") => Response::Pending,
            _ => tsumogiri(msg),
        });
        let north_id = PlayerId::new(3).unwrap();
        let mut game = game(wall, [cpu(), cpu(), cpu(), north]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![north_id]));
        assert_eq!(
            game.step(Some((north_id, Reply::Hule))),
            Err(StepError::InvalidReply)
        );
        let step = game.step(Some((north_id, Reply::None))).unwrap();
        assert_eq!(step.state, State::Finished);
        assert!(hules(&step.delivered).is_empty());
    }

    /// リーチ宣言牌へのロン: リーチ棒は出ず、リーチ者の持ち点は引かれない。
    #[test]
    fn ron_on_the_riichi_declaration_tile_keeps_the_stick() {
        let east: Behavior = Box::new(|msg| match msg {
            Message::Zimo(Zimo {
                tile: Some(tile), ..
            }) => Response::Reply(Reply::Dapai(
                Discard {
                    tile: *tile,
                    from: DiscardFrom::Drawn,
                },
                DiscardKind::Riichi,
            )),
            _ => Response::Reply(Reply::None),
        });
        let hands = ["m123456p123s789z1", "m123456p123z555z2", "", ""];
        let wall = wall(hands, &[(52, "z2")]);
        let mut game = game(wall, [east, wins_on_dapai(), cpu(), cpu()]);
        let delivered = run(&mut game);
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(game.round.deposits.riichi_sticks, 0);
        let fenpei = wins[0].result.fenpei;
        assert_eq!(game.defen[EAST], 25000 + fenpei[Wind::East]);
    }

    /// 最後の打牌（南家の70回目のツモ切り）を、西家が止めて待つ。西家は z5 と m9 のシャンポン待ち。
    fn game_at_last_discard() -> Game {
        let hands = ["", "", "m123p456s789z55m99", ""];
        let wall = wall(hands, &[(121, "z5"), (122, "m9"), (123, "m9"), (124, "z5")]);
        let mut zimo_count = 0;
        let west: Behavior = Box::new(move |msg| {
            if matches!(msg, Message::Zimo(_)) {
                zimo_count += 1;
            }
            match msg {
                Message::Dapai(dapai) if zimo_count == 70 && dapai.menfeng == Wind::South => {
                    Response::Pending
                }
                _ => tsumogiri(msg),
            }
        });
        game(wall, [cpu(), cpu(), west, cpu()])
    }

    /// 山が尽きた打牌には、チー・ポン・カンができない。
    #[test]
    fn no_call_is_allowed_on_the_last_discard() {
        let mut game = game_at_last_discard();
        let west = PlayerId::new(2).unwrap();
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![west]));
        let pon = Call::Pon(
            crate::meld::Pon::new([tile("z5"), tile("z5"), tile("z5")], Relative::Prev).unwrap(),
        );
        assert_eq!(
            game.step(Some((west, Reply::Fulou(pon)))),
            Err(StepError::InvalidReply)
        );
        let step = game.step(Some((west, Reply::None))).unwrap();
        assert_eq!(step.state, State::Finished);
        assert!(hules(&step.delivered).is_empty());
    }

    /// 山が尽きた打牌でも、ロンはできる（河底撈魚）。
    #[test]
    fn ron_is_allowed_on_the_last_discard() {
        let mut game = game_at_last_discard();
        let west = PlayerId::new(2).unwrap();
        game.step(None).unwrap();
        let step = game.step(Some((west, Reply::Hule))).unwrap();
        assert_eq!(step.state, State::Finished);
        let wins = hules(&step.delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::West);
        assert_eq!(wins[0].baojia, Some(Wind::South));
    }

    fn messages_for(delivered: &[(PlayerId, Message)], id: PlayerId) -> Vec<&Message> {
        delivered
            .iter()
            .filter(|(to, _)| *to == id)
            .map(|(_, message)| message)
            .collect()
    }

    /// ポン: 南家が親の打牌をポンして、打牌する。
    #[test]
    fn pon_passes_the_turn_to_the_caller_who_discards() {
        let wall = wall(["", "m22p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let pon = Call::Pon(crate::meld::Pon::new([tile("m2"); 3], Relative::Prev).unwrap());
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.discard.tile == tile("m2") => {
                Response::Reply(Reply::Fulou(pon))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Discard {
                    tile: tile("z6"),
                    from: DiscardFrom::Hand,
                },
                DiscardKind::Normal,
            )),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let delivered = run(&mut game);
        let seen = messages_for(&delivered, EAST);
        let fulou = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(f) if f.menfeng == Wind::South))
            .expect("南家のポンが届く");
        assert!(matches!(seen[fulou - 1], Message::Dapai(d) if d.menfeng == Wind::East));
        assert!(matches!(seen[fulou + 1], Message::Dapai(d) if d.menfeng == Wind::South));
        assert!(matches!(seen[fulou + 2], Message::Zimo(z) if z.menfeng == Wind::West));
    }

    /// 暗槓: カンドラが開き、嶺上牌をツモる。
    #[test]
    fn ankan_opens_a_kan_dora_and_draws_from_the_dead_wall() {
        let wall = wall(["z111m123456p123s5", "", "", ""], &[(52, "z1")]);
        let ankan = Kan::Ankan(crate::meld::Ankan::new([tile("z1"); 4]).unwrap());
        let east: Behavior = Box::new(move |msg| match msg {
            Message::Zimo(Zimo {
                tile: Some(drawn), ..
            }) if *drawn == tile("z1") => Response::Reply(Reply::Gang(ankan)),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [east, cpu(), cpu(), cpu()]);
        let delivered = run(&mut game);
        let seen = messages_for(&delivered, EAST);
        let gang = seen
            .iter()
            .position(|m| matches!(m, Message::Gang(_)))
            .expect("暗槓が届く");
        assert!(matches!(seen[gang + 1], Message::Kaigang(_)));
        assert!(matches!(seen[gang + 2], Message::Gangzimo(z) if z.menfeng == Wind::East));
    }

    /// 搶槓: 加槓に、待っている北家がロンする。嶺上牌はツモられない。
    #[test]
    fn a_kakan_can_be_robbed() {
        let wall = wall(
            ["", "m22p456s789z55m99z6", "", "m13p456s789z666z22"],
            &[(52, "m2"), (56, "m2")],
        );
        let pon = Call::Pon(crate::meld::Pon::new([tile("m2"); 3], Relative::Prev).unwrap());
        let kakan = Kan::Kakan(
            crate::meld::Kakan::new(
                crate::meld::Pon::new([tile("m2"); 3], Relative::Prev).unwrap(),
                tile("m2"),
            )
            .unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.discard.tile == tile("m2") => {
                Response::Reply(Reply::Fulou(pon))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Discard {
                    tile: tile("z6"),
                    from: DiscardFrom::Hand,
                },
                DiscardKind::Normal,
            )),
            Message::Zimo(Zimo {
                tile: Some(drawn), ..
            }) if *drawn == tile("m2") => Response::Reply(Reply::Gang(kakan)),
            _ => tsumogiri(msg),
        });
        let north: Behavior = Box::new(|msg| match msg {
            Message::Gang(_) => Response::Reply(Reply::Hule),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), north]);
        let delivered = run(&mut game);
        let seen = messages_for(&delivered, EAST);
        assert!(!seen.iter().any(|m| matches!(m, Message::Gangzimo(_))));
        let wins = hules(&delivered);
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::North);
        assert_eq!(wins[0].baojia, Some(Wind::South));
    }

    fn pending_on_own_zimo() -> Behavior {
        let mut asked = false;
        Box::new(move |msg| match msg {
            Message::Zimo(Zimo { tile: Some(_), .. }) if !asked => {
                asked = true;
                Response::Pending
            }
            _ => tsumogiri(msg),
        })
    }

    /// 人間がツモ番で返答するまで待ち、許されない打牌は退け、手の内の牌で進む。
    #[test]
    fn a_human_discards_after_the_draw() {
        let west = PlayerId::new(2).unwrap();
        let mut game = game(
            wall(["", "", "", ""], &[]),
            [cpu(), cpu(), pending_on_own_zimo(), cpu()],
        );
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![west]));
        let drawn = step
            .delivered
            .iter()
            .find_map(|(id, message)| match message {
                Message::Zimo(Zimo {
                    tile: Some(tile), ..
                }) if *id == west => Some(*tile),
                _ => None,
            })
            .expect("西家のツモ牌が届く");
        let absent = Discard {
            tile: tile("z7"),
            from: DiscardFrom::Hand,
        };
        let hand_has_z7 =
            matches!(&game.deal().shoupai[Wind::West], h if h.to_notation().contains('7'));
        if !hand_has_z7 {
            assert_eq!(
                game.step(Some((west, Reply::Dapai(absent, DiscardKind::Normal)))),
                Err(StepError::InvalidReply)
            );
        }
        let discard = Discard {
            tile: drawn,
            from: DiscardFrom::Drawn,
        };
        let step = game
            .step(Some((west, Reply::Dapai(discard, DiscardKind::Normal))))
            .unwrap();
        assert_eq!(step.state, State::Finished);
    }

    /// 荒牌平局: 聴牌の1人が、ノーテンの3人から1000点ずつ受け取る。
    #[test]
    fn exhaustive_draw_moves_the_noten_penalty() {
        let noten = "m1379p1379s1379z1";
        let wall = wall(["m123456p123s789z1", noten, noten, noten], &[]);
        let mut game = game(wall, [cpu(), cpu(), cpu(), cpu()]);
        let delivered = run(&mut game);
        let pingju = delivered
            .iter()
            .find_map(|(_, message)| match message {
                Message::Pingju(pingju) => Some(pingju.clone()),
                _ => None,
            })
            .expect("流局が届く");
        assert_eq!(pingju.kind, PingjuKind::Exhaustive);
        assert!(pingju.shoupai[Wind::East].is_some());
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [3000, -1000, -1000, -1000]
        );
        assert_eq!(game.defen[EAST], 28000);
        assert_eq!(game.round.deposits.honba, 1);
    }

    /// ノーテン宣言ありでは、最後の打牌をした席も、倒牌を宣言できる。
    #[test]
    fn the_last_discarder_can_declare_tenpai() {
        let rule = Rule {
            noten_declaration: true,
            ..Rule::default()
        };
        let south_hand = "m123456p123s789z1";
        let wall = wall(["", south_hand, "", ""], &[]);
        let mut zimo_count = 0;
        let south: Behavior = Box::new(move |msg| {
            if matches!(msg, Message::Zimo(_)) {
                zimo_count += 1;
            }
            match msg {
                Message::Dapai(dapai) if zimo_count == 70 && dapai.menfeng == Wind::South => {
                    Response::Pending
                }
                _ => tsumogiri(msg),
            }
        });
        let mut game = game_with(rule, wall, [cpu(), south, cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![SOUTH]));
        let step = game.step(Some((SOUTH, Reply::Daopai))).unwrap();
        assert_eq!(step.state, State::Finished);
        let pingju = step
            .delivered
            .iter()
            .find_map(|(_, message)| match message {
                Message::Pingju(pingju) => Some(pingju.clone()),
                _ => None,
            })
            .expect("流局が届く");
        assert_eq!(
            Wind::ALL.map(|w| pingju.fenpei[w]),
            [-1000, 3000, -1000, -1000]
        );
    }

    fn two_winners_wall() -> Vec<Tile> {
        wall(["", WAITS_P1_P4, "m123456p23s11z666", ""], &[(52, "p4")])
    }

    fn with_deposits(mut game: Game) -> Game {
        game.round.deposits = Deposits {
            honba: 1,
            riichi_sticks: 1,
        };
        game
    }

    /// ダブロン: 2人が和了し、積み棒と供託は1人目だけが受け取る。
    #[test]
    fn a_double_ron_gives_the_deposits_to_the_first_winner_only() {
        let mut game = with_deposits(game(
            two_winners_wall(),
            [cpu(), wins_on_dapai(), wins_on_dapai(), cpu()],
        ));
        let wins = hules(&run(&mut game));
        assert_eq!(wins.len(), 2);
        assert_eq!(wins[0].menfeng, Wind::South);
        assert_eq!(wins[1].menfeng, Wind::West);
        let first = wins[0].result.fenpei[Wind::South];
        let second = wins[1].result.fenpei[Wind::West];
        assert_eq!(first - second, 1000 + 300);
        assert_eq!(game.round.deposits.riichi_sticks, 0);
    }

    /// 頭ハネ: 同時にロンが重なっても、打牌した席に近い1人だけが和了する。
    #[test]
    fn head_bump_lets_only_the_nearest_winner_win() {
        let rule = Rule {
            simultaneous_wins: SimultaneousWins::HeadBump,
            ..Rule::default()
        };
        let mut game = game_with(
            rule,
            two_winners_wall(),
            [cpu(), wins_on_dapai(), wins_on_dapai(), cpu()],
        );
        let wins = hules(&run(&mut game));
        assert_eq!(wins.len(), 1);
        assert_eq!(wins[0].menfeng, Wind::South);
    }

    fn east_riichi_then_tsumo() -> Behavior {
        let mut turns = 0;
        Box::new(move |msg| match msg {
            Message::Zimo(Zimo {
                tile: Some(drawn), ..
            }) => {
                turns += 1;
                if turns == 1 {
                    Response::Reply(Reply::Dapai(
                        Discard {
                            tile: *drawn,
                            from: DiscardFrom::Drawn,
                        },
                        DiscardKind::Riichi,
                    ))
                } else {
                    Response::Reply(Reply::Hule)
                }
            }
            _ => Response::Reply(Reply::None),
        })
    }

    /// ダブルリーチと一発: 最初のツモ番のリーチを、次の自分のツモ番までに和了する。立直棒は和了者に戻る。
    #[test]
    fn double_riichi_and_ippatsu_are_scored() {
        let wall = wall(["m123456p123s789z1", "", "", ""], &[(52, "z2"), (56, "z1")]);
        let mut game = game(wall, [east_riichi_then_tsumo(), cpu(), cpu(), cpu()]);
        let wins = hules(&run(&mut game));
        assert_eq!(wins.len(), 1);
        let yaku: Vec<_> = wins[0].result.yaku.iter().map(|(y, _)| *y).collect();
        assert!(yaku.contains(&Yaku::DoubleLizhi), "{yaku:?}");
        assert!(yaku.contains(&Yaku::Yifa), "{yaku:?}");
        assert_eq!(game.round.deposits.riichi_sticks, 0);
    }

    /// リーチ後の見逃しは、自分の打牌をはさんでも、フリテンのまま。
    #[test]
    fn a_riichi_seat_that_misses_a_ron_stays_furiten() {
        let south: Behavior = {
            let mut turns = 0;
            Box::new(move |msg| match msg {
                Message::Zimo(Zimo {
                    tile: Some(drawn), ..
                }) => {
                    turns += 1;
                    Response::Reply(Reply::Dapai(
                        Discard {
                            tile: *drawn,
                            from: DiscardFrom::Drawn,
                        },
                        if turns == 1 {
                            DiscardKind::Riichi
                        } else {
                            DiscardKind::Normal
                        },
                    ))
                }
                Message::Dapai(dapai) if dapai.discard.tile == tile("p1") => Response::Pending,
                _ => Response::Reply(Reply::None),
            })
        };
        let wall = wall(
            ["", WAITS_P1_P4, "", ""],
            &[(53, "z7"), (54, "p4"), (57, "z7"), (58, "p1")],
        );
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let step = game.step(None).unwrap();
        assert_eq!(step.state, State::Waiting(vec![SOUTH]));
        assert_eq!(
            game.step(Some((SOUTH, Reply::Hule))),
            Err(StepError::InvalidReply)
        );
    }

    fn daiminkan_order(rule: Rule) -> Vec<&'static str> {
        let wall = wall(["", "m222p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let kan = Call::Daiminkan(
            crate::meld::Daiminkan::new([tile("m2"); 3], tile("m2"), Relative::Prev).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.discard.tile == tile("m2") => {
                Response::Reply(Reply::Fulou(kan))
            }
            _ => tsumogiri(msg),
        });
        let mut game = game_with(rule, wall, [cpu(), south, cpu(), cpu()]);
        let delivered = run(&mut game);
        let seen = messages_for(&delivered, EAST);
        let start = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(_)))
            .expect("大明槓が届く");
        seen[start..start + 4]
            .iter()
            .map(|m| match m {
                Message::Fulou(_) => "fulou",
                Message::Gangzimo(_) => "gangzimo",
                Message::Kaigang(_) => "kaigang",
                Message::Dapai(_) => "dapai",
                other => panic!("{other:?}"),
            })
            .collect()
    }

    /// カンドラ後乗せ: 大明槓のカンドラは、嶺上牌の次の打牌の前に開く。
    #[test]
    fn a_delayed_kan_dora_opens_before_the_next_discard() {
        assert_eq!(
            daiminkan_order(Rule::default()),
            ["fulou", "gangzimo", "kaigang", "dapai"]
        );
    }

    /// カンドラ後乗せなし: 大明槓のカンドラは、嶺上牌をツモる前に開く。
    #[test]
    fn an_immediate_kan_dora_opens_before_the_rinshan_draw() {
        let rule = Rule {
            kan_dora_delayed: false,
            ..Rule::default()
        };
        assert_eq!(
            daiminkan_order(rule),
            ["fulou", "kaigang", "gangzimo", "dapai"]
        );
    }

    /// チー: 南家が親の打牌をチーして、打牌する。
    #[test]
    fn chi_passes_the_turn_to_the_caller_who_discards() {
        let wall = wall(["", "m13p456s789z55m99z6", "", ""], &[(52, "m2")]);
        let numbered = |s: &str| crate::tile::NumberTile::try_from(tile(s)).unwrap();
        let chi = Call::Chi(
            crate::meld::Chi::new(numbered("m2"), [numbered("m1"), numbered("m3")]).unwrap(),
        );
        let south: Behavior = Box::new(move |msg| match msg {
            Message::Dapai(dapai) if dapai.discard.tile == tile("m2") => {
                Response::Reply(Reply::Fulou(chi))
            }
            Message::Fulou(_) => Response::Reply(Reply::Dapai(
                Discard {
                    tile: tile("z6"),
                    from: DiscardFrom::Hand,
                },
                DiscardKind::Normal,
            )),
            _ => tsumogiri(msg),
        });
        let mut game = game(wall, [cpu(), south, cpu(), cpu()]);
        let delivered = run(&mut game);
        let seen = messages_for(&delivered, EAST);
        let fulou = seen
            .iter()
            .position(|m| matches!(m, Message::Fulou(f) if f.menfeng == Wind::South))
            .expect("南家のチーが届く");
        assert!(matches!(seen[fulou + 1], Message::Dapai(d) if d.menfeng == Wind::South));
    }
}
