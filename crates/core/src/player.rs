//! 席の判断に要る卓の情報。`Player` の名前は、`game` の `Player`（通知への返答）が使っている。

use crate::board::Board;
use crate::choice::{self, Diyizimo, NGang, NengRong};
use crate::fulou::{Chi, Daminggang, Gang, Peng, Relative};
use crate::he::He;
use crate::hule::{Hule, Rong};
use crate::hupai::Tianhu;
use crate::message::{Dapai as DapaiMessage, Gang as GangMessage, Kaiju, Message};
use crate::pai::Pai;
use crate::rule::Rule;
use crate::seat::{Feng, PlayerId};
use crate::shoupai::{Dapai, Shoupai, ShoupaiView};
use crate::xiangting::tingpai;

/// 席の判断に要る卓の情報。`Board` に、第一ツモか・卓の槓の数・ロンできるか（フリテン）を足す。
#[derive(Debug, Clone)]
pub struct Player {
    id: PlayerId,
    rule: Rule,
    model: Board,
    diyizimo: Diyizimo,
    n_gang: NGang,
    neng_rong: NengRong,
}

impl Player {
    /// 対局の開始から作る。
    pub fn new(kaiju: &Kaiju) -> Player {
        Player {
            id: kaiju.id,
            rule: kaiju.rule.clone(),
            model: Board::new(kaiju),
            diyizimo: Diyizimo::Yes,
            n_gang: NGang::ZERO,
            neng_rong: NengRong::Yes,
        }
    }

    /// 通知を反映する。
    pub fn on_message(&mut self, message: &Message) {
        self.action(message, |_| ());
    }

    /// 通知を反映し、`respond` で返答を決める。第一ツモの解除とフリテンは、返答を決めたあとに更新する。
    pub fn action<R>(&mut self, message: &Message, respond: impl FnOnce(&Player) -> R) -> R {
        match message {
            Message::Kaiju(kaiju) => {
                *self = Player::new(kaiju);
                respond(self)
            }
            Message::Qipai(_) => {
                self.model.apply(message);
                self.diyizimo = Diyizimo::Yes;
                self.n_gang = NGang::ZERO;
                self.neng_rong = NengRong::Yes;
                respond(self)
            }
            Message::Gangzimo(_) => {
                self.model.apply(message);
                self.n_gang = self.n_gang.increment();
                respond(self)
            }
            Message::Dapai(dapai) => {
                if dapai.menfeng == self.menfeng() && !self.shoupai().is_lizhi() {
                    self.neng_rong = NengRong::Yes;
                }
                self.model.apply(message);
                let reply = respond(self);
                self.after_dapai(dapai);
                reply
            }
            Message::Fulou(_) => {
                self.model.apply(message);
                let reply = respond(self);
                self.diyizimo = Diyizimo::No;
                reply
            }
            Message::Gang(gang) => {
                self.model.apply(message);
                let reply = respond(self);
                self.after_gang(gang);
                reply
            }
            Message::Zimo(_)
            | Message::Kaigang(_)
            | Message::Hule(_)
            | Message::Pingju(_)
            | Message::Jieju(_) => {
                self.model.apply(message);
                respond(self)
            }
        }
    }

    fn after_dapai(&mut self, dapai: &DapaiMessage) {
        if dapai.menfeng == self.menfeng() {
            self.diyizimo = Diyizimo::No;
            let he = self.he();
            if self.hulepai().into_iter().any(|pai| he.find(pai)) {
                self.neng_rong = NengRong::Furiten;
            }
        } else if self.is_waiting_on(dapai.dapai.pai) {
            self.neng_rong = NengRong::Furiten;
        }
    }

    fn after_gang(&mut self, gang: &GangMessage) {
        self.diyizimo = Diyizimo::No;
        if let (true, Gang::Jiagang(jiagang)) = (gang.menfeng != self.menfeng(), gang.m)
            && self.is_waiting_on(jiagang.added())
        {
            self.neng_rong = NengRong::Furiten;
        }
    }

