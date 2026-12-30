//! 卓の情報。席から見える範囲の通知を積み上げて作る。

use crate::hand::{AfterZimo, Discard, DiscardFrom, DiscardKind, Hand, WaitingZimo};
use crate::he::He;
use crate::meld::{Call, Kan, Meld};
use crate::message::{
    Dapai, Fulou, Gang, Hule, Jieju, Kaigang, Kaiju, Message, Pingju, PingjuKind, Qipai, Zimo,
};
use crate::seat::{PlayerId, Players, Seats, Wind};
use crate::seating::{Jushu, Round, Seating};
use crate::shan::TilesLeft;
use crate::tile::Tile;

const HAND_SIZE: u8 = 13;

/// 他席の手牌。副露と、伏せた牌の数と、リーチの有無だけが見える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenHand {
    melds: Vec<Meld>,
    concealed: u8,
    zimo: bool,
    riichi: bool,
}

impl OpenHand {
    fn new() -> OpenHand {
        OpenHand {
            melds: Vec::new(),
            concealed: HAND_SIZE,
            zimo: false,
            riichi: false,
        }
    }

    /// 副露の列。
    pub fn melds(&self) -> &[Meld] {
        &self.melds
    }

    /// 伏せた牌の数。
    pub fn concealed(&self) -> u8 {
        self.concealed
    }

    /// 伏せた牌に、ツモ牌があるか。
    pub fn has_zimo(&self) -> bool {
        self.zimo
    }

    /// リーチをかけているか。
    pub fn is_riichi(&self) -> bool {
        self.riichi
    }

    fn conceal_less(&mut self, n: u8) {
        self.concealed = self.concealed.checked_sub(n).expect("手の内の牌が足りない");
    }

    fn zimo(&mut self) {
        self.concealed += 1;
        self.zimo = true;
    }

    fn dapai(&mut self, kind: DiscardKind) {
        self.conceal_less(1);
        self.zimo = false;
        self.riichi |= kind == DiscardKind::Riichi;
    }

    fn fulou(&mut self, call: Call) {
        self.conceal_less(match call {
            Call::Chi(_) | Call::Pon(_) => 2,
            Call::Daiminkan(_) => 3,
        });
        self.melds.push(call.into());
        self.zimo = false;
    }

