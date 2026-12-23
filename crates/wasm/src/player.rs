//! 席が返せる返答。

use crate::notation::{self, Dash, Reply};
use mahjong_core::player::Player;
use mahjong_core::{Call, Dapai, Discard, DiscardKind, Fulou, Meld, Message};

const HULE: Reply = Reply::Hule { hule: Dash::Dash };
const DAOPAI: Reply = Reply::Daopai { daopai: Dash::Dash };
const NONE: Reply = Reply::None {};

/// 通知 `message` に返せる返答。`player` には、この通知が反映ずみ。
pub fn replies(player: &Player, message: &Message) -> Vec<Reply> {
    match message {
        Message::Zimo(zimo) if zimo.menfeng == player.menfeng() => action_zimo(player, false),
        Message::Gangzimo(zimo) if zimo.menfeng == player.menfeng() => action_zimo(player, true),
        Message::Dapai(dapai) => action_dapai(player, message, dapai),
        Message::Fulou(fulou) => action_fulou(player, fulou),
        Message::Gang(gang) if gang.menfeng != player.menfeng() => action_gang(player, message),
        _ => vec![NONE],
    }
}

fn action_zimo(player: &Player, gangzimo: bool) -> Vec<Reply> {
    let hand = player.shoupai();
    let mut replies = Vec::new();
    if player.allow_hule(hand, player.zimo_win(gangzimo)) {
        replies.push(HULE);
    }
    if player.allow_pingju(hand) {
        replies.push(DAOPAI);
    }
    replies.extend(
        player
            .get_gang_mianzi(hand)
            .unwrap_or_default()
            .into_iter()
            .map(|kan| Reply::Gang {
                gang: Meld::from(kan).to_string(),
            }),
    );
    let drawn = player.get_dapai(hand).unwrap_or_default();
    if hand.is_riichi() {
        replies.extend(
            drawn
                .last()
                .map(|&discard| dapai_reply(discard, DiscardKind::Normal)),
        );
    } else {
        replies.extend(
            drawn
                .into_iter()
                .map(|discard| dapai_reply(discard, DiscardKind::Normal)),
        );
        replies.extend(
            player
                .allow_lizhi(hand)
                .into_iter()
                .map(|discard| dapai_reply(discard, DiscardKind::Riichi)),
        );
    }
    replies
}

fn action_dapai(player: &Player, message: &Message, dapai: &Dapai) -> Vec<Reply> {
    let hand = player.shoupai();
    let mut replies = Vec::new();
    if let Some(from) = player.menfeng().relative_to(dapai.menfeng) {
        let tile = dapai.discard.tile;
        replies.extend(rong(player, message));
        replies.extend(fulou(
            player.get_daiminkan_mianzi(hand, tile, from),
            Call::Daiminkan,
        ));
        replies.extend(fulou(player.get_peng_mianzi(hand, tile, from), Call::Pon));
        replies.extend(fulou(player.get_chi_mianzi(hand, tile, from), Call::Chi));
    }
    if player.allow_no_daopai(hand) {
        replies.push(DAOPAI);
    }
    replies.push(NONE);
    replies
}

fn action_fulou(player: &Player, message: &Fulou) -> Vec<Reply> {
    if message.menfeng != player.menfeng() || matches!(message.meld, Call::Daiminkan(_)) {
        return vec![NONE];
    }
    player
        .get_dapai(player.shoupai())
        .unwrap_or_default()
        .into_iter()
        .map(|discard| dapai_reply(discard, DiscardKind::Normal))
        .collect()
}

fn action_gang(player: &Player, message: &Message) -> Vec<Reply> {
    rong(player, message).into_iter().chain([NONE]).collect()
}

fn rong(player: &Player, message: &Message) -> Option<Reply> {
    player
        .ron_win(message)
        .is_some_and(|win| player.allow_hule(player.shoupai(), win))
        .then_some(HULE)
}

fn fulou<M>(mianzi: Option<Vec<M>>, call: fn(M) -> Call) -> impl Iterator<Item = Reply> {
    mianzi
        .unwrap_or_default()
        .into_iter()
        .map(move |m| Reply::Fulou {
            fulou: Meld::from(call(m)).to_string(),
        })
}

