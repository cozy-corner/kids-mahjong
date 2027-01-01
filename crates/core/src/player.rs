//! 席の判断に要る卓の情報。`Player` の名前は、`game` の `Player`（通知への返答）が使っている。

use crate::board::Board;
use crate::choice::{self, Diyizimo, NGang, NengRong};
use crate::fulou::{Chi, Daiminkan, Kan, Peng, Relative};
use crate::he::He;
use crate::hule::{Rong, Win};
use crate::message::{Dapai, Gang, Kaiju, Message};
use crate::rule::Rule;
use crate::seat::{PlayerId, Wind};
use crate::shoupai::{Discard, Shoupai, ShoupaiView};
use crate::tile::Tile;
use crate::xiangting::tingpai;
use crate::yaku::Heavenly;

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

    fn after_dapai(&mut self, dapai: &Dapai) {
        if dapai.menfeng == self.menfeng() {
            self.diyizimo = Diyizimo::No;
            let he = self.he();
            if self.hulepai().into_iter().any(|tile| he.find(tile)) {
                self.neng_rong = NengRong::Furiten;
            }
        } else if self.is_waiting_on(dapai.discard.tile) {
            self.neng_rong = NengRong::Furiten;
        }
    }

    fn after_gang(&mut self, gang: &Gang) {
        self.diyizimo = Diyizimo::No;
        if let (true, Kan::Kakan(kakan)) = (gang.menfeng != self.menfeng(), gang.m)
            && self.is_waiting_on(kakan.added())
        {
            self.neng_rong = NengRong::Furiten;
        }
    }

    fn is_waiting_on(&self, tile: Tile) -> bool {
        self.hulepai()
            .into_iter()
            .any(|wait| wait.kind() == tile.kind())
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
    pub fn hulepai(&self) -> Vec<Tile> {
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
    pub fn menfeng(&self) -> Wind {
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
    pub fn zimo_win(&self, gangzimo: bool) -> Win {
        if gangzimo {
            Win::Lingshang
        } else if self.diyizimo == Diyizimo::Yes {
            Win::Heavenly(if self.menfeng() == Wind::East {
                Heavenly::Tenhou
            } else {
                Heavenly::Chiihou
            })
        } else if self.model.paishu().is_empty() {
            Win::Haitei
        } else {
            Win::Zimo
        }
    }

    /// 他家の打牌か加槓でのロンの種類。ロンできる通知でなければ `None`。
    pub fn rong_win(&self, message: &Message) -> Option<Win> {
        let own = self.menfeng();
        let ron = |tile, menfeng| Rong {
            tile,
            from: own.relative_to(menfeng).expect("他家"),
        };
        match message {
            Message::Dapai(dapai) if dapai.menfeng != own => {
                let ron = ron(dapai.discard.tile, dapai.menfeng);
                Some(if self.model.paishu().is_empty() {
                    Win::Houtei(ron)
                } else {
                    Win::Rong(ron)
                })
            }
            Message::Gang(gang) if gang.menfeng != own => match gang.m {
                Kan::Kakan(kakan) => Some(Win::Qianggang(ron(kakan.added(), gang.menfeng))),
                Kan::Ankan(_) => None,
            },
            _ => None,
        }
    }

    /// 打牌の候補。
    pub fn get_dapai(&self, shoupai: &Shoupai) -> Option<Vec<Discard>> {
        choice::get_dapai(&self.rule, shoupai)
    }

    /// 上家の打牌 `tile` をチーする候補。
    pub fn get_chi_mianzi(
        &self,
        shoupai: &Shoupai,
        tile: Tile,
        from: Relative,
    ) -> Option<Vec<Chi>> {
        choice::get_chi_mianzi(&self.rule, shoupai, tile, from, self.model.paishu())
    }

    /// 他家の打牌 `tile` をポンする候補。
    pub fn get_peng_mianzi(
        &self,
        shoupai: &Shoupai,
        tile: Tile,
        from: Relative,
    ) -> Option<Vec<Peng>> {
        choice::get_peng_mianzi(shoupai, tile, from, self.model.paishu())
    }

    /// 他家の打牌 `tile` を大明槓する候補。
    pub fn get_daiminkan_mianzi(
        &self,
        shoupai: &Shoupai,
        tile: Tile,
        from: Relative,
    ) -> Option<Vec<Daiminkan>> {
        choice::get_daiminkan_mianzi(shoupai, tile, from, self.model.paishu(), self.n_gang)
    }

    /// ツモ牌のあとの加槓・暗槓の候補。
    pub fn get_gang_mianzi(&self, shoupai: &Shoupai) -> Option<Vec<Kan>> {
        choice::get_gang_mianzi(&self.rule, shoupai, self.model.paishu(), self.n_gang)
    }

    /// リーチを宣言できる打牌の一覧。
    pub fn allow_lizhi(&self, shoupai: &Shoupai) -> Vec<Discard> {
        choice::allow_lizhi(&self.rule, shoupai, self.model.paishu(), self.defen())
    }

    /// 打牌 `discard` でリーチを宣言できるか。`discard` が手牌に合わなければ panic する。
    pub fn allow_lizhi_with(&self, shoupai: &Shoupai, discard: Discard) -> bool {
        choice::allow_lizhi_with(
            &self.rule,
            shoupai,
            discard,
            self.model.paishu(),
            self.defen(),
        )
    }

    /// 和了できるか。ロンは、フリテンでないときだけ。
    pub fn allow_hule(&self, shoupai: &Shoupai, win: Win) -> bool {
        choice::allow_hule(
            &self.rule,
            shoupai,
            win,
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
    use crate::message::testing::{dapai, fulou, gang, kaigang, tile, zimo};
    use crate::shoupai::{DiscardFrom, DiscardKind};

    fn id(n: u8) -> PlayerId {
        PlayerId::new(n).unwrap()
    }

    fn qipai(jushu: u8, own_shoupai: &str) -> Message {
        testing::qipai(Wind::East, jushu, "m1", own_shoupai)
    }

    const OWN: Wind = Wind::East;
    const OTHER: Wind = Wind::South;

    fn kaiju() -> Message {
        Message::Kaiju(Kaiju {
            id: id(1),
            rule: Rule::default(),
            qijia: id(1),
        })
    }

    fn discard(menfeng: Wind, s: &str) -> Message {
        dapai(menfeng, s, DiscardFrom::Hand, DiscardKind::Normal)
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
        assert_eq!(player.menfeng(), Wind::South);
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        assert_eq!(player.n_gang(), NGang::ZERO);
        assert_eq!(player.neng_rong(), NengRong::Yes);
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z1234");
        assert_eq!(player.he().iter().count(), 0);
    }

    #[test]
    fn a_new_deal_resets_the_values_of_the_last_deal() {
        let mut player = player(0, "m123p456s789z1234");
        feed(&mut player, &[discard(Wind::South, "z1")]);
        feed(&mut player, &[fulou(Wind::West, "z111-")]);
        assert_eq!(player.diyizimo(), Diyizimo::No);
        player.on_message(&qipai(1, "m123p456s789z1234"));
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
    }

    #[test]
    fn a_draw_updates_the_shoupai_and_only_a_lingshang_draw_counts_a_kan() {
        let mut player = player(0, "m123p456s789z1234");
        player.on_message(&zimo(OWN, Some("z5")));
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z12345");
        assert_eq!(player.n_gang(), NGang::ZERO);

        let Message::Zimo(drawn) = zimo(OTHER, None) else {
            unreachable!()
        };
        player.on_message(&Message::Gangzimo(drawn));
        assert_eq!(player.n_gang().get(), 1);
    }

    #[test]
    fn a_discard_updates_the_shoupai() {
        let mut player = player(0, "m123p456s789z1234");
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z5")),
                dapai(OWN, "z5", DiscardFrom::Drawn, DiscardKind::Normal),
            ],
        );
        assert_eq!(player.shoupai().to_notation(), "m123p456s789z1234");
    }

    #[test]
    fn the_first_round_of_draws_ends_with_the_own_discard() {
        let mut player = player(3, "m123p456s789z1234");
        let own = player.menfeng();
        assert_eq!(own, Wind::South);
        player.on_message(&discard(Wind::East, "z1"));
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        feed(
            &mut player,
            &[
                zimo(own, Some("z5")),
                dapai(own, "z5", DiscardFrom::Drawn, DiscardKind::Normal),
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
                dapai(OWN, "p0", DiscardFrom::Drawn, DiscardKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn a_discard_releases_the_furiten_when_the_winning_tiles_are_not_in_the_river() {
        let mut player = player(0, "m123p456s789z1122");
        feed(&mut player, &[discard(OTHER, "z1")]);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DiscardFrom::Drawn, DiscardKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn the_furiten_is_released_up_to_the_lizhi_declaration() {
        let mut player = player(0, "m123p456s789z1122");
        feed(&mut player, &[discard(OTHER, "z1")]);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DiscardFrom::Drawn, DiscardKind::Lizhi),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn the_furiten_is_not_released_after_the_lizhi() {
        let mut player = player(0, "m123p456s789z1122*");
        feed(&mut player, &[discard(OTHER, "z1")]);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
        feed(
            &mut player,
            &[
                zimo(OWN, Some("z3")),
                dapai(OWN, "z3", DiscardFrom::Drawn, DiscardKind::Normal),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn missing_a_winning_tile_makes_the_player_furiten() {
        let mut player = player(0, "m123p46s789z11122");
        player.on_message(&discard(OTHER, "p0"));
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn the_furiten_of_a_missed_tile_is_decided_after_the_response() {
        let mut player = player(0, "m123p46s789z11122");
        let during = player.action(&discard(OTHER, "p0"), |player| player.neng_rong());
        assert_eq!(during, NengRong::Yes);
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn the_first_round_of_draws_ends_after_the_response_to_a_fulou() {
        let mut player = player(1, "m123p456s789z1234");
        feed(&mut player, &[discard(OWN, "z3")]);
        let during = player.action(&fulou(Wind::West, "z333="), |player| player.diyizimo());
        assert_eq!(during, Diyizimo::Yes);
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn a_discard_that_is_not_a_winning_tile_is_not_missed() {
        let mut player = player(0, "m123p46s789z11122");
        player.on_message(&discard(OTHER, "p1"));
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn a_fulou_ends_the_first_round_of_draws() {
        let mut player = player(1, "m123p456s789z1234");
        feed(&mut player, &[discard(OWN, "z3")]);
        assert_eq!(player.diyizimo(), Diyizimo::Yes);
        feed(&mut player, &[fulou(Wind::West, "z333=")]);
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn a_kan_ends_the_first_round_of_draws() {
        let mut player = player(1, "m123p456s789z1234");
        player.on_message(&gang(OTHER, "m9999"));
        assert_eq!(player.diyizimo(), Diyizimo::No);
    }

    #[test]
    fn missing_the_added_tile_of_a_kakan_makes_the_player_furiten() {
        let mut player = player(0, "m34p456s788z11222");
        feed(
            &mut player,
            &[
                discard(Wind::North, "m5"),
                fulou(Wind::West, "m555-"),
                discard(Wind::North, "s4"),
                fulou(Wind::West, "s444-"),
                zimo(OWN, Some("s9")),
                discard(OWN, "s8"),
                gang(Wind::West, "s444-4"),
            ],
        );
        assert_eq!(player.neng_rong(), NengRong::Yes);
        player.on_message(&gang(Wind::West, "m555-0"));
        assert_eq!(player.neng_rong(), NengRong::Furiten);
    }

    #[test]
    fn an_ankan_is_not_a_chance_to_win() {
        let mut player = player(0, "m34p456s789z11222");
        player.on_message(&gang(OTHER, "m5555"));
        assert_eq!(player.neng_rong(), NengRong::Yes);
    }

    #[test]
    fn a_new_indicator_is_added_to_the_board() {
        let mut player = player(0, "m123p456s789z1234");
        player.on_message(&kaigang("p1"));
        assert_eq!(player.model().baopai().last(), Some(&tile("p1")));
    }

    #[test]
    fn the_waits_are_empty_unless_the_shoupai_is_ready() {
        assert_eq!(
            player(0, "m123p456s789z1122").hulepai(),
            [tile("z1"), tile("z2")]
        );
        assert_eq!(player(0, "m135p246s789z1234").hulepai(), []);
    }

    fn ron(s: &str) -> Win {
        Win::Rong(Rong {
            tile: tile(s),
            from: Relative::Across,
        })
    }

    #[test]
    fn a_furiten_player_cannot_win_by_ron() {
        let clean = player(0, "m123p46s789z11122");
        assert!(clean.allow_hule(clean.shoupai(), ron("p5")));

        let mut furiten = player(0, "m123p46s789z11122");
        feed(
            &mut furiten,
            &[
                zimo(OWN, Some("p0")),
                dapai(OWN, "p0", DiscardFrom::Drawn, DiscardKind::Normal),
            ],
        );
        assert_eq!(furiten.neng_rong(), NengRong::Furiten);
        assert!(!furiten.allow_hule(furiten.shoupai(), ron("p5")));
    }

    #[test]
    fn nine_kinds_of_terminals_abort_only_in_the_first_round_of_draws() {
        let mut player = player(0, "m19p19s19z1234567");
        player.on_message(&zimo(OWN, Some("m2")));
        assert!(player.allow_pingju(&player.shoupai().clone()));
        feed(
            &mut player,
            &[
                dapai(OWN, "m2", DiscardFrom::Drawn, DiscardKind::Normal),
                zimo(OWN, Some("m3")),
            ],
        );
        assert!(!player.allow_pingju(&player.shoupai().clone()));
    }

    /// 状況役ありの場合(ハイテイ)、真を返すこと
    #[test]
    fn the_last_discard_is_a_yaku_for_ron() {
        let mut player = player(0, "m123p456s789z1122");
        let last = discard(OTHER, "z2");
        let allowed = |player: &Player| {
            let win = player.rong_win(&last).unwrap();
            player.allow_hule(player.shoupai(), win)
        };
        assert!(!allowed(&player));
        for _ in 0..70 {
            player.on_message(&zimo(OTHER, None));
        }
        assert!(allowed(&player));
    }
}
