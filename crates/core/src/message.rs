//! 対局の通知と返答。

use crate::fulou::{Call, Kan};
use crate::hule::HuleResult;
use crate::rule::{RankPoint, Rule};
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::Round;
use crate::shoupai::{AfterZimo, Discard, DiscardKind, Shoupai, WaitingZimo};
use crate::tile::Tile;

/// 対局の開始。
#[derive(Debug, Clone, PartialEq)]
pub struct Kaiju {
    /// 通知を受け取る席。
    pub id: PlayerId,
    /// ルール。
    pub rule: Rule,
    /// 起家。
    pub qijia: PlayerId,
}

/// 配牌。席ごとに、自席の配牌だけが入る。
#[derive(Debug, Clone, PartialEq)]
pub struct Qipai {
    /// 局。
    pub round: Round,
    /// 持ち点。門風で引く。
    pub defen: Seats<i32>,
    /// ドラ表示牌。
    pub baopai: Tile,
    /// 自席の配牌。
    pub shoupai: WaitingZimo,
}

/// 全席の配牌。席ごとに `view_for` で `Qipai` にして配る。
#[derive(Debug, Clone, PartialEq)]
pub struct QipaiAll {
    /// 局。
    pub round: Round,
    /// 持ち点。門風で引く。
    pub defen: Seats<i32>,
    /// ドラ表示牌。
    pub baopai: Tile,
    /// 配牌。門風で引く。
    pub shoupai: Seats<WaitingZimo>,
}

/// ツモ。嶺上牌のツモにも使う。席ごとに、自席のツモ牌だけが入る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zimo {
    /// ツモった席。
    pub menfeng: Wind,
    /// ツモった牌。他席のツモは `None`。
    pub tile: Option<Tile>,
}

/// 全席に見えるツモ。席ごとに `view_for` で `Zimo` にして配る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZimoAll {
    /// ツモった席。
    pub menfeng: Wind,
    /// ツモった牌。
    pub tile: Tile,
}

/// 打牌。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dapai {
    /// 打った席。
    pub menfeng: Wind,
    /// 打った牌。
    pub discard: Discard,
    /// リーチの宣言を伴うか。
    pub kind: DiscardKind,
}

/// チー・ポン・大明槓。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fulou {
    /// 副露した席。
    pub menfeng: Wind,
    /// 副露の面子。
    pub m: Call,
}

/// 加槓・暗槓。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gang {
    /// カンした席。
    pub menfeng: Wind,
    /// カンの面子。
    pub m: Kan,
}

/// カンドラの表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kaigang {
    /// 新しいドラ表示牌。
    pub baopai: Tile,
}

/// 和了。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hule {
    /// 和了した席。
    pub menfeng: Wind,
    /// 和了時の手牌。ロンのときは和了牌を含む。
    pub shoupai: AfterZimo,
    /// ロンのとき、打った席。
    pub baojia: Option<Wind>,
    /// 裏ドラ表示牌。リーチしていないときは `None`。
    pub fubaopai: Option<Vec<Tile>>,
    /// 和了の結果。
    pub result: HuleResult,
}

/// 流局の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PingjuKind {
    /// 荒牌平局。
    Exhaustive,
    /// 流し満貫。
    NagashiMangan,
    /// 九種九牌。
    KyuushuKyuuhai,
    /// 四風連打。
    FourWinds,
    /// 四開槓。
    FourKan,
    /// 四家立直。
    FourRiichi,
    /// 三家和。
    TripleRon,
}

/// 流局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pingju {
    /// 流局の種類。
    pub kind: PingjuKind,
    /// 倒牌した手牌。門風で引く。倒牌しない席は `None`。
    pub shoupai: Seats<Option<Shoupai>>,
    /// 席ごとの点数の増減。
    pub fenpei: Seats<i32>,
}

/// 順位。1〜4。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Placing(u8);

impl Placing {
    /// 1位から4位まで。
    pub const ALL: [Placing; 4] = [Placing(1), Placing(2), Placing(3), Placing(4)];

    /// `n` から順位を作る。1〜4でなければ `None`。
    pub fn new(n: u8) -> Option<Placing> {
        (1..=4).contains(&n).then_some(Placing(n))
    }

    /// 順位を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

/// 対局の終了。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jieju {
    /// 最終の持ち点。終局時に残った供託は1位に加える。
    pub defen: Players<i32>,
    /// 順位。同点は起家に近い席が上。
    pub rank: Players<Placing>,
    /// 順位点を足した最終得点。千点単位。
    pub point: Players<RankPoint>,
}

/// 卓の全員に届く通知。
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// 対局の開始。
    Kaiju(Kaiju),
    /// 配牌。
    Qipai(Qipai),
    /// ツモ。
    Zimo(Zimo),
    /// 打牌。
    Dapai(Dapai),
    /// チー・ポン・大明槓。
    Fulou(Fulou),
    /// 加槓・暗槓。
    Gang(Gang),
    /// 嶺上牌のツモ。
    Gangzimo(Zimo),
    /// カンドラの表示。
    Kaigang(Kaigang),
    /// 和了。
    Hule(Hule),
    /// 流局。
    Pingju(Pingju),
    /// 対局の終了。
    Jieju(Jieju),
}