fn dapai_reply(discard: Discard, kind: DiscardKind) -> Reply {
    Reply::Dapai {
        dapai: notation::discard(discard, kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mahjong_core::rule::Rule;
    use mahjong_core::{
        Deposits, DiscardFrom, Hand, Jushu, Kaiju, PlayerId, Qipai, Round, Seats, Tile, Wind, Zimo,
    };

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    /// 席0が自席で起家。
    fn dealt(rule: Rule, own_hand: &str) -> Player {
        let mut player = Player::new(&Kaiju {
            id: PlayerId::ALL[0],
            rule,
            qijia: PlayerId::ALL[0],
        });
        let Hand::WaitingZimo(shoupai) = Hand::from_notation(own_hand).unwrap() else {
            panic!("ツモ待ちでない");
        };
        player.on_message(&Message::Qipai(Qipai {
            round: Round {
                zhuangfeng: Wind::East,
                jushu: Jushu::new(0).unwrap(),
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile("m1"),
            shoupai,
        }));
        player
    }

    fn act(player: &mut Player, message: Message) -> Vec<Reply> {
        player.action(&message, |player| replies(player, &message))
    }

    fn zimo(menfeng: Wind, drawn: Option<&str>) -> Message {
        Message::Zimo(Zimo {
            menfeng,
            tile: drawn.map(tile),
        })
    }

    fn discard(menfeng: Wind, s: &str, from: DiscardFrom, kind: DiscardKind) -> Message {
        Message::Dapai(Dapai {
            menfeng,
            discard: Discard {
                tile: tile(s),
                from,
            },
            kind,
        })
    }

    fn dapai(menfeng: Wind, s: &str) -> Message {
        discard(menfeng, s, DiscardFrom::Drawn, DiscardKind::Normal)
    }

    fn fulou(s: &str) -> Reply {
        Reply::Fulou {
            fulou: s.to_string(),
        }
    }

    fn noten_rule() -> Rule {
        Rule {
            noten_declaration: true,
            ..Rule::default()
        }
    }

    /// 山を残り0枚にする。最後のツモは席 `menfeng`。
    fn exhaust(player: &mut Player, menfeng: Wind) {
        for _ in 0..69 {
            player.on_message(&zimo(Wind::South, None));
        }
        player.on_message(&zimo(menfeng, None));
    }

    fn discards(s: &[&str]) -> Vec<Reply> {
        s.iter()
            .map(|p| Reply::Dapai {
                dapai: p.to_string(),
            })
            .collect()
    }

    fn gang(s: &str) -> Reply {
        Reply::Gang {
            gang: s.to_string(),
        }
    }

    fn dapai_of(replies: &[Reply]) -> Vec<&str> {
        replies
            .iter()
            .filter_map(|reply| match reply {
                Reply::Dapai { dapai } => Some(dapai.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn after_riichi_only_the_drawn_tile_can_be_discarded() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        act(&mut player, zimo(Wind::East, Some("s1")));
        act(
            &mut player,
            discard(Wind::East, "s1", DiscardFrom::Drawn, DiscardKind::Riichi),
        );
        let seen = act(&mut player, zimo(Wind::East, Some("p9")));
        assert_eq!(seen, discards(&["p9_"]));
    }

    #[test]
    fn a_drawn_hand_offers_discards_and_riichi() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Wind::East, Some("p9")));
        let dapai = dapai_of(&seen);
        assert!(dapai.contains(&"p9_") && dapai.contains(&"z2"));
        let riichi: Vec<&str> = dapai.into_iter().filter(|p| p.ends_with('*')).collect();
        assert_eq!(riichi, ["z2*", "p9_*"]);
        assert!(!seen.contains(&NONE));
    }

    #[test]
    fn nine_terminals_on_the_first_draw_can_end_the_hand() {
        let mut player = dealt(Rule::default(), "m19p19s19z1234567");
        let seen = act(&mut player, zimo(Wind::East, Some("m5")));
        assert!(seen.contains(&DAOPAI));
    }

    #[test]
    fn a_furiten_hand_cannot_win_by_discard() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, dapai(Wind::South, "z2"));
        assert!(seen.contains(&HULE));

        act(&mut player, zimo(Wind::East, Some("z2")));
        act(&mut player, dapai(Wind::East, "z2"));
        let seen = act(&mut player, dapai(Wind::South, "z2"));
        assert_eq!(seen, [NONE]);
    }

    #[test]
    fn chi_is_offered_only_on_the_previous_seat() {
        let mut player = dealt(Rule::default(), "m23p456s789z11122");
        let seen = act(&mut player, dapai(Wind::North, "m4"));
        assert!(seen.contains(&fulou("m234-")));
        let seen = act(&mut player, dapai(Wind::South, "m4"));
        assert!(!seen.iter().any(|r| matches!(r, Reply::Fulou { .. })));
    }

    #[test]
    fn a_discard_can_be_called_in_every_way_the_hand_allows() {
        let mut player = dealt(Rule::default(), "m550p456s789z1112");
        let seen = act(&mut player, dapai(Wind::South, "m5"));
        assert!(seen.contains(&fulou("m5505+")));
        let pons = seen
            .iter()
            .filter(|r| matches!(r, Reply::Fulou { fulou } if fulou.len() == 5))
            .count();
        assert_eq!(pons, 2);
        assert!(seen.contains(&NONE));
    }

    #[test]
    fn tenpai_can_be_shown_or_not_on_the_last_discard_where_noten_is_allowed() {
        let mut player = dealt(noten_rule(), "m123p456s789z1112");
        exhaust(&mut player, Wind::South);
        let seen = act(&mut player, dapai(Wind::South, "m9"));
        assert_eq!(seen, [DAOPAI, NONE]);
    }

    #[test]
    fn tenpai_can_be_shown_or_not_on_the_own_last_discard_where_noten_is_allowed() {
        let mut player = dealt(noten_rule(), "m123p456s789z1112");
        for _ in 0..69 {
            player.on_message(&zimo(Wind::South, None));
        }
        act(&mut player, zimo(Wind::East, Some("m9")));
        let seen = act(&mut player, dapai(Wind::East, "m9"));
        assert_eq!(seen, [DAOPAI, NONE]);
    }

    #[test]
    fn the_last_discard_cannot_be_called() {
        let mut player = dealt(Rule::default(), "m550p456s789z1112");
        exhaust(&mut player, Wind::South);
        let seen = act(&mut player, dapai(Wind::South, "m5"));
        assert_eq!(seen, [NONE]);
    }

    #[test]
    fn no_kan_is_offered_after_four_kans() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        for _ in 0..4 {
            player.on_message(&Message::Gangzimo(Zimo {
                menfeng: Wind::South,
                tile: None,
            }));
        }
        let seen = act(&mut player, zimo(Wind::East, Some("z1")));
        assert!(!seen.iter().any(|r| matches!(r, Reply::Gang { .. })));
    }

    #[test]
    fn after_a_chi_the_swap_tiles_cannot_be_discarded() {
        let mut player = dealt(Rule::default(), "m1234p456s789z111");
        let Meld::Chi(chi) = Meld::parse("m1-23").unwrap() else {
            panic!("チーでない");
        };
        let message = Message::Fulou(Fulou {
            menfeng: Wind::East,
            meld: Call::Chi(chi),
        });
        act(&mut player, dapai(Wind::North, "m1"));
        let seen = act(&mut player, message);
        let dapai = dapai_of(&seen);
        assert!(!dapai.is_empty() && dapai.len() == seen.len());
        assert!(!dapai.contains(&"m1") && !dapai.contains(&"m4"));
    }

    #[test]
    fn a_drawn_tile_offers_zimo_and_ankan() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Wind::East, Some("z1")));
        assert!(seen.contains(&gang("z1111")));
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Wind::East, Some("z2")));
        assert!(seen.contains(&HULE));
    }

    #[test]
    fn an_added_kan_can_be_robbed() {
        let mut player = dealt(Rule::default(), "m23p456s789z11122");
        let Meld::Pon(pon) = Meld::parse("m444=").unwrap() else {
            panic!("ポンでない");
        };
        let Meld::Kakan(kakan) = Meld::parse("m444=4").unwrap() else {
            panic!("加槓でない");
        };
        act(&mut player, zimo(Wind::North, None));
        act(&mut player, dapai(Wind::North, "m4"));
        act(
            &mut player,
            Message::Fulou(Fulou {
                menfeng: Wind::South,
                meld: pon.into(),
            }),
        );
        act(&mut player, dapai(Wind::South, "s1"));
        act(&mut player, zimo(Wind::East, Some("z7")));
        act(&mut player, dapai(Wind::East, "z7"));
        act(&mut player, zimo(Wind::South, None));
        let message = Message::Gang(mahjong_core::Gang {
            menfeng: Wind::South,
            meld: kakan.into(),
        });
        let seen = act(&mut player, message);
        assert_eq!(seen, [HULE, NONE]);
    }
}