    fn gang(&mut self, kan: Kan) {
        self.zimo = false;
        match kan {
            Kan::Ankan(_) => {
                self.conceal_less(4);
                self.melds.push(kan.into());
            }
            Kan::Kakan(kakan) => {
                self.conceal_less(1);
                let index = self
                    .melds
                    .iter()
                    .position(|m| *m == Meld::Pon(kakan.pon()))
                    .expect("元のポンがない");
                self.melds[index] = kan.into();
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Deal {
    round: Round,
    seating: Seating,
    shoupai: Hand,
    open: Seats<OpenHand>,
    he: Seats<He>,
    paishu: TilesLeft,
    baopai: Vec<Tile>,
    fubaopai: Option<Vec<Tile>>,
    revealed: Seats<Option<Hand>>,
    lunban: Option<Wind>,
    lizhi: Option<Wind>,
    he_len_at_lizhi: Seats<Option<Seats<usize>>>,
    fenpei: Option<Seats<i32>>,
    lianzhuang: bool,
    changbang: u16,
    lizhibang: u16,
}

/// 卓の情報。ある席が受け取った通知から、その席に見える範囲の卓の状態を作る。
#[derive(Debug, Clone)]
pub struct Board {
    id: PlayerId,
    qijia: PlayerId,
    defen: Players<i32>,
    deal: Option<Deal>,
}

impl Board {
    /// 対局の開始から卓の情報を作る。配牌の前は、持ち点だけを持つ。
    pub fn new(kaiju: &Kaiju) -> Board {
        let starting = kaiju.rule.starting_points.to_i32();
        Board {
            id: kaiju.id,
            qijia: kaiju.qijia,
            defen: Players::from([starting; 4]),
            deal: None,
        }
    }

    fn deal(&self) -> &Deal {
        self.deal.as_ref().expect("配牌の前")
    }

    fn deal_mut(&mut self) -> &mut Deal {
        self.deal.as_mut().expect("配牌の前")
    }

    /// この卓を持つ席。
    pub fn id(&self) -> PlayerId {
        self.id
    }

    /// 配牌が済んでいるか。
    pub fn is_dealt(&self) -> bool {
        self.deal.is_some()
    }

    /// 席 `id` のその局の門風。配牌の前は局数を0として数える。
    pub fn menfeng(&self, id: PlayerId) -> Wind {
        self.seating().menfeng(id)
    }

    fn seating(&self) -> Seating {
        match &self.deal {
            Some(deal) => deal.seating,
            None => Seating::new(self.qijia, Jushu::ALL[0]),
        }
    }

    /// 自席の門風。
    fn own(&self) -> Wind {
        self.menfeng(self.id)
    }

    /// 自席の手牌。配牌の前は panic する。
    pub fn shoupai(&self) -> &Hand {
        &self.deal().shoupai
    }

    /// 門風 `menfeng` の席の手牌の見え方。自席も含む。配牌の前は panic する。
    pub fn open_hand(&self, menfeng: Wind) -> &OpenHand {
        &self.deal().open[menfeng]
    }

    /// 和了・流局で倒された手牌。倒されていなければ `None`。配牌の前は panic する。
    pub fn revealed(&self, menfeng: Wind) -> Option<&Hand> {
        self.deal().revealed[menfeng].as_ref()
    }

    /// 門風 `menfeng` の席の河。配牌の前は panic する。
    pub fn he(&self, menfeng: Wind) -> &He {
        &self.deal().he[menfeng]
    }

    /// 席 `menfeng` がリーチした時点の、各席の河の枚数。宣言牌を含む。リーチしていなければ `None`。配牌の前は panic する。
    pub fn he_len_at_lizhi(&self, menfeng: Wind) -> Option<&Seats<usize>> {
        self.deal().he_len_at_lizhi[menfeng].as_ref()
    }

    /// 山の残り枚数。配牌の前は panic する。
    pub fn paishu(&self) -> TilesLeft {
        self.deal().paishu
    }

    /// ドラ表示牌。配牌の前は panic する。
    pub fn baopai(&self) -> &[Tile] {
        &self.deal().baopai
    }

    /// 裏ドラ表示牌。和了で見えたときだけ `Some`。配牌の前は panic する。
    pub fn fubaopai(&self) -> Option<&[Tile]> {
        self.deal().fubaopai.as_deref()
    }

    /// 持ち点。
    pub fn defen(&self) -> &Players<i32> {
        &self.defen
    }

    /// 局。配牌の前は panic する。
    pub fn round(&self) -> &Round {
        &self.deal().round
    }

    /// 手番の席。配牌の前、対局の終了後、最初のツモの前は `None`。
    pub fn lunban(&self) -> Option<Wind> {
        self.deal.as_ref().and_then(|deal| deal.lunban)
    }

    /// 通知を反映する。
    pub fn apply(&mut self, message: &Message) {
        match message {
            Message::Kaiju(kaiju) => *self = Board::new(kaiju),
            Message::Qipai(qipai) => self.qipai(qipai),
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => self.zimo(zimo),
            Message::Dapai(dapai) => self.dapai(dapai),
            Message::Fulou(fulou) => self.fulou(fulou),
            Message::Gang(gang) => self.gang(gang),
            Message::Kaigang(kaigang) => self.kaigang(kaigang),
            Message::Hule(hule) => self.hule(hule),
            Message::Pingju(pingju) => self.pingju(pingju),
            Message::Jieju(jieju) => self.jieju(jieju),
        }
    }

    fn qipai(&mut self, qipai: &Qipai) {
        let seating = Seating::new(self.qijia, qipai.round.jushu);
        for wind in Wind::ALL {
            self.defen[seating.player_id(wind)] = qipai.defen[wind];
        }
        self.deal = Some(Deal {
            round: qipai.round,
            seating,
            shoupai: qipai.shoupai.clone().into(),
            open: Seats::from_fn(OpenHand::new),
            he: Seats::from_fn(He::new),
            paishu: TilesLeft::AFTER_DEAL,
            baopai: vec![qipai.baopai],
            fubaopai: None,
            revealed: Seats::from([None, None, None, None]),
            lunban: None,
            lizhi: None,
            he_len_at_lizhi: Seats::from_fn(|| None),
            fenpei: None,
            lianzhuang: false,
            changbang: qipai.round.deposits.honba,
            lizhibang: qipai.round.deposits.riichi_sticks,
        });
    }

    fn lizhi(&mut self) {
        let deal = self.deal_mut();
        if let Some(wind) = deal.lizhi.take() {
            deal.round.deposits.riichi_sticks += 1;
            let id = deal.seating.player_id(wind);
            self.defen[id] -= 1000;
        }
    }

    fn zimo(&mut self, zimo: &Zimo) {
        self.lizhi();
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(zimo.menfeng);
        deal.paishu = deal.paishu.decrement();
        deal.open[zimo.menfeng].zimo();
        assert_eq!(
            zimo.tile.is_some(),
            zimo.menfeng == own,
            "自席のツモ牌だけが見える"
        );
        if let Some(tile) = zimo.tile {
            deal.shoupai = Board::zimo_shoupai(deal.shoupai.clone(), tile);
        }
    }

    fn dapai(&mut self, dapai: &Dapai) {
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(dapai.menfeng);
        deal.open[dapai.menfeng].dapai(dapai.kind);
        if dapai.menfeng == own {
            deal.shoupai = Board::dapai_shoupai(deal.shoupai.clone(), dapai.discard, dapai.kind);
        }
        deal.he[dapai.menfeng].dapai(dapai.discard, dapai.kind);
        if dapai.kind == DiscardKind::Riichi {
            let mut lengths = Seats::from_fn(|| 0);
            for wind in Wind::ALL {
                lengths[wind] = deal.he[wind].iter().len();
            }
            deal.he_len_at_lizhi[dapai.menfeng] = Some(lengths);
        }
        deal.lizhi = (dapai.kind == DiscardKind::Riichi).then_some(dapai.menfeng);
    }

    fn fulou(&mut self, fulou: &Fulou) {
        self.lizhi();
        let own = self.own();
        let deal = self.deal_mut();
        let from = deal.lunban.expect("打牌した席がある");
        deal.he[from].fulou(fulou.meld);
        deal.lunban = Some(fulou.menfeng);
        deal.open[fulou.menfeng].fulou(fulou.meld);
        if fulou.menfeng == own {
            deal.shoupai = Board::fulou_shoupai(deal.shoupai.clone(), fulou.meld);
        }
    }

    fn gang(&mut self, gang: &Gang) {
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(gang.menfeng);
        deal.open[gang.menfeng].gang(gang.meld);
        if gang.menfeng == own {
            deal.shoupai = Board::gang_shoupai(deal.shoupai.clone(), gang.meld);
        }
    }

    fn kaigang(&mut self, kaigang: &Kaigang) {
        self.deal_mut().baopai.push(kaigang.baopai);
    }

    fn reveal(&mut self, menfeng: Wind, hand: Hand) {
        self.deal_mut().revealed[menfeng] = Some(hand);
    }

    /// 和了した牌を河から取り出した手牌にする。
    fn without_winning_tile(hand: AfterZimo) -> WaitingZimo {
        let tile = hand.zimo();
        hand.dapai(
            Discard {
                tile,
                from: DiscardFrom::Drawn,
            },
            DiscardKind::Normal,
        )
    }

    fn zimo_shoupai(hand: Hand, tile: Tile) -> Hand {
        let Hand::WaitingZimo(hand) = hand else {
            panic!("ツモ牌か副露直後の牌がある");
        };
        hand.zimo(tile).into()
    }

    fn dapai_shoupai(hand: Hand, discard: Discard, kind: DiscardKind) -> Hand {
        match hand {
            Hand::AfterZimo(hand) => hand.dapai(discard, kind).into(),
            Hand::AfterFulou(hand) => hand.dapai(discard, kind).into(),
            Hand::WaitingZimo(_) => panic!("ツモ牌か副露直後の牌がない"),
        }
    }

    fn fulou_shoupai(hand: Hand, call: Call) -> Hand {
        let Hand::WaitingZimo(hand) = hand else {
            panic!("ツモ牌か副露直後の牌がある");
        };
        hand.fulou(call)
    }

    fn gang_shoupai(hand: Hand, kan: Kan) -> Hand {
        let Hand::AfterZimo(hand) = hand else {
            panic!("ツモ牌がない、または副露の直後");
        };
        hand.gang(kan).into()
    }

    fn hule(&mut self, hule: &Hule) {
        let hand = if hule.baojia.is_some() {
            Board::without_winning_tile(hule.shoupai.clone()).into()
        } else {
            hule.shoupai.clone().into()
        };
        self.reveal(hule.menfeng, hand);
        let previous = self.deal_mut().fenpei.take();
        if let Some(fenpei) = previous {
            let deal = self.deal_mut();
            deal.round.deposits.honba = 0;
            deal.round.deposits.riichi_sticks = 0;
            self.pay(&fenpei);
        }
        let deal = self.deal_mut();
        deal.fubaopai = hule.fubaopai.clone();
        deal.fenpei = Some(hule.result.fenpei);
        deal.lizhibang = 0;
        if hule.menfeng == Wind::East {
            deal.lianzhuang = true;
        }
    }

    fn pingju(&mut self, pingju: &Pingju) {
        if pingju.kind != PingjuKind::TripleRon {
            self.lizhi();
        }
        for wind in Wind::ALL {
            if let Some(hand) = &pingju.shoupai[wind] {
                self.reveal(wind, hand.clone());
            }
        }
        let deal = self.deal_mut();
        deal.fenpei = Some(pingju.fenpei);
        deal.lizhibang = deal.round.deposits.riichi_sticks;
        deal.lianzhuang = true;
    }

    fn pay(&mut self, fenpei: &Seats<i32>) {
        let seating = self.deal().seating;
        for wind in Wind::ALL {
            self.defen[seating.player_id(wind)] += fenpei[wind];
        }
    }

    /// 和了・流局の点数の移動と、本場・供託の更新を反映する。和了・流局がなければ何もしない。配牌の前は panic する。
    pub fn last(&mut self) {
        let Some(fenpei) = self.deal_mut().fenpei.take() else {
            return;
        };
        let deal = self.deal_mut();
        deal.round.deposits.honba = if deal.lianzhuang {
            deal.changbang + 1
        } else {
            0
        };
        deal.round.deposits.riichi_sticks = deal.lizhibang;
        self.pay(&fenpei);
    }

    fn jieju(&mut self, jieju: &Jieju) {
        self.defen = jieju.defen;
        if let Some(deal) = &mut self.deal {
            deal.lunban = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::testing::{after_zimo, waiting_zimo};
    use crate::hule::{Deposits, HuleResult, HuleValue};
    use crate::message::Placing;
    use crate::rule::{RankPoint, Rule};
    use crate::yaku::{Han, Value, Yaku};
    use crate::{Fu, Meld};

    fn id(n: u8) -> PlayerId {
        PlayerId::new(n).unwrap()
    }

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn call(s: &str) -> Call {
        match Meld::parse(s).unwrap() {
            Meld::Chi(m) => Call::Chi(m),
            Meld::Pon(m) => Call::Pon(m),
            Meld::Daiminkan(m) => Call::Daiminkan(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn kan(s: &str) -> Kan {
        match Meld::parse(s).unwrap() {
            Meld::Kakan(m) => Kan::Kakan(m),
            Meld::Ankan(m) => Kan::Ankan(m),
            m => panic!("カンではない: {m}"),
        }
    }

    fn discard(s: &str, from: DiscardFrom) -> Discard {
        Discard {
            tile: tile(s),
            from,
        }
    }

    #[test]
    fn board_knows_its_seat_and_whether_it_is_dealt() {
        let board = Board::new(&kaiju());
        assert_eq!(board.id(), id(3));
        assert!(!board.is_dealt());
    }

    #[test]
    fn open_hand_holds_a_drawn_tile_until_it_is_discarded() {
        let mut hand = OpenHand::new();
        hand.zimo();
        assert!(hand.has_zimo());
        hand.dapai(DiscardKind::Normal);
        assert!(!hand.has_zimo());
    }

    fn kaiju() -> Kaiju {
        Kaiju {
            id: id(3),
            rule: Rule::default(),
            qijia: id(1),
        }
    }

    const OWN: Wind = Wind::East;
    const OWN_HAND: &str = "m111p456s789z1122";

    fn round() -> Round {
        Round {
            zhuangfeng: Wind::South,
            jushu: Jushu::new(2).unwrap(),
            deposits: Deposits {
                honba: 3,
                riichi_sticks: 4,
            },
        }
    }

    fn qipai(own_hand: &str) -> Qipai {
        Qipai {
            round: round(),
            defen: Seats::from([10000, 20000, 30000, 36000]),
            baopai: tile("m1"),
            shoupai: waiting_zimo(own_hand),
        }
    }

    fn init_board() -> Board {
        let mut board = Board::new(&kaiju());
        board.apply(&Message::Qipai(qipai(OWN_HAND)));
        board
    }

    fn zimo(board: &mut Board, menfeng: Wind, t: &str) {
        let tile = (menfeng == OWN).then(|| tile(t));
        board.apply(&Message::Zimo(Zimo { menfeng, tile }));
    }

    fn dapai(board: &mut Board, menfeng: Wind, t: &str, from: DiscardFrom, kind: DiscardKind) {
        board.apply(&Message::Dapai(Dapai {
            menfeng,
            discard: discard(t, from),
            kind,
        }));
    }

    fn fulou(board: &mut Board, menfeng: Wind, m: &str) {
        board.apply(&Message::Fulou(Fulou {
            menfeng,
            meld: call(m),
        }));
    }

    fn gang(board: &mut Board, menfeng: Wind, m: &str) {
        board.apply(&Message::Gang(Gang {
            menfeng,
            meld: kan(m),
        }));
    }

    fn result(fenpei: [i32; 4]) -> HuleResult {
        HuleResult {
            yaku: vec![(Yaku::Duanyaojiu, Value::Han(Han::new(1).unwrap()))],
            value: HuleValue::Han {
                han: Han::new(2).unwrap(),
                fu: Fu::new(30).unwrap(),
            },
            score: 2000,
            fenpei: Seats::from(fenpei),
            hudi: None,
        }
    }

    fn hule(menfeng: Wind, shoupai: &str, baojia: Option<Wind>, fenpei: [i32; 4]) -> Message {
        Message::Hule(Hule {
            menfeng,
            shoupai: after_zimo(shoupai),
            baojia,
            fubaopai: None,
            result: result(fenpei),
        })
    }

    fn pingju(kind: PingjuKind, shoupai: [Option<&str>; 4], fenpei: [i32; 4]) -> Message {
        Message::Pingju(Pingju {
            kind,
            shoupai: Seats::from(shoupai.map(|s| s.map(hand))),
            fenpei: Seats::from(fenpei),
        })
    }

    fn defen(board: &Board) -> [i32; 4] {
        PlayerId::ALL.map(|i| board.defen()[i])
    }

    fn deposits(board: &Board) -> Deposits {
        board.round().deposits
    }

    /// constructor(kaiju)
    #[test]
    fn new_board_holds_starting_points_and_no_deal() {
        let board = Board::new(&kaiju());
        assert_eq!(defen(&board), [25000; 4]);
        assert_eq!(board.lunban(), None);
        assert!(std::panic::catch_unwind(|| Board::new(&kaiju()).shoupai().to_notation()).is_err());
    }

    /// qipai(qipai)
    #[test]
    fn qipai_sets_round_defen_hand_and_baopai() {
        let board = init_board();
        assert_eq!(board.round().zhuangfeng, Wind::South);
        assert_eq!(board.round().jushu.get(), 2);
        assert_eq!(deposits(&board).honba, 3);
        assert_eq!(deposits(&board).riichi_sticks, 4);
        assert_eq!(board.baopai(), [tile("m1")]);
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(board.shoupai(), &hand(OWN_HAND));
        assert_eq!(board.paishu().get(), 70);
        assert_eq!(board.lunban(), None);
        for wind in Wind::ALL {
            assert_eq!(board.he(wind).iter().count(), 0);
            assert_eq!(board.open_hand(wind).concealed(), 13);
            assert!(board.open_hand(wind).melds().is_empty());
        }
    }

    #[test]
    fn qipai_resets_the_previous_deal() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&Message::Qipai(qipai(OWN_HAND)));
        assert_eq!(board.he(OWN).iter().count(), 0);
        assert_eq!(board.lunban(), None);
        assert_eq!(board.paishu().get(), 70);
    }

    /// zimo(zimo)
    #[test]
    fn zimo_moves_turn_and_draws() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        assert_eq!(board.lunban(), Some(OWN));
        assert_eq!(board.paishu().get(), 69);
        assert_eq!(board.shoupai().to_notation(), "m111p456s789z1122m1");
        assert_eq!(board.open_hand(OWN).concealed(), 14);
    }

    #[test]
    fn zimo_of_another_seat_adds_a_concealed_tile() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        assert_eq!(board.lunban(), Some(Wind::South));
        assert_eq!(board.open_hand(Wind::South).concealed(), 14);
        assert_eq!(board.shoupai(), &hand(OWN_HAND));
    }

    #[test]
    fn gangzimo_draws_like_zimo() {
        let mut board = init_board();
        board.apply(&Message::Gangzimo(Zimo {
            menfeng: OWN,
            tile: Some(tile("m1")),
        }));
        assert_eq!(board.paishu().get(), 69);
        assert_eq!(board.open_hand(OWN).concealed(), 14);
    }

    #[test]
    fn zimo_after_riichi_declaration_establishes_riichi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Riichi,
        );
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        zimo(&mut board, Wind::South, "");
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(deposits(&board).riichi_sticks, 5);
    }

    /// dapai(dapai)
    #[test]
    fn dapai_leaves_hand_and_goes_to_river() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        assert_eq!(board.shoupai(), &hand(OWN_HAND));
        let he: Vec<_> = board.he(OWN).iter().collect();
        assert_eq!(he.len(), 1);
        assert_eq!(he[0].discard, discard("m1", DiscardFrom::Drawn));
        assert_eq!(board.open_hand(OWN).concealed(), 13);
    }

    #[test]
    fn riichi_records_the_river_lengths_at_the_declaration() {
        let mut board = init_board();
        let south = Wind::South;
        zimo(&mut board, south, "");
        dapai(
            &mut board,
            south,
            "p1",
            DiscardFrom::Hand,
            DiscardKind::Normal,
        );
        assert!(board.he_len_at_lizhi(south).is_none());

        zimo(&mut board, Wind::West, "");
        dapai(
            &mut board,
            Wind::West,
            "p2",
            DiscardFrom::Hand,
            DiscardKind::Riichi,
        );
        zimo(&mut board, Wind::North, "");
        dapai(
            &mut board,
            Wind::North,
            "p3",
            DiscardFrom::Hand,
            DiscardKind::Normal,
        );

        let lengths = board.he_len_at_lizhi(Wind::West).unwrap();
        assert_eq!(Wind::ALL.map(|wind| lengths[wind]), [0, 1, 1, 0]);

        board.apply(&Message::Qipai(qipai(OWN_HAND)));
        assert!(board.he_len_at_lizhi(Wind::West).is_none());
    }

    #[test]
    fn dapai_of_another_seat_goes_to_river_and_shows_riichi() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Riichi,
        );
        assert_eq!(board.he(Wind::South).iter().count(), 1);
        assert!(board.open_hand(Wind::South).is_riichi());
        assert_eq!(board.shoupai(), &hand(OWN_HAND));
    }

