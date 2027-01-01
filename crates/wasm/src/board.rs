//! 画面に渡す卓。

use crate::notation::{self, Shoupai};
use mahjong_core::{PlayerId, Wind};
use serde::Serialize;
use tsify::Tsify;

/// 山のうち、画面に見える分。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
#[tsify(missing_as_null)]
pub struct Shan {
    /// 残り枚数。
    pub paishu: u8,
    /// ドラ表示牌。
    pub baopai: Vec<String>,
    /// 裏ドラ表示牌。和了で見えたときだけ。
    pub fubaopai: Option<Vec<String>>,
}

/// 卓。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
#[tsify(missing_as_null)]
pub struct Board {
    /// 場風。
    pub zhuangfeng: u8,
    /// 局数。
    pub jushu: u8,
    /// 積み棒。
    pub changbang: u16,
    /// 供託のリーチ棒。
    pub lizhibang: u16,
    /// 持ち点。席の番号（id）で引く。
    pub defen: [i32; 4],
    /// 門風（l）の席の番号。
    pub player_id: [u8; 4],
    /// 手番の門風。手番がないときは -1。
    pub lunban: i8,
    /// 山。配牌の前は `None`。
    pub shan: Option<Shan>,
    /// 手牌。門風で引く。
    pub shoupai: Vec<Shoupai>,
    /// 河。門風で引く。鳴かれた牌には向きの記号が付く。
    pub he: Vec<Vec<String>>,
}

