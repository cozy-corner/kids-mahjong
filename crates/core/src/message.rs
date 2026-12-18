//! 対局の通知と返答。

use crate::hand::{Discard, DiscardKind, Hand};
use crate::hule::HuleResult;
use crate::meld::{Call, Kan};
use crate::rule::Rule;
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::Round;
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

/// 配牌の手牌。全席が見える形と、1席だけが見える形のどちらか。
#[derive(Debug, Clone, PartialEq)]
pub enum Hands {
    /// 全席の配牌。門風で引く。
    All(Box<Seats<Hand>>),
    /// 門風 `Wind` の席の配牌だけ。
    Own(Wind, Hand),
}

/// 配牌。
#[derive(Debug, Clone, PartialEq)]
pub struct Qipai {
    /// 局。
    pub round: Round,
    /// 持ち点。門風で引く。
    pub defen: Seats<i32>,
    /// ドラ表示牌。
    pub baopai: Tile,
    /// 配牌。
    pub shoupai: Hands,
}

/// ツモ。嶺上牌のツモにも使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zimo {
    /// ツモった席。
    pub menfeng: Wind,
    /// ツモった牌。見えない席は `None`。
    pub tile: Option<Tile>,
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
    pub meld: Call,
}

/// 加槓・暗槓。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gang {
    /// カンした席。
    pub menfeng: Wind,
    /// カンの面子。
    pub meld: Kan,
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
    pub shoupai: Hand,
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
    pub shoupai: Seats<Option<Hand>>,
    /// 席ごとの点数の増減。
    pub payments: Seats<i32>,
}

/// 対局の終了。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jieju {
    /// 最終の持ち点。
    pub defen: Players<i32>,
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

impl Message {
    /// 門風 `menfeng` の席から見える範囲の通知にする。他の席の配牌とツモ牌を消す。
    pub fn view_for(&self, menfeng: Wind) -> Message {
        match self {
            Message::Qipai(qipai) => Message::Qipai(Qipai {
                shoupai: qipai.shoupai.view_for(menfeng),
                ..qipai.clone()
            }),
            Message::Zimo(zimo) => Message::Zimo(zimo.view_for(menfeng)),
            Message::Gangzimo(zimo) => Message::Gangzimo(zimo.view_for(menfeng)),
            other => other.clone(),
        }
    }
}

impl Hands {
    fn view_for(&self, menfeng: Wind) -> Hands {
        match self {
            Hands::All(all) => Hands::Own(menfeng, all[menfeng].clone()),
            Hands::Own(own, _) => {
                assert_eq!(
                    *own, menfeng,
                    "他席だけに見える配牌は、別の席に見せられない"
                );
                self.clone()
            }
        }
    }
}

impl Zimo {
    fn view_for(self, menfeng: Wind) -> Zimo {
        Zimo {
            tile: self.tile.filter(|_| self.menfeng == menfeng),
            ..self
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

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn qipai() -> Qipai {
        let hand = |s| Hand::from_notation(s).unwrap();
        Qipai {
            round: Round {
                zhuangfeng: Wind::East,
                jushu: Jushu::new(0).unwrap(),
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile("m1"),
            shoupai: Hands::All(Box::new(Seats::from([
                hand("m123p456s789z1234"),
                hand("m234p567s789z2233"),
                hand("m345p678s123z4455"),
                hand("m456p789s123z5566"),
            ]))),
        }
    }

    #[test]
    fn view_for_keeps_only_own_qipai_hand() {
        let full = qipai();
        for own in Wind::ALL {
            let Message::Qipai(seen) = Message::Qipai(full.clone()).view_for(own) else {
                panic!()
            };
            let Hands::All(all) = &full.shoupai else {
                panic!()
            };
            assert_eq!(seen.shoupai, Hands::Own(own, all[own].clone()));
            assert_eq!(seen.defen, full.defen);
            assert_eq!(seen.baopai, full.baopai);
        }
    }

    #[test]
    fn view_for_another_seat_of_an_own_qipai_is_a_bug() {
        let own = Qipai {
            shoupai: Hands::Own(
                Wind::East,
                Hand::from_notation("m123p456s789z1234").unwrap(),
            ),
            ..qipai()
        };
        let result = std::panic::catch_unwind(|| Message::Qipai(own).view_for(Wind::South));
        assert!(result.is_err());
    }

    #[test]
    fn view_for_hides_other_seats_drawn_tile() {
        let zimo = Zimo {
            menfeng: Wind::South,
            tile: Some(tile("p5")),
        };
        for make in [Message::Zimo, Message::Gangzimo] {
            assert_eq!(make(zimo).view_for(Wind::South), make(zimo));
            assert_eq!(
                make(zimo).view_for(Wind::East),
                make(Zimo { tile: None, ..zimo })
            );
        }
    }

    #[test]
    fn view_for_leaves_public_messages_alone() {
        let message = Message::Kaigang(Kaigang { baopai: tile("s9") });
        assert_eq!(message.view_for(Wind::West), message);
    }
}