    /// fulou(fulou)
    #[test]
    fn fulou_takes_the_discard_and_moves_turn() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        fulou(&mut board, Wind::West, "m111=");
        let he: Vec<_> = board.he(OWN).iter().collect();
        assert_eq!(he[0].called_from, Some(crate::Relative::Across));
        assert_eq!(board.lunban(), Some(Wind::West));
        assert_eq!(
            board.open_hand(Wind::West).melds(),
            [Meld::parse("m111=").unwrap()]
        );
        assert_eq!(board.open_hand(Wind::West).concealed(), 11);
    }

    #[test]
    fn own_fulou_updates_the_hand() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        fulou(&mut board, OWN, "m111-");
        assert_eq!(board.shoupai().to_notation(), "m1p456s789z1122,m111-,");
    }

    #[test]
    fn fulou_after_riichi_declaration_establishes_riichi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Riichi,
        );
        fulou(&mut board, Wind::West, "m111=");
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(deposits(&board).riichi_sticks, 5);
    }

    /// gang(gang)
    #[test]
    fn gang_adds_a_meld() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        gang(&mut board, OWN, "m1111");
        assert_eq!(board.shoupai().to_notation(), "p456s789z1122,m1111");
        assert_eq!(
            board.open_hand(OWN).melds(),
            [Meld::parse("m1111").unwrap()]
        );
        assert_eq!(board.open_hand(OWN).concealed(), 10);
    }

    #[test]
    fn kakan_replaces_the_pon_in_an_open_hand() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        fulou(&mut board, Wind::West, "p444-");
        dapai(
            &mut board,
            Wind::West,
            "s1",
            DiscardFrom::Hand,
            DiscardKind::Normal,
        );
        zimo(&mut board, Wind::West, "");
        gang(&mut board, Wind::West, "p444-4");
        assert_eq!(
            board.open_hand(Wind::West).melds(),
            [Meld::parse("p444-4").unwrap()]
        );
        assert_eq!(board.open_hand(Wind::West).concealed(), 10);
    }

    /// kaigang(kaigang)
    #[test]
    fn kaigang_adds_a_baopai() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        gang(&mut board, OWN, "m1111");
        board.apply(&Message::Kaigang(Kaigang { baopai: tile("s9") }));
        assert_eq!(board.baopai(), [tile("m1"), tile("s9")]);
    }

    /// hule(hule)
    #[test]
    fn hule_reveals_the_winning_hand_and_fubaopai() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        board.apply(&Message::Hule(Hule {
            menfeng: OWN,
            shoupai: after_zimo("m123p456s789z1122z2*"),
            baojia: None,
            fubaopai: Some(vec![tile("s9")]),
            result: result([0; 4]),
        }));
        assert_eq!(board.revealed(OWN), Some(&hand("m123p456s789z1122z2*")));
        assert_eq!(board.fubaopai(), Some([tile("s9")].as_slice()));
    }

    #[test]
    fn hule_by_ron_reveals_the_hand_without_the_winning_tile() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::West,
            "m444678p44s33p4,s505=",
            Some(Wind::South),
            [0, -2900, 6900, 0],
        ));
        assert_eq!(
            board.revealed(Wind::West),
            Some(&hand("m444678p44s33,s505="))
        );
    }

    #[test]
    fn double_ron_applies_the_first_payments_and_clears_deposits() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::West,
            "m444678p44s33p4,s505=",
            Some(Wind::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Wind::East,
            "p06s12344p4,z777-,p333+",
            Some(Wind::South),
            [0, -2900, 2900, 0],
        ));
        assert_eq!(deposits(&board), Deposits::default());
        assert_eq!(defen(&board), [17100, 36900, 36000, 10000]);
    }

    /// pingju(pingju)
    #[test]
    fn pingju_reveals_the_hands() {
        let mut board = init_board();
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, Some("m123p456s789z1122"), None, None],
            [0; 4],
        ));
        assert_eq!(
            board.revealed(Wind::South),
            Some(&hand("m123p456s789z1122"))
        );
        assert_eq!(board.revealed(Wind::East), None);
    }

    #[test]
    fn pingju_after_riichi_declaration_establishes_riichi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Riichi,
        );
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, None, None, None],
            [0; 4],
        ));
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(deposits(&board).riichi_sticks, 5);
    }

    #[test]
    fn triple_ron_does_not_establish_riichi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(
            &mut board,
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Riichi,
        );
        board.apply(&pingju(
            PingjuKind::TripleRon,
            [None, None, None, None],
            [0; 4],
        ));
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(deposits(&board).riichi_sticks, 4);
    }

    /// last()
    #[test]
    fn last_applies_payments_of_a_tsumo() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        board.apply(&hule(
            Wind::South,
            "p06s12344p4,z777-,p333+",
            None,
            [-1300, 6900, -800, -800],
        ));
        board.last();
        assert_eq!(defen(&board), [26900, 29200, 35200, 8700]);
    }

    #[test]
    fn last_resets_honba_after_a_non_dealer_win() {
        let mut board = init_board();
        zimo(&mut board, Wind::West, "");
        dapai(
            &mut board,
            Wind::West,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::South,
            "p06s12344p4,z777-,p333+",
            Some(Wind::West),
            [0, 6900, -2900, 0],
        ));
        board.last();
        assert_eq!(deposits(&board), Deposits::default());
    }

    #[test]
    fn last_adds_honba_after_a_dealer_win() {
        let mut board = init_board();
        zimo(&mut board, Wind::West, "");
        dapai(
            &mut board,
            Wind::West,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::East,
            "p06s12344p4,z777-,p333+",
            Some(Wind::West),
            [7200, 0, -3200, 0],
        ));
        board.last();
        assert_eq!(deposits(&board).honba, 4);
        assert_eq!(deposits(&board).riichi_sticks, 0);
    }

    #[test]
    fn last_after_double_ron_without_dealer() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::West,
            "m444678p44s33p4,s505=",
            Some(Wind::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Wind::North,
            "p06s12344p4,z777-,p333+",
            Some(Wind::South),
            [0, -2000, 0, 2000],
        ));
        board.last();
        assert_eq!(defen(&board), [15100, 36900, 38000, 10000]);
        assert_eq!(deposits(&board), Deposits::default());
    }

    #[test]
    fn last_after_double_ron_with_dealer() {
        let mut board = init_board();
        zimo(&mut board, Wind::South, "");
        dapai(
            &mut board,
            Wind::South,
            "p4",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        );
        board.apply(&hule(
            Wind::West,
            "m444678p44s33p4,s505=",
            Some(Wind::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Wind::East,
            "p06s12344p4,z777-,p333+",
            Some(Wind::South),
            [2900, -2900, 0, 0],
        ));
        board.last();
        assert_eq!(defen(&board), [14200, 36900, 36000, 12900]);
        assert_eq!(deposits(&board).honba, 4);
        assert_eq!(deposits(&board).riichi_sticks, 0);
    }

    #[test]
    fn last_applies_payments_of_a_draw() {
        let mut board = init_board();
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, None, None, None],
            [1500, 1500, -1500, -1500],
        ));
        board.last();
        assert_eq!(defen(&board), [21500, 28500, 34500, 11500]);
        assert_eq!(deposits(&board).honba, 4);
        assert_eq!(deposits(&board).riichi_sticks, 4);
    }

    #[test]
    fn last_does_nothing_without_a_win_or_draw() {
        let mut board = init_board();
        board.last();
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(deposits(&board), round().deposits);
    }

    #[test]
    fn last_applies_payments_only_once() {
        let mut board = init_board();
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, None, None, None],
            [1500, 1500, -1500, -1500],
        ));
        board.last();
        board.last();
        assert_eq!(defen(&board), [21500, 28500, 34500, 11500]);
    }

    /// jieju(paipu)
    #[test]
    fn jieju_sets_final_defen_and_clears_turn() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        board.apply(&Message::Jieju(Jieju {
            defen: Players::from([17100, 36900, 36000, 10000]),
            rank: Players::from([3, 1, 2, 4].map(|n| Placing::new(n).unwrap())),
            point: Players::from([-13, 17, 6, -20].map(RankPoint::Whole)),
        }));
        assert_eq!(defen(&board), [17100, 36900, 36000, 10000]);
        assert_eq!(board.lunban(), None);
    }

    /// menfeng(id)
    #[test]
    fn menfeng_follows_qijia_and_jushu() {
        let board = init_board();
        assert_eq!(board.menfeng(id(3)), Wind::East);
        assert_eq!(board.menfeng(id(0)), Wind::South);
    }
}