/// 席が持つ卓を変換する。
pub fn board(board: &mahjong_core::Board) -> Board {
    let defen = PlayerId::ALL.map(|id| board.defen()[id]);
    if !board.is_dealt() {
        return Board {
            zhuangfeng: 0,
            jushu: 0,
            changbang: 0,
            lizhibang: 0,
            defen,
            player_id: PlayerId::ALL.map(PlayerId::get),
            lunban: -1,
            shan: None,
            shoupai: Vec::new(),
            he: Vec::new(),
        };
    }
    let round = board.round();
    let mut player_id = [0; 4];
    for id in PlayerId::ALL {
        player_id[usize::from(notation::l(board.menfeng(id)))] = id.get();
    }
    let own = board.menfeng(board.id());
    Board {
        zhuangfeng: notation::l(round.zhuangfeng),
        jushu: round.jushu.get(),
        changbang: round.deposits.honba,
        lizhibang: round.deposits.lizhibang,
        defen,
        player_id,
        lunban: board.lunban().map_or(-1, |wind| notation::l(wind) as i8),
        shan: Some(Shan {
            paishu: board.paishu().get(),
            baopai: notation::tiles(board.baopai()),
            fubaopai: board.fubaopai().map(notation::tiles),
        }),
        shoupai: Wind::ALL
            .map(|wind| match board.revealed(wind) {
                Some(shoupai) => notation::shoupai(shoupai),
                None if wind == own => notation::shoupai(board.shoupai()),
                None => notation::hidden(board.open_hand(wind)),
            })
            .into(),
        he: Wind::ALL
            .map(|wind| board.he(wind).iter().map(notation::discarded).collect())
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{daiminkan, peng};
    use mahjong_core::rule::Rule;
    use mahjong_core::{
        Dapai, Deposits, Discard, DiscardFrom, DiscardKind, FulouMessage, Hule, HuleDetail,
        HuleResult, Jushu, Kaigang, Kaiju, Message, Pingju, PingjuKind, PlayerId, Qipai, Round,
        Seats, Shoupai as CoreShoupai, Tile, YakumanCount, YakumanMultiple, Zimo,
    };

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    /// 席0が自席で起家。
    fn dealt() -> mahjong_core::Board {
        let mut core = mahjong_core::Board::new(&Kaiju {
            id: PlayerId::ALL[0],
            rule: Rule::default(),
            qijia: PlayerId::ALL[0],
        });
        let CoreShoupai::WaitingZimo(shoupai) =
            CoreShoupai::from_notation("z11m40p123s789z567").unwrap()
        else {
            panic!("ツモ待ちでない");
        };
        core.apply(&Message::Qipai(Qipai {
            round: Round {
                zhuangfeng: Wind::East,
                jushu: Jushu::new(0).unwrap(),
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile("m1"),
            shoupai,
        }));
        core
    }

    fn zimo(menfeng: Wind, drawn: Option<&str>) -> Message {
        Message::Zimo(Zimo {
            menfeng,
            tile: drawn.map(tile),
        })
    }

    fn dapai(menfeng: Wind, s: &str) -> Message {
        Message::Dapai(Dapai {
            menfeng,
            discard: Discard {
                tile: tile(s),
                from: DiscardFrom::Drawn,
            },
            kind: DiscardKind::Normal,
        })
    }

    #[test]
    fn board_before_the_deal_has_no_shan() {
        let core = mahjong_core::Board::new(&Kaiju {
            id: PlayerId::ALL[0],
            rule: Rule::default(),
            qijia: PlayerId::ALL[1],
        });
        let seen = board(&core);
        assert_eq!(seen.shan, None);
        assert_eq!(seen.defen, [25000; 4]);
        assert_eq!(seen.player_id, [0, 1, 2, 3]);
        assert_eq!(seen.lunban, -1);
        assert!(seen.shoupai.is_empty() && seen.he.is_empty());
    }

    #[test]
    fn own_shoupai_is_sorted_and_keeps_the_drawn_tile_apart() {
        let mut core = dealt();
        core.apply(&zimo(Wind::East, Some("m2")));
        let seen = board(&core);
        let own = &seen.shoupai[0];
        assert_eq!(
            own.bingpai,
            [
                "m4", "m0", "p1", "p2", "p3", "s7", "s8", "s9", "z1", "z1", "z5", "z6", "z7"
            ]
        );
        assert_eq!(own.zimo.as_deref(), Some("m2"));
        assert_eq!(seen.shoupai[1].bingpai, vec!["_"; 13]);
        assert_eq!(seen.shoupai[1].zimo, None);
        assert_eq!(seen.lunban, 0);
        assert_eq!(seen.shan.map(|shan| shan.paishu), Some(69));
    }

    #[test]
    fn other_seats_show_a_drawn_tile_only_after_drawing() {
        let mut core = dealt();
        core.apply(&zimo(Wind::East, Some("m2")));
        core.apply(&dapai(Wind::East, "m2"));
        core.apply(&zimo(Wind::South, None));
        let seen = board(&core);
        assert_eq!(seen.shoupai[1].bingpai.len(), 13);
        assert_eq!(seen.shoupai[1].zimo.as_deref(), Some("_"));

        core.apply(&dapai(Wind::South, "z1"));
        let peng = peng("z111+");
        core.apply(&Message::Fulou(FulouMessage {
            menfeng: Wind::East,
            m: peng.into(),
        }));
        core.apply(&Message::Dapai(Dapai {
            menfeng: Wind::East,
            discard: Discard {
                tile: tile("z5"),
                from: DiscardFrom::Hand,
            },
            kind: DiscardKind::Normal,
        }));
        core.apply(&zimo(Wind::South, None));
        core.apply(&dapai(Wind::South, "p9"));
        let seen = board(&core);
        assert_eq!(seen.he[0], ["m2_", "z5"]);
        assert_eq!(seen.he[1], ["z1_+", "p9_"]);
        assert_eq!(seen.shoupai[0].fulou, ["z111+"]);
        assert_eq!(seen.shoupai[1].zimo, None);
    }

    #[test]
    fn another_seat_has_no_drawn_tile_after_a_call() {
        let mut core = dealt();
        core.apply(&zimo(Wind::East, Some("m2")));
        core.apply(&dapai(Wind::East, "m2"));
        let peng = peng("m222-");
        core.apply(&Message::Fulou(FulouMessage {
            menfeng: Wind::South,
            m: peng.into(),
        }));
        let seen = board(&core);
        assert_eq!(seen.shoupai[1].bingpai, vec!["_"; 11]);
        assert_eq!(seen.shoupai[1].zimo, None);
        assert_eq!(seen.shoupai[1].fulou, ["m222-"]);
        assert_eq!(seen.he[0], ["m2_-"]);
    }

    #[test]
    fn the_replacement_tile_stays_apart_after_the_new_dora() {
        let mut core = dealt();
        core.apply(&zimo(Wind::East, Some("m2")));
        core.apply(&dapai(Wind::East, "m2"));
        let kan = daiminkan("m2222-");
        core.apply(&Message::Fulou(FulouMessage {
            menfeng: Wind::South,
            m: kan.into(),
        }));
        core.apply(&Message::Gangzimo(Zimo {
            menfeng: Wind::South,
            tile: None,
        }));
        core.apply(&Message::Kaigang(Kaigang { baopai: tile("p1") }));
        let seen = board(&core);
        assert_eq!(seen.shoupai[1].bingpai, vec!["_"; 10]);
        assert_eq!(seen.shoupai[1].zimo.as_deref(), Some("_"));
    }

    #[test]
    fn a_winning_shoupai_is_shown_with_the_tile_only_on_zimo() {
        for (baojia, winning) in [(Some(Wind::East), None), (None, Some("z2"))] {
            let CoreShoupai::WaitingZimo(shoupai) =
                CoreShoupai::from_notation("m123p456s789z1112").unwrap()
            else {
                panic!("ツモ待ちでない");
            };
            let mut core = dealt();
            core.apply(&Message::Hule(Hule {
                menfeng: Wind::South,
                shoupai: shoupai.zimo(tile("z2")),
                baojia,
                fubaopai: None,
                result: HuleResult {
                    yaku: Vec::new(),
                    detail: HuleDetail::Yakuman(YakumanCount::from(YakumanMultiple::Single)),
                    score: 1300,
                    fenpei: Seats::from([-1300, 1300, 0, 0]),
                },
            }));
            let seen = board(&core);
            assert_eq!(seen.shoupai[1].bingpai.len(), 13);
            assert_eq!(seen.shoupai[1].zimo.as_deref(), winning);
        }
    }

    #[test]
    fn a_revealed_shoupai_is_shown() {
        let mut core = dealt();
        core.apply(&Message::Pingju(Pingju {
            kind: PingjuKind::Exhaustive,
            shoupai: Seats::from([
                None,
                None,
                Some(CoreShoupai::from_notation("m123p456s789z1112").unwrap()),
                None,
            ]),
            fenpei: Seats::from([-1000, -1000, 3000, -1000]),
        }));
        let seen = board(&core);
        assert_eq!(seen.shoupai[2].bingpai[12], "z2");
        assert_eq!(seen.shoupai[3].bingpai, vec!["_"; 13]);
    }
}