    fn is_waiting_on(&self, pai: Pai) -> bool {
        self.hulepai()
            .into_iter()
            .any(|wait| wait.kind() == pai.kind())
    }

    /// 自席の手牌。配牌の前は panic する。
    pub fn shoupai(&self) -> &Shoupai {
        self.model.shoupai()
    }

    /// 自席の河。配牌の前は panic する。
    pub fn he(&self) -> &He {
        self.model.he(self.menfeng())
    }

    /// 自席の待ち牌。聴牌していないとき、ツモ待ちでないときは空。
    pub fn hulepai(&self) -> Vec<Pai> {
        match self.shoupai() {
            Shoupai::WaitingZimo(shoupai) if choice::is_tingpai(shoupai) => tingpai(shoupai),
            _ => Vec::new(),
        }
    }

    /// 卓の情報。
    pub fn model(&self) -> &Board {
        &self.model
    }

    /// 自席。
    pub fn id(&self) -> PlayerId {
        self.id
    }

    /// 自席のその局の門風。
    pub fn menfeng(&self) -> Feng {
        self.model.menfeng(self.id)
    }

    /// ルール。
    pub fn rule(&self) -> &Rule {
        &self.rule
    }

    /// 第一ツモか。
    pub fn diyizimo(&self) -> Diyizimo {
        self.diyizimo
    }

    /// 卓の槓の数。
    pub fn n_gang(&self) -> NGang {
        self.n_gang
    }

    /// ロンできるか。フリテンならできない。
    pub fn neng_rong(&self) -> NengRong {
        self.neng_rong
    }

    /// 自席のツモでの和了の種類。`gangzimo` は、嶺上牌のツモか。
    pub fn zimo_hule(&self, gangzimo: bool) -> Hule {
        if gangzimo {
            Hule::Lingshang
        } else if self.diyizimo == Diyizimo::Yes {
            Hule::Tianhu(if self.menfeng() == Feng::East {
                Tianhu::Tianhu
            } else {
                Tianhu::Dihu
            })
        } else if self.model.paishu().is_empty() {
            Hule::Haidimoyue
        } else {
            Hule::Zimo
        }
    }

    /// 他家の打牌か加槓でのロンの種類。ロンできる通知でなければ `None`。
    pub fn rong_hule(&self, message: &Message) -> Option<Hule> {
        let own = self.menfeng();
        let rong = |pai, menfeng| Rong {
            pai,
            from: own.relative_to(menfeng).expect("他家"),
        };
        match message {
            Message::Dapai(dapai) if dapai.menfeng != own => {
                let rong = rong(dapai.dapai.pai, dapai.menfeng);
                Some(if self.model.paishu().is_empty() {
                    Hule::Hedilaoyu(rong)
                } else {
                    Hule::Rong(rong)
                })
            }
            Message::Gang(gang) if gang.menfeng != own => match gang.m {
                Gang::Jiagang(jiagang) => {
                    Some(Hule::Qianggang(rong(jiagang.added(), gang.menfeng)))
                }
                Gang::Angang(_) => None,
            },
            _ => None,
        }
    }

    /// 打牌の候補。
    pub fn get_dapai(&self, shoupai: &Shoupai) -> Option<Vec<Dapai>> {
        choice::get_dapai(&self.rule, shoupai)
    }

    /// 上家の打牌 `pai` をチーする候補。
    pub fn get_chi_mianzi(&self, shoupai: &Shoupai, pai: Pai, from: Relative) -> Option<Vec<Chi>> {
        choice::get_chi_mianzi(&self.rule, shoupai, pai, from, self.model.paishu())
    }

