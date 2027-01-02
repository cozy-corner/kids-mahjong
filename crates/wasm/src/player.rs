//! 席が返せる返答。

use crate::notation::{self, Dash, Empty, Reply};
use mahjong_core::player::Player;
use mahjong_core::{
    Dapai, DapaiKind, DapaiMessage, FulouMessage, FulouMianzi, Message, ShoupaiView,
};

const HULE: Reply = Reply::Hule { hule: Dash::Dash };
const DAOPAI: Reply = Reply::Daopai { daopai: Dash::Dash };
const NONE: Reply = Reply::None(Empty {});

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
    let shoupai = player.shoupai();
    let mut replies = Vec::new();
    if player.allow_hule(shoupai, player.zimo_hule(gangzimo)) {
        replies.push(HULE);
    }
    if player.allow_pingju(shoupai) {
        replies.push(DAOPAI);
    }
    replies.extend(
        player
            .get_gang_mianzi(shoupai)
            .unwrap_or_default()
            .into_iter()
            .map(|gang| Reply::Gang {
                gang: notation::mianzi(gang),
            }),
    );
    let dapai = player.get_dapai(shoupai).unwrap_or_default();
    if shoupai.is_lizhi() {
        replies.extend(
            dapai
                .last()
                .map(|&dapai| dapai_reply(dapai, DapaiKind::Normal)),
        );
    } else {
        replies.extend(
            dapai
                .into_iter()
                .map(|dapai| dapai_reply(dapai, DapaiKind::Normal)),
        );
        replies.extend(
            player
                .allow_lizhi(shoupai)
                .into_iter()
                .map(|dapai| dapai_reply(dapai, DapaiKind::Lizhi)),
        );
    }
    replies
}

fn action_dapai(player: &Player, message: &Message, dapai: &DapaiMessage) -> Vec<Reply> {
    let shoupai = player.shoupai();
    let mut replies = Vec::new();
    if let Some(from) = player.menfeng().relative_to(dapai.menfeng) {
        let pai = dapai.dapai.pai;
        replies.extend(rong(player, message));
        replies.extend(fulou(
            player.get_daminggang_mianzi(shoupai, pai, from),
            FulouMianzi::Daminggang,
        ));
        replies.extend(fulou(
            player.get_peng_mianzi(shoupai, pai, from),
            FulouMianzi::Peng,
        ));
        replies.extend(fulou(
            player.get_chi_mianzi(shoupai, pai, from),
            FulouMianzi::Chi,
        ));
    }
    if player.allow_no_daopai(shoupai) {
        replies.push(DAOPAI);
    }
    replies.push(NONE);
    replies
}

fn action_fulou(player: &Player, message: &FulouMessage) -> Vec<Reply> {
    if message.menfeng != player.menfeng() || matches!(message.m, FulouMianzi::Daminggang(_)) {
        return vec![NONE];
    }
    player
        .get_dapai(player.shoupai())
        .unwrap_or_default()
        .into_iter()
        .map(|dapai| dapai_reply(dapai, DapaiKind::Normal))
        .collect()
}

fn action_gang(player: &Player, message: &Message) -> Vec<Reply> {
    rong(player, message).into_iter().chain([NONE]).collect()
}

fn rong(player: &Player, message: &Message) -> Option<Reply> {
    player
        .rong_hule(message)
        .is_some_and(|hule_kind| player.allow_hule(player.shoupai(), hule_kind))
        .then_some(HULE)
}

fn fulou<M>(mianzi: Option<Vec<M>>, fulou: fn(M) -> FulouMianzi) -> impl Iterator<Item = Reply> {
    mianzi
        .unwrap_or_default()
        .into_iter()
        .map(move |m| Reply::Fulou {
            fulou: notation::mianzi(fulou(m)),
        })
}