impl QipaiAll {
    /// 門風 `menfeng` の席に届ける配牌にする。
    pub fn view_for(&self, menfeng: Wind) -> Qipai {
        Qipai {
            round: self.round,
            defen: self.defen,
            baopai: self.baopai,
            shoupai: self.shoupai[menfeng].clone(),
        }
    }
}

impl ZimoAll {
    /// 門風 `menfeng` の席に届けるツモにする。
    pub fn view_for(self, menfeng: Wind) -> Zimo {
        Zimo {
            menfeng: self.menfeng,
            tile: (self.menfeng == menfeng).then_some(self.tile),
        }
    }
}

/// 通知への返答。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// 何もしない。
    None,
    /// 和了する。
    Hule,
    /// 九種九牌で流局する。
    Daopai,
    /// 加槓・暗槓する。
    Gang(Kan),
    /// 打牌する。
    Dapai(Discard, DiscardKind),
    /// チー・ポン・大明槓する。
    Fulou(Call),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hule::Deposits;
    use crate::seating::Jushu;
    use crate::shoupai::testing::waiting_zimo;

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn qipai_all() -> QipaiAll {
        let shoupai = waiting_zimo;
        QipaiAll {
            round: Round {
                zhuangfeng: Wind::East,
                jushu: Jushu::new(0).unwrap(),
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile("m1"),
            shoupai: Seats::from([
                shoupai("m123p456s789z1234"),
                shoupai("m234p567s789z2233"),
                shoupai("m345p678s123z4455"),
                shoupai("m456p789s123z5566"),
            ]),
        }
    }

    #[test]
    fn qipai_view_for_keeps_only_own_shoupai() {
        let all = qipai_all();
        for own in Wind::ALL {
            let seen = all.view_for(own);
            assert_eq!(seen.shoupai, all.shoupai[own]);
            assert_eq!(seen.round, all.round);
            assert_eq!(seen.defen, all.defen);
            assert_eq!(seen.baopai, all.baopai);
        }
    }

    #[test]
    fn zimo_view_for_hides_other_seats_tile() {
        let zimo = ZimoAll {
            menfeng: Wind::South,
            tile: tile("p5"),
        };
        for own in Wind::ALL {
            let expected = (own == Wind::South).then_some(tile("p5"));
            assert_eq!(zimo.view_for(own).tile, expected);
            assert_eq!(zimo.view_for(own).menfeng, Wind::South);
        }
    }
}

/// 他のモジュールのテストが、表記から通知を作るための関数。
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::FulouMessage;
    use crate::fulou::Fulou;
    use crate::hule::Deposits;
    use crate::seating::{Jushu, Round};
    use crate::shoupai::testing::waiting_zimo;
    use crate::shoupai::{Discard, DiscardFrom, DiscardKind};

    pub(crate) fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    /// 席0が自席、起家も席0の開局。
    pub(crate) fn kaiju(rule: Rule) -> Message {
        Message::Kaiju(Kaiju {
            id: PlayerId::ALL[0],
            rule,
            qijia: PlayerId::ALL[0],
        })
    }

    pub(crate) fn call(s: &str) -> Call {
        match Fulou::parse(s).unwrap() {
            Fulou::Chi(m) => Call::Chi(m),
            Fulou::Peng(m) => Call::Peng(m),
            Fulou::Daiminkan(m) => Call::Daiminkan(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    pub(crate) fn kan(s: &str) -> Kan {
        match Fulou::parse(s).unwrap() {
            Fulou::Kakan(m) => Kan::Kakan(m),
            Fulou::Ankan(m) => Kan::Ankan(m),
            m => panic!("カンではない: {m}"),
        }
    }

    pub(crate) fn qipai(zhuangfeng: Wind, jushu: u8, baopai: &str, own_shoupai: &str) -> Message {
        Message::Qipai(Qipai {
            round: Round {
                zhuangfeng,
                jushu: Jushu::new(jushu).unwrap(),
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile(baopai),
            shoupai: waiting_zimo(own_shoupai),
        })
    }

    pub(crate) fn zimo(menfeng: Wind, drawn: Option<&str>) -> Message {
        Message::Zimo(Zimo {
            menfeng,
            tile: drawn.map(tile),
        })
    }

    pub(crate) fn dapai(menfeng: Wind, s: &str, from: DiscardFrom, kind: DiscardKind) -> Message {
        Message::Dapai(Dapai {
            menfeng,
            discard: Discard {
                tile: tile(s),
                from,
            },
            kind,
        })
    }

    pub(crate) fn fulou(menfeng: Wind, fulou: &str) -> Message {
        Message::Fulou(FulouMessage {
            menfeng,
            m: call(fulou),
        })
    }

    pub(crate) fn gang(menfeng: Wind, fulou: &str) -> Message {
        Message::Gang(Gang {
            menfeng,
            m: kan(fulou),
        })
    }

    pub(crate) fn kaigang(baopai: &str) -> Message {
        Message::Kaigang(Kaigang {
            baopai: tile(baopai),
        })
    }
}