    /// 他家の打牌 `pai` をポンする候補。
    pub fn get_peng_mianzi(
        &self,
        shoupai: &Shoupai,
        pai: Pai,
        from: Relative,
    ) -> Option<Vec<Peng>> {
        choice::get_peng_mianzi(shoupai, pai, from, self.model.paishu())
    }

    /// 他家の打牌 `pai` を大明槓する候補。
    pub fn get_daminggang_mianzi(
        &self,
        shoupai: &Shoupai,
        pai: Pai,
        from: Relative,
    ) -> Option<Vec<Daminggang>> {
        choice::get_daminggang_mianzi(shoupai, pai, from, self.model.paishu(), self.n_gang)
    }

    /// ツモ牌のあとの加槓・暗槓の候補。
    pub fn get_gang_mianzi(&self, shoupai: &Shoupai) -> Option<Vec<Gang>> {
        choice::get_gang_mianzi(&self.rule, shoupai, self.model.paishu(), self.n_gang)
    }

    /// リーチを宣言できる打牌の一覧。
    pub fn allow_lizhi(&self, shoupai: &Shoupai) -> Vec<Dapai> {
        choice::allow_lizhi(&self.rule, shoupai, self.model.paishu(), self.defen())
    }

    /// 打牌 `dapai` でリーチを宣言できるか。`dapai` が手牌に合わなければ panic する。
    pub fn allow_lizhi_with(&self, shoupai: &Shoupai, dapai: Dapai) -> bool {
        choice::allow_lizhi_with(
            &self.rule,
            shoupai,
            dapai,
            self.model.paishu(),
            self.defen(),
        )
    }

    /// 和了できるか。ロンは、フリテンでないときだけ。
    pub fn allow_hule(&self, shoupai: &Shoupai, hule_kind: Hule) -> bool {
        choice::allow_hule(
            &self.rule,
            shoupai,
            hule_kind,
            self.model.round().zhuangfeng,
            self.menfeng(),
            self.neng_rong,
        )
    }

    /// 九種九牌で流局にできるか。
    pub fn allow_pingju(&self, shoupai: &Shoupai) -> bool {
        choice::allow_pingju(&self.rule, shoupai, self.diyizimo)
    }

    /// ノーテン宣言できるか。
    pub fn allow_no_daopai(&self, shoupai: &Shoupai) -> bool {
        choice::allow_no_daopai(&self.rule, shoupai, self.model.paishu())
    }