fn dapai_reply(dapai: Dapai, kind: DapaiKind) -> Reply {
    Reply::Dapai {
        dapai: notation::dapai(dapai, kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{chi, jiagang, peng};
    use mahjong_core::rule::Rule;
    use mahjong_core::{
        DapaiFrom, Feng, Jicun, Jushu, Kaiju, Pai, PlayerId, Qipai, Round, Seats, Shoupai, Zimo,
    };

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    /// 席0が自席で起家。
    fn dealt(rule: Rule, own_shoupai: &str) -> Player {
        let mut player = Player::new(&Kaiju {
            id: PlayerId::ALL[0],
            rule,
            qijia: PlayerId::ALL[0],
        });
        let Shoupai::WaitingZimo(shoupai) = Shoupai::from_notation(own_shoupai).unwrap() else {
            panic!("ツモ待ちでない");
        };
        player.on_message(&Message::Qipai(Qipai {
            round: Round {
                zhuangfeng: Feng::East,
                jushu: Jushu::new(0).unwrap(),
                jicun: Jicun::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: pai("m1"),
            shoupai,
        }));
        player
    }

    fn act(player: &mut Player, message: Message) -> Vec<Reply> {
        player.action(&message, |player| replies(player, &message))
    }

    fn zimo(menfeng: Feng, zimo: Option<&str>) -> Message {
        Message::Zimo(Zimo {
            menfeng,
            pai: zimo.map(pai),
        })
    }

    fn dapai_with(menfeng: Feng, s: &str, from: DapaiFrom, kind: DapaiKind) -> Message {
        Message::Dapai(DapaiMessage {
            menfeng,
            dapai: Dapai { pai: pai(s), from },
            kind,
        })
    }

    fn dapai(menfeng: Feng, s: &str) -> Message {
        dapai_with(menfeng, s, DapaiFrom::Moqie, DapaiKind::Normal)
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
    fn exhaust(player: &mut Player, menfeng: Feng) {
        for _ in 0..69 {
            player.on_message(&zimo(Feng::South, None));
        }
        player.on_message(&zimo(menfeng, None));
    }

    fn dapai_replies(s: &[&str]) -> Vec<Reply> {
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
    fn after_lizhi_only_the_zimo_pai_can_be_discarded() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        act(&mut player, zimo(Feng::East, Some("s1")));
        act(
            &mut player,
            dapai_with(Feng::East, "s1", DapaiFrom::Moqie, DapaiKind::Lizhi),
        );
        let seen = act(&mut player, zimo(Feng::East, Some("p9")));
        assert_eq!(seen, dapai_replies(&["p9_"]));
    }

    #[test]
    fn a_zimo_shoupai_offers_discards_and_lizhi() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Feng::East, Some("p9")));
        let dapai = dapai_of(&seen);
        assert!(dapai.contains(&"p9_") && dapai.contains(&"z2"));
        let lizhi: Vec<&str> = dapai.into_iter().filter(|p| p.ends_with('*')).collect();
        assert_eq!(lizhi, ["z2*", "p9_*"]);
        assert!(!seen.contains(&NONE));
    }

    #[test]
    fn nine_terminals_on_the_first_draw_can_end_the_hand() {
        let mut player = dealt(Rule::default(), "m19p19s19z1234567");
        let seen = act(&mut player, zimo(Feng::East, Some("m5")));
        assert!(seen.contains(&DAOPAI));
    }

    #[test]
    fn a_furiten_shoupai_cannot_hule_by_discard() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, dapai(Feng::South, "z2"));
        assert!(seen.contains(&HULE));

        act(&mut player, zimo(Feng::East, Some("z2")));
        act(&mut player, dapai(Feng::East, "z2"));
        let seen = act(&mut player, dapai(Feng::South, "z2"));
        assert_eq!(seen, [NONE]);
    }

    #[test]
    fn chi_is_offered_only_on_the_previous_seat() {
        let mut player = dealt(Rule::default(), "m23p456s789z11122");
        let seen = act(&mut player, dapai(Feng::North, "m4"));
        assert!(seen.contains(&fulou("m234-")));
        let seen = act(&mut player, dapai(Feng::South, "m4"));
        assert!(!seen.iter().any(|r| matches!(r, Reply::Fulou { .. })));
    }

    #[test]
    fn a_discard_can_be_called_in_every_way_the_shoupai_allows() {
        let mut player = dealt(Rule::default(), "m550p456s789z1112");
        let seen = act(&mut player, dapai(Feng::South, "m5"));
        assert!(seen.contains(&fulou("m5505+")));
        let pengs = seen
            .iter()
            .filter(|r| matches!(r, Reply::Fulou { fulou } if fulou.len() == 5))
            .count();
        assert_eq!(pengs, 2);
        assert!(seen.contains(&NONE));
    }

    #[test]
    fn tenpai_can_be_shown_or_not_on_the_last_discard_where_noten_is_allowed() {
        let mut player = dealt(noten_rule(), "m123p456s789z1112");
        exhaust(&mut player, Feng::South);
        let seen = act(&mut player, dapai(Feng::South, "m9"));
        assert_eq!(seen, [DAOPAI, NONE]);
    }

    #[test]
    fn tenpai_can_be_shown_or_not_on_the_own_last_discard_where_noten_is_allowed() {
        let mut player = dealt(noten_rule(), "m123p456s789z1112");
        for _ in 0..69 {
            player.on_message(&zimo(Feng::South, None));
        }
        act(&mut player, zimo(Feng::East, Some("m9")));
        let seen = act(&mut player, dapai(Feng::East, "m9"));
        assert_eq!(seen, [DAOPAI, NONE]);
    }

    #[test]
    fn the_last_discard_cannot_be_called() {
        let mut player = dealt(Rule::default(), "m550p456s789z1112");
        exhaust(&mut player, Feng::South);
        let seen = act(&mut player, dapai(Feng::South, "m5"));
        assert_eq!(seen, [NONE]);
    }

    #[test]
    fn no_gang_is_offered_after_four_gangs() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        for _ in 0..4 {
            player.on_message(&Message::Gangzimo(Zimo {
                menfeng: Feng::South,
                pai: None,
            }));
        }
        let seen = act(&mut player, zimo(Feng::East, Some("z1")));
        assert!(!seen.iter().any(|r| matches!(r, Reply::Gang { .. })));
    }

    #[test]
    fn after_a_chi_the_swap_tiles_cannot_be_discarded() {
        let mut player = dealt(Rule::default(), "m1234p456s789z111");
        let chi = chi("m1-23");
        let message = Message::Fulou(FulouMessage {
            menfeng: Feng::East,
            m: FulouMianzi::Chi(chi),
        });
        act(&mut player, dapai(Feng::North, "m1"));
        let seen = act(&mut player, message);
        let dapai = dapai_of(&seen);
        assert!(!dapai.is_empty() && dapai.len() == seen.len());
        assert!(!dapai.contains(&"m1") && !dapai.contains(&"m4"));
    }

    #[test]
    fn a_zimo_pai_offers_zimo_and_angang() {
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Feng::East, Some("z1")));
        assert!(seen.contains(&gang("z1111")));
        let mut player = dealt(Rule::default(), "m123p456s789z1112");
        let seen = act(&mut player, zimo(Feng::East, Some("z2")));
        assert!(seen.contains(&HULE));
    }

    #[test]
    fn an_added_gang_can_be_robbed() {
        let mut player = dealt(Rule::default(), "m23p456s789z11122");
        let peng = peng("m444=");
        let jiagang = jiagang("m444=4");
        act(&mut player, zimo(Feng::North, None));
        act(&mut player, dapai(Feng::North, "m4"));
        act(
            &mut player,
            Message::Fulou(FulouMessage {
                menfeng: Feng::South,
                m: peng.into(),
            }),
        );
        act(&mut player, dapai(Feng::South, "s1"));
        act(&mut player, zimo(Feng::East, Some("z7")));
        act(&mut player, dapai(Feng::East, "z7"));
        act(&mut player, zimo(Feng::South, None));
        let message = Message::Gang(mahjong_core::GangMessage {
            menfeng: Feng::South,
            m: jiagang.into(),
        });
        let seen = act(&mut player, message);
        assert_eq!(seen, [HULE, NONE]);
    }
}
