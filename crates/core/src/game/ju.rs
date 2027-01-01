use std::collections::VecDeque;

use super::Shared;
use super::hule::Cause;
use crate::choice::{DapaiResult, Diyizimo, NGang, NengRong, allow_hule, try_dapai};
use crate::fulou::Relative;
use crate::he::He;
use crate::hule::{LizhiKind, Rong, Win};
use crate::message::{Kaigang, Message, Reply};
use crate::seat::{PlayerId, Seats, Wind};
use crate::seating::Seating;
use crate::shan::Shan;
use crate::shoupai::{Discard, DiscardKind, Shoupai};
use crate::tile::{Tile, TileKind};
use crate::xiangting::xiangting;
use crate::yaku::Heavenly;

pub(super) const OTHERS: [Relative; 3] = [Relative::Next, Relative::Across, Relative::Prev];

pub(super) fn zimo_shoupai(shoupai: Shoupai, tile: Tile) -> Shoupai {
    let Shoupai::WaitingZimo(shoupai) = shoupai else {
        panic!("ツモ牌か副露直後の牌がある");
    };
    shoupai.zimo(tile).into()
}

/// 四風連打になりうるか。第一ツモ巡の打牌が、同じ風牌だけで続いているあいだ `Same`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fengpai {
    /// 四風連打にならない。
    No,
    /// まだ誰も打牌していない。
    Possible,
    /// ここまでの打牌が、すべてこの風牌。
    Same(TileKind),
}

impl Fengpai {
    /// `tile` が打牌されたあとの状態。
    pub(super) fn dapai(self, diyizimo: Diyizimo, tile: Tile) -> Fengpai {
        let kind = tile.kind();
        let is_wind = matches!(kind, TileKind::Honor(honor) if honor.is_wind());
        if diyizimo == Diyizimo::No || !is_wind {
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
    pub(super) fn to_each(&self, message: impl Fn(Wind) -> Message) -> Vec<(PlayerId, Message)> {
        Wind::ALL
            .map(|wind| (self.seating.player_id(wind), message(wind)))
            .to_vec()
    }

    pub(super) fn to_all(&self, message: &Message) -> Vec<(PlayerId, Message)> {
        self.to_each(|_| message.clone())
    }

    pub(super) fn reply(&self, shared: &Shared, menfeng: Wind) -> Reply {
        shared.reply[self.seating.player_id(menfeng)]
    }

    pub(super) fn try_dapai(
        &self,
        shared: &Shared,
        menfeng: Wind,
        discard: Discard,
        kind: DiscardKind,
    ) -> Option<DapaiResult> {
        try_dapai(
            &shared.rule,
            &self.shoupai[menfeng],
            discard,
            kind,
            self.shan.paishu(),
            shared.defen[self.seating.player_id(menfeng)],
        )
    }

    pub(super) fn win_for(&self, menfeng: Wind, lunban: Wind, cause: Cause) -> Win {
        let last = self.shan.paishu().is_empty();
        let ron_on = |tile| Rong {
            tile,
            from: menfeng
                .relative_to(lunban)
                .expect("ロンは他家の牌に対する和了"),
        };
        match cause {
            Cause::Zimo if self.diyizimo == Diyizimo::Yes => {
                Win::Heavenly(if menfeng == Wind::East {
                    Heavenly::Tenhou
                } else {
                    Heavenly::Chiihou
                })
            }
            Cause::Zimo if last => Win::Haitei,
            Cause::Zimo => Win::Tsumo,
            Cause::Lingshang => Win::Lingshang,
            Cause::Dapai(tile) => {
                let ron = ron_on(tile);
                if last {
                    Win::Houtei(ron)
                } else {
                    Win::Rong(ron)
                }
            }
            Cause::Qianggang(kakan) => Win::Qianggang(ron_on(kakan.added())),
        }
    }

    pub(super) fn allow_hule(
        &self,
        shared: &Shared,
        menfeng: Wind,
        lunban: Wind,
        cause: Cause,
    ) -> bool {
        allow_hule(
            &shared.rule,
            &self.shoupai[menfeng],
            self.win_for(menfeng, lunban, cause),
            shared.round.zhuangfeng,
            menfeng,
            self.neng_rong[menfeng],
        )
    }

    pub(super) fn kaigang(&mut self, shared: &mut Shared) {
        self.gang = false;
        if !shared.rule.kan_dora {
            return;
        }
        self.shan.kaigang();
        let baopai = *self.shan.baopai().last().expect("ドラ表示牌がある");
        let message = Message::Kaigang(Kaigang { baopai });
        shared.notify_players(self.to_all(&message));
    }

    fn miss_rong(&mut self, menfeng: Wind, tile: Tile) {
        let Shoupai::WaitingZimo(shoupai) = &self.shoupai[menfeng] else {
            panic!("ツモ牌か副露直後の牌がない");
        };
        if xiangting(&shoupai.clone().zimo(tile)).get() == -1 {
            self.neng_rong[menfeng] = NengRong::Furiten;
        }
    }

    /// `lunban` の席が出した `tile` に、和了を返答した席を、和了の順に集める。和了しなかった席は、和了できたならフリテンにする。
    pub(super) fn collect_rong(
        &mut self,
        shared: &Shared,
        lunban: Wind,
        tile: Tile,
    ) -> VecDeque<Wind> {
        let mut winners = VecDeque::new();
        for relative in OTHERS {
            let menfeng = lunban.shift(relative);
            if self.reply(shared, menfeng) == Reply::Hule {
                if shared.rule.simultaneous_wins == crate::rule::SimultaneousWins::HeadBump
                    && !winners.is_empty()
                {
                    continue;
                }
                winners.push_back(menfeng);
            } else {
                self.miss_rong(menfeng, tile);
            }
        }
        winners
    }
}