    fn defen(&self) -> i32 {
        self.model.defen()[self.id]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hule::Rong;
    use crate::message::testing;
    use crate::message::testing::{dapai, fulou, gang, kaigang, pai, zimo};
    use crate::shoupai::{DapaiFrom, DapaiKind};

    fn id(n: u8) -> PlayerId {
        PlayerId::new(n).unwrap()
    }

    fn qipai(jushu: u8, own_shoupai: &str) -> Message {
        testing::qipai(Feng::East, jushu, "m1", own_shoupai)
    }

    const OWN: Feng = Feng::East;
    const OTHER: Feng = Feng::South;

    fn kaiju() -> Message {
        Message::Kaiju(Kaiju {
            id: id(1),
            rule: Rule::default(),
            qijia: id(1),
        })
    }

    fn shouqie_dapai(menfeng: Feng, s: &str) -> Message {
        dapai(menfeng, s, DapaiFrom::Shouqie, DapaiKind::Normal)
    }

    /// 席1が自席。起家も席1で、`jushu` が0なら門風は東。
    fn player(jushu: u8, own_shoupai: &str) -> Player {
        let Message::Kaiju(kaiju) = kaiju() else {
            unreachable!()
        };
        let mut player = Player::new(&kaiju);
        player.on_message(&qipai(jushu, own_shoupai));
        player
    }

    fn feed(player: &mut Player, messages: &[Message]) {
        for message in messages {
            player.on_message(message);
        }
    }

    #[test]
    fn a_new_deal_sets_the_initial_values() {
        let Message::Kaiju(kaiju) = kaiju() else {
            unreachable!()
        };
        let mut player = Player::new(&Kaiju {
            qijia: id(2),
            ..kaiju
        });
        player.on_message(&qipai(2, "m123p456s789z1234"));
        assert_eq!(player.menfeng(), Feng::South);
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        assert_eq!(player.n_gang(), NGang::ZERO);
        assert_eq!(player.neng_rong(), NengRong::Yes);
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z1234");
        assert_eq!(player.he().iter().count(), 0);
    }

    #[test]
    fn a_new_deal_resets_the_values_of_the_last_deal() {
        let mut player = player(0, "m123p456s789z1234");
        feed(&mut player, &[shouqie_dapai(Feng::South, "z1")]);
        feed(&mut player, &[fulou(Feng::West, "z111-")]);
        assert_eq!(player.diyizimo(), Diyizimo::No);
        player.on_message(&qipai(1, "m123p456s789z1234"));
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
    }

    #[test]
    fn a_draw_updates_the_shoupai_and_only_a_lingshang_draw_counts_a_gang() {
        let mut player = player(0, "m123p456s789z1234");
        player.on_message(&zimo(OWN, Some("z5")));
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z12345");
        assert_eq!(player.n_gang(), NGang::ZERO);

        let Message::Zimo(zimo) = zimo(OTHER, None) else {
            unreachable!()
        };
        player.on_message(&Message::Gangzimo(zimo));
        assert_eq!(player.n_gang().get(), 1);
    }

    #[test]
    fn a_discard_updates_the_shoupai() {
        let mut player = player(0, "m123p456s789z1234");
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z5")),
                dapai(OWN, "z5", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z1234");
    }

    #[test]
    fn the_first_round_of_draws_ends_with_the_own_discard() {
        let mut player = player(3, "m123p456s789z1234");
        let own = player.menfeng();
        assert_eq!(own, Feng::South);
        player.on_message(&shouqie_dapai(Feng::East, "z1"));
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        feed(
            &mut player,
            &[
                zimo(own, Some("z5")),
                dapai(own, "z5", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn a_discard_of_a_winning_tile_makes_the_player_furiten() {
        let mut player = player(0, "m123p46s789z11222");
        feed(
            &mut player,
            &[
                zimo(OWN, Some("p0")),
                dapai(OWN, "p0", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn a_discard_releases_the_furiten_when_the_winning_tiles_are_not_in_the_river() {
        let mut player = player(0, "m123p456s789z1122");
        feed(&mut player, &[shouqie_dapai(OTHER, "z1")]);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn the_furiten_is_released_up_to_the_lizhi_declaration() {
        let mut player = player(0, "m123p456s789z1122");
        feed(&mut player, &[shouqie_dapai(OTHER, "z1")]);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DapaiFrom::Moqie, DapaiKind::Lizhi),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn the_furiten_is_not_released_after_the_lizhi() {
        let mut player = player(0, "m123p456s789z1122*");
        feed(&mut player, &[shouqie_dapai(OTHER, "z1")]);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn missing_a_winning_tile_makes_the_player_furiten() {
        let mut player = player(0, "m123p46s789z11122");
        player.on_message(&shouqie_dapai(OTHER, "p0"));
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn the_furiten_of_a_missed_tile_is_decided_after_the_response() {
        let mut player = player(0, "m123p46s789z11122");
        let during = player.action(&shouqie_dapai(OTHER, "p0"), |player| player.neng_rong());
        assert_eq!(during, NengRong::Yes);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn the_first_round_of_draws_ends_after_the_response_to_a_fulou() {
        let mut player = player(1, "m123p456s789z1234");
        feed(&mut player, &[shouqie_dapai(OWN, "z3")]);
        let during = player.action(&fulou(Feng::West, "z333="), |player| player.diyizimo());
        assert_eq!(during, Diyizimo::Yes);
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn a_discard_that_is_not_a_winning_tile_is_not_missed() {
        let mut player = player(0, "m123p46s789z11122");
        player.on_message(&shouqie_dapai(OTHER, "p1"));
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn a_fulou_ends_the_first_round_of_draws() {
        let mut player = player(1, "m123p456s789z1234");
        feed(&mut player, &[shouqie_dapai(OWN, "z3")]);
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        feed(&mut player, &[fulou(Feng::West, "z333=")]);
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn a_gang_ends_the_first_round_of_draws() {
        let mut player = player(1, "m123p456s789z1234");
        player.on_message(&gang(OTHER, "m9999"));
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn missing_the_added_tile_of_a_jiagang_makes_the_player_furiten() {
        let mut player = player(0, "m34p456s788z11222");
        feed(
            &mut player,
            &[
                shouqie_dapai(Feng::North, "m5"),
                fulou(Feng::West, "m555-"),
                shouqie_dapai(Feng::North, "s4"),
                fulou(Feng::West, "s444-"),
                zimo(OWN, Some("s9")),
                shouqie_dapai(OWN, "s8"),
                gang(Feng::West, "s444-4"),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
        player.on_message(&gang(Feng::West, "m555-0"));
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn an_angang_is_not_a_chance_to_win() {
        let mut player = player(0, "m34p456s789z11222");
        player.on_message(&gang(OTHER, "m5555"));
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn a_new_indicator_is_added_to_the_board() {
        let mut player = player(0, "m123p456s789z1234");
        player.on_message(&kaigang("p1"));
        assert_eq!(player.model().baopai().last(), Some(&pai("p1")));
    }

    #[test]
    fn the_waits_are_empty_unless_the_shoupai_is_ready() {
        assert_eq!(
            player(0, "m123p456s789z1122").hulepai(),
            [pai("z1"), pai("z2")]
        );
        assert_eq!(player(0, "m135p246s789z1234").hulepai(), []);
    }

    fn rong(s: &str) -> Hule {
        Hule::Rong(Rong {
            pai: pai(s),
            from: Relative::Across,
        })
    }

    #[test]
    fn a_furiten_player_cannot_win_by_ron() {
        let clean = player(0, "m123p46s789z11122");
        assert!(clean.allow_hule(clean.shoupai(), rong("p5")));

        let mut furiten = player(0, "m123p46s789z11122");
        feed(
            &mut furiten,
            &[
                zimo(OWN, Some("p0")),
                dapai(OWN, "p0", DapaiFrom::Moqie, DapaiKind::Normal),
            ],
        );
        assert_eq!(furiten.neng_rong(), NengRong::Furiten);
        assert!(!furiten.allow_hule(furiten.shoupai(), rong("p5")));
    }

    #[test]
    fn nine_kinds_of_terminals_abort_only_in_the_first_round_of_draws() {
        let mut player = player(0, "m19p19s19z1234567");
        player.on_message(&zimo(OWN, Some("m2")));
        assert!(player.allow_pingju(&player.shoupai().clone()));
        feed(
            &mut player,
            &[
                dapai(OWN, "m2", DapaiFrom::Moqie, DapaiKind::Normal),
                zimo(OWN, Some("m3")),
            ],
        );
        assert!(!player.allow_pingju(&player.shoupai().clone()));
    }

    /// 状況役ありの場合(ハイテイ)、真を返すこと
    #[test]
    fn the_last_discard_is_a_hupai_for_ron() {
        let mut player = player(0, "m123p456s789z1122");
        let last = shouqie_dapai(OTHER, "z2");
        let allowed = |player: &Player| {
            let hule_kind = player.rong_hule(&last).unwrap();
            player.allow_hule(player.shoupai(), hule_kind)
        };
        assert!(!allowed(&player));
        for _ in 0..70 {
            player.on_message(&zimo(OTHER, None));
        }
        assert!(allowed(&player));
    }
}
