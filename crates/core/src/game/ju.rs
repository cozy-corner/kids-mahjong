use std::collections::VecDeque;

use super::Shared;
use super::hule::Cause;
use crate::choice::{DapaiResult, Diyizimo, NGang, NengRong, allow_hule, try_dapai};
use crate::fulou::Relative;
use crate::he::He;
use crate::hule::{Hule, LizhiKind, Rong};
use crate::hupai::Tianhu;
use crate::message::{Kaigang, Message, Reply};
use crate::pai::{Pai, PaiKind};
use crate::seat::{Feng, PlayerId, Seats};
use crate::seating::Seating;
use crate::shan::Shan;
use crate::shoupai::{Dapai, DapaiKind, Shoupai};
use crate::xiangting::xiangting;

pub(super) const OTHERS: [Relative; 3] = [Relative::Next, Relative::Across, Relative::Prev];

pub(super) fn zimo_shoupai(shoupai: Shoupai, pai: Pai) -> Shoupai {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        panic!("ツモ牌か副露直後の牌がある");
    };
    shoupai.zimo(pai).into()
}

/// 四風連打になりうるか。第一ツモ巡の打牌が、同じ風牌だけで続いているあいだ `Same`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fengpai {
    /// 四風連打にならない。
    No,
    /// まだ誰も打牌していない。
    Possible,
    /// ここまでの打牌が、すべてこの風牌。
    Same(PaiKind),
}

impl Fengpai {
    /// `pai` が打牌されたあとの状態。
    pub(super) fn dapai(self, diyizimo: Diyizimo, pai: Pai) -> Fengpai {
        let kind = pai.kind();
        let is_feng = matches!(kind, PaiKind::Zipai(zipai) if zipai.is_feng());
        if diyizimo == Diyizimo::No || !is_feng {
            return Fengpai::No;
        }
        match self {
            Fengpai::Possible => Fengpai::Same(kind),
            Fengpai::Same(first) if first == kind => Fengpai::Same(kind),
            Fengpai::No | Fengpai::Same(_) => Fengpai::No,
        }
    }
}

/// 1局の間、どの状態でも持ち続ける、卓と判定用の旗。
pub(super) struct Ju {
    pub(super) seating: Seating,
    pub(super) shan: Shan,
    pub(super) shoupai: Seats<Shoupai>,
    pub(super) he: Seats<He>,
    pub(super) diyizimo: Diyizimo,
    pub(super) fengpai: Fengpai,
    pub(super) gang: bool,
    pub(super) lizhi: Seats<Option<LizhiKind>>,
    pub(super) yifa: Seats<bool>,
    pub(super) n_gang: NGang,
    pub(super) neng_rong: Seats<NengRong>,
    pub(super) changbang: u16,
}

impl Ju {
    /// 門風の順に、全席へ同じ通知を届ける組を作る。
    pub(super) fn to_each(&self, message: impl Fn(Feng) -> Message) -> Vec<(PlayerId, Message)> {
        Feng::ALL
            .map(|feng| (self.seating.player_id(feng), message(feng)))
            .to_vec()
    }

    pub(super) fn to_all(&self, message: &Message) -> Vec<(PlayerId, Message)> {
        self.to_each(|_| message.clone())
    }

    pub(super) fn reply(&self, shared: &Shared, menfeng: Feng) -> Reply {
        shared.reply[self.seating.player_id(menfeng)]
    }

    pub(super) fn try_dapai(
        &self,
        shared: &Shared,
        menfeng: Feng,
        dapai: Dapai,
        kind: DapaiKind,
    ) -> Option<DapaiResult> {
        try_dapai(
            &shared.rule,
            &self.shoupai[menfeng],
            dapai,
            kind,
            self.shan.paishu(),
            shared.defen[self.seating.player_id(menfeng)],
        )
    }

    pub(super) fn hule_for(&self, menfeng: Feng, lunban: Feng, cause: Cause) -> Hule {
        let last = self.shan.paishu().is_empty();
        let rong_on = |pai| Rong {
            pai,
            from: menfeng
                .relative_to(lunban)
                .expect("ロンは他家の牌に対する和了"),
        };
        match cause {
            Cause::Zimo if self.diyizimo == Diyizimo::Yes => {
                Hule::Tianhu(if menfeng == Feng::East {
                    Tianhu::Tianhu
                } else {
                    Tianhu::Dihu
                })
            }
            Cause::Zimo if last => Hule::Haidimoyue,
            Cause::Zimo => Hule::Zimo,
            Cause::Lingshang => Hule::Lingshang,
            Cause::Dapai(pai) => {
                let rong = rong_on(pai);
                if last {
                    Hule::Hedilaoyu(rong)
                } else {
                    Hule::Rong(rong)
                }
            }
            Cause::Qianggang(jiagang) => Hule::Qianggang(rong_on(jiagang.added())),
        }
    }

    pub(super) fn allow_hule(
        &self,
        shared: &Shared,
        menfeng: Feng,
        lunban: Feng,
        cause: Cause,
    ) -> bool {
        allow_hule(
            &shared.rule,
            &self.shoupai[menfeng],
            self.hule_for(menfeng, lunban, cause),
            shared.round.zhuangfeng,
            menfeng,
            self.neng_rong[menfeng],
        )
    }

    pub(super) fn kaigang(&mut self, shared: &mut Shared) {
        self.gang = false;
        if !shared.rule.gang_baopai {
            return;
        }
        self.shan.kaigang();
        let baopai = *self.shan.baopai().last().expect("ドラ表示牌がある");
        let message = Message::Kaigang(Kaigang { baopai });
        shared.notify_players(self.to_all(&message));
    }

    fn miss_rong(&mut self, menfeng: Feng, pai: Pai) {
        let Shoupai::WaitingZimo(shoupai) = &self.shoupai[menfeng] else {
            panic!("ツモ牌か副露直後の牌がない");
        };
        if xiangting(&shoupai.clone().zimo(pai)).get() == -1 {
            self.neng_rong[menfeng] = NengRong::Furiten;
        }
    }

    /// `lunban` の席が出した `pai` に、和了を返答した席を、和了の順に集める。和了しなかった席は、和了できたならフリテンにする。
    pub(super) fn collect_rong(
        &mut self,
        shared: &Shared,
        lunban: Feng,
        pai: Pai,
    ) -> VecDeque<Feng> {
        let mut hule = VecDeque::new();
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if self.reply(shared, menfeng) == Reply::Hule {
                if shared.rule.simultaneous_hule == crate::rule::SimultaneousHule::HeadBump
                    && !hule.is_empty()
                {
                    continue;
                }
                hule.push_back(menfeng);
            } else {
                self.miss_rong(menfeng, pai);
            }
        }
        hule
    }
}
