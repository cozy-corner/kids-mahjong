//! 卓の情報。席から見える範囲の通知を積み上げて作る。

use crate::fulou::{Fulou, FulouMianzi, Gang};
use crate::he::He;
use crate::message::{
    Dapai as DapaiMessage, Fulou as FulouMessage, Gang as GangMessage, Hule, Jieju, Kaigang, Kaiju,
    Message, Pingju, PingjuKind, Qipai, Zimo,
};
use crate::pai::Pai;
use crate::seat::{Feng, PlayerId, Players, Seats};
use crate::seating::{Jushu, Round, Seating};
use crate::shan::Paishu;
use crate::shoupai::{
    AfterZimo, DapaiKind, Shoupai, WaitingZimo, dapai_shoupai, fulou_shoupai, gang_shoupai,
};

const SHOUPAI_SIZE: u8 = 13;

/// 他席の手牌。副露と、伏せた牌の数と、リーチの有無だけが見える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenShoupai {
    fulou: Vec<Fulou>,
    bingpai: u8,
    zimo: bool,
    lizhi: bool,
}

impl OpenShoupai {
    fn new() -> OpenShoupai {
        OpenShoupai {
            fulou: Vec::new(),
            bingpai: SHOUPAI_SIZE,
            zimo: false,
            lizhi: false,
        }
    }

    /// 副露の列。
    pub fn fulou_list(&self) -> &[Fulou] {
        &self.fulou
    }

    /// 伏せた牌の数。
    pub fn bingpai(&self) -> u8 {
        self.bingpai
    }

    /// 伏せた牌に、ツモ牌があるか。
    pub fn has_zimo(&self) -> bool {
        self.zimo
    }

    /// リーチをかけているか。
    pub fn is_lizhi(&self) -> bool {
        self.lizhi
    }

    fn decrease_bingpai(&mut self, n: u8) {
        self.bingpai = self.bingpai.checked_sub(n).expect("手の内の牌が足りない");
    }

    fn zimo(&mut self) {
        self.bingpai += 1;
        self.zimo = true;
    }

    fn dapai(&mut self, kind: DapaiKind) {
        self.decrease_bingpai(1);
        self.zimo = false;
        self.lizhi |= kind == DapaiKind::Lizhi;
    }

    fn fulou(&mut self, fulou: FulouMianzi) {
        self.decrease_bingpai(match fulou {
            FulouMianzi::Chi(_) | FulouMianzi::Peng(_) => 2,
            FulouMianzi::Daminggang(_) => 3,
        });
        self.fulou.push(fulou.into());
        self.zimo = false;
    }

    fn gang(&mut self, gang: Gang) {
        self.zimo = false;
        match gang {
            Gang::Angang(_) => {
                self.decrease_bingpai(4);
                self.fulou.push(gang.into());
            }
            Gang::Jiagang(jiagang) => {
                self.decrease_bingpai(1);
                let index = self
                    .fulou
                    .iter()
                    .position(|m| *m == Fulou::Peng(jiagang.peng()))
                    .expect("元のポンがない");
                self.fulou[index] = gang.into();
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Deal {
    round: Round,
    seating: Seating,
    shoupai: Shoupai,
    open_shoupai: Seats<OpenShoupai>,
    he: Seats<He>,
    paishu: Paishu,
    baopai: Vec<Pai>,
    fubaopai: Option<Vec<Pai>>,
    revealed: Seats<Option<Shoupai>>,
    lunban: Option<Feng>,
    lizhi: Option<Feng>,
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
        let starting = kaiju.rule.starting_defen.to_i32();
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
    pub fn menfeng(&self, id: PlayerId) -> Feng {
        self.seating().menfeng(id)
    }

    fn seating(&self) -> Seating {
        match &self.deal {
            Some(deal) => deal.seating,
            None => Seating::new(self.qijia, Jushu::ALL[0]),
        }
    }

    /// 自席の門風。
    fn own(&self) -> Feng {
        self.menfeng(self.id)
    }

    /// 自席の手牌。配牌の前は panic する。
    pub fn shoupai(&self) -> &Shoupai {
        &self.deal().shoupai
    }

    /// 門風 `menfeng` の席の手牌の見え方。自席も含む。配牌の前は panic する。
    pub fn open_shoupai(&self, menfeng: Feng) -> &OpenShoupai {
        &self.deal().open_shoupai[menfeng]
    }

    /// 和了・流局で倒された手牌。倒されていなければ `None`。配牌の前は panic する。
    pub fn revealed(&self, menfeng: Feng) -> Option<&Shoupai> {
        self.deal().revealed[menfeng].as_ref()
    }

    /// 門風 `menfeng` の席の河。配牌の前は panic する。
    pub fn he(&self, menfeng: Feng) -> &He {
        &self.deal().he[menfeng]
    }

    /// 席 `menfeng` がリーチした時点の、各席の河の枚数。宣言牌を含む。リーチしていなければ `None`。配牌の前は panic する。
    pub fn he_len_at_lizhi(&self, menfeng: Feng) -> Option<&Seats<usize>> {
        self.deal().he_len_at_lizhi[menfeng].as_ref()
    }

    /// 山の残り枚数。配牌の前は panic する。
    pub fn paishu(&self) -> Paishu {
        self.deal().paishu
    }

    /// ドラ表示牌。配牌の前は panic する。
    pub fn baopai(&self) -> &[Pai] {
        &self.deal().baopai
    }

    /// 裏ドラ表示牌。和了で見えたときだけ `Some`。配牌の前は panic する。
    pub fn fubaopai(&self) -> Option<&[Pai]> {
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
    pub fn lunban(&self) -> Option<Feng> {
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
        for feng in Feng::ALL {
            self.defen[seating.player_id(feng)] = qipai.defen[feng];
        }
        self.deal = Some(Deal {
            round: qipai.round,
            seating,
            shoupai: qipai.shoupai.clone().into(),
            open_shoupai: Seats::from_fn(OpenShoupai::new),
            he: Seats::from_fn(He::new),
            paishu: Paishu::AFTER_DEAL,
            baopai: vec![qipai.baopai],
            fubaopai: None,
            revealed: Seats::from([None, None, None, None]),
            lunban: None,
            lizhi: None,
            he_len_at_lizhi: Seats::from_fn(|| None),
            fenpei: None,
            lianzhuang: false,
            changbang: qipai.round.jicun.changbang,
            lizhibang: qipai.round.jicun.lizhibang,
        });
    }

    fn lizhi(&mut self) {
        let deal = self.deal_mut();
        if let Some(feng) = deal.lizhi.take() {
            deal.round.jicun.lizhibang += 1;
            let id = deal.seating.player_id(feng);
            self.defen[id] -= 1000;
        }
    }

    fn zimo(&mut self, zimo: &Zimo) {
        self.lizhi();
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(zimo.menfeng);
        deal.paishu = deal.paishu.decrement();
        deal.open_shoupai[zimo.menfeng].zimo();
        assert_eq!(
            zimo.pai.is_some(),
            zimo.menfeng == own,
            "自席のツモ牌だけが見える"
        );
        if let Some(pai) = zimo.pai {
            deal.shoupai = Board::zimo_shoupai(deal.shoupai.clone(), pai);
        }
    }

    fn dapai(&mut self, dapai: &DapaiMessage) {
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(dapai.menfeng);
        deal.open_shoupai[dapai.menfeng].dapai(dapai.kind);
        if dapai.menfeng == own {
            deal.shoupai = dapai_shoupai(deal.shoupai.clone(), dapai.dapai, dapai.kind).into();
        }
        deal.he[dapai.menfeng].dapai(dapai.dapai, dapai.kind);
        if dapai.kind == DapaiKind::Lizhi {
            let mut lengths = Seats::from_fn(|| 0);
            for feng in Feng::ALL {
                lengths[feng] = deal.he[feng].iter().len();
            }
            deal.he_len_at_lizhi[dapai.menfeng] = Some(lengths);
        }
        deal.lizhi = (dapai.kind == DapaiKind::Lizhi).then_some(dapai.menfeng);
    }

    fn fulou(&mut self, fulou: &FulouMessage) {
        self.lizhi();
        let own = self.own();
        let deal = self.deal_mut();
        let from = deal.lunban.expect("打牌した席がある");
        deal.he[from].fulou(fulou.m);
        deal.lunban = Some(fulou.menfeng);
        deal.open_shoupai[fulou.menfeng].fulou(fulou.m);
        if fulou.menfeng == own {
            deal.shoupai = Board::fulou_shoupai(deal.shoupai.clone(), fulou.m);
        }
    }

    fn gang(&mut self, gang: &GangMessage) {
        let own = self.own();
        let deal = self.deal_mut();
        deal.lunban = Some(gang.menfeng);
        deal.open_shoupai[gang.menfeng].gang(gang.m);
        if gang.menfeng == own {
            deal.shoupai = Board::gang_shoupai(deal.shoupai.clone(), gang.m);
        }
    }

    fn kaigang(&mut self, kaigang: &Kaigang) {
        self.deal_mut().baopai.push(kaigang.baopai);
    }

    fn reveal(&mut self, menfeng: Feng, shoupai: Shoupai) {
        self.deal_mut().revealed[menfeng] = Some(shoupai);
    }

    /// 和了した牌を河から取り出した手牌にする。
    fn without_hulepai(shoupai: AfterZimo) -> WaitingZimo {
        shoupai.moqie()
    }

    fn zimo_shoupai(shoupai: Shoupai, pai: Pai) -> Shoupai {
        let Shoupai::WaitingZimo(shoupai) = shoupai else {
            panic!("ツモ牌か副露直後の牌がある");
        };
        shoupai.zimo(pai).into()
    }

    fn fulou_shoupai(shoupai: Shoupai, fulou: FulouMianzi) -> Shoupai {
        let Shoupai::WaitingZimo(shoupai) = shoupai else {
            panic!("ツモ牌か副露直後の牌がある");
        };
        fulou_shoupai(shoupai, fulou)
    }

    fn gang_shoupai(shoupai: Shoupai, gang: Gang) -> Shoupai {
        let Shoupai::AfterZimo(shoupai) = shoupai else {
            panic!("ツモ牌がない、または副露の直後");
        };
        gang_shoupai(shoupai, gang).into()
    }

    fn hule(&mut self, hule: &Hule) {
        let shoupai = if hule.baojia.is_some() {
            Board::without_hulepai(hule.shoupai.clone()).into()
        } else {
            hule.shoupai.clone().into()
        };
        self.reveal(hule.menfeng, shoupai);
        let previous = self.deal_mut().fenpei.take();
        if let Some(fenpei) = previous {
            let deal = self.deal_mut();
            deal.round.jicun.changbang = 0;
            deal.round.jicun.lizhibang = 0;
            self.pay(&fenpei);
        }
        let deal = self.deal_mut();
        deal.fubaopai = hule.fubaopai.clone();
        deal.fenpei = Some(hule.result.fenpei);
        deal.lizhibang = 0;
        if hule.menfeng == Feng::East {
            deal.lianzhuang = true;
        }
    }

    fn pingju(&mut self, pingju: &Pingju) {
        if pingju.kind != PingjuKind::TripleRong {
            self.lizhi();
        }
        for feng in Feng::ALL {
            if let Some(shoupai) = &pingju.shoupai[feng] {
                self.reveal(feng, shoupai.clone());
            }
        }
        let deal = self.deal_mut();
        deal.fenpei = Some(pingju.fenpei);
        deal.lizhibang = deal.round.jicun.lizhibang;
        deal.lianzhuang = true;
    }

    fn pay(&mut self, fenpei: &Seats<i32>) {
        let seating = self.deal().seating;
        for feng in Feng::ALL {
            self.defen[seating.player_id(feng)] += fenpei[feng];
        }
    }

    /// 和了・流局の点数の移動と、本場・供託の更新を反映する。和了・流局がなければ何もしない。配牌の前は panic する。
    pub fn last(&mut self) {
        let Some(fenpei) = self.deal_mut().fenpei.take() else {
            return;
        };
        let deal = self.deal_mut();
        deal.round.jicun.changbang = if deal.lianzhuang {
            deal.changbang + 1
        } else {
            0
        };
        deal.round.jicun.lizhibang = deal.lizhibang;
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
    use crate::Fulou;
    use crate::hule::{HuleDetail, HuleResult, Jicun};
    use crate::hupai::{Damanguan, DamanguanMultiple};
    use crate::message::Placing;
    use crate::rule::{RankPoint, Rule};
    use crate::shoupai::ShoupaiView;
    use crate::shoupai::testing::{after_zimo, waiting_zimo};
    use crate::shoupai::{Dapai, DapaiFrom};

    fn id(n: u8) -> PlayerId {
        PlayerId::new(n).unwrap()
    }

    fn pai(s: &str) -> Pai {
        Pai::parse(s).unwrap()
    }

    fn shoupai(s: &str) -> Shoupai {
        Shoupai::from_notation(s).unwrap()
    }

    fn fulou_mianzi(s: &str) -> FulouMianzi {
        match Fulou::parse(s).unwrap() {
            Fulou::Chi(m) => FulouMianzi::Chi(m),
            Fulou::Peng(m) => FulouMianzi::Peng(m),
            Fulou::Daminggang(m) => FulouMianzi::Daminggang(m),
            m => panic!("副露ではない: {m}"),
        }
    }

    fn gang_of(s: &str) -> Gang {
        match Fulou::parse(s).unwrap() {
            Fulou::Jiagang(m) => Gang::Jiagang(m),
            Fulou::Angang(m) => Gang::Angang(m),
            m => panic!("カンではない: {m}"),
        }
    }

    fn dapai_of(s: &str, from: DapaiFrom) -> Dapai {
        Dapai { pai: pai(s), from }
    }

    #[test]
    fn board_knows_its_seat_and_whether_it_is_dealt() {
        let board = Board::new(&kaiju());
        assert_eq!(board.id(), id(3));
        assert!(!board.is_dealt());
    }

    #[test]
    fn open_shoupai_holds_a_zimo_pai_until_it_is_discarded() {
        let mut shoupai = OpenShoupai::new();
        shoupai.zimo();
        assert!(shoupai.has_zimo());
        shoupai.dapai(DapaiKind::Normal);
        assert!(!shoupai.has_zimo());
    }

    fn kaiju() -> Kaiju {
        Kaiju {
            id: id(3),
            rule: Rule::default(),
            qijia: id(1),
        }
    }

    const OWN: Feng = Feng::East;
    const OWN_SHOUPAI: &str = "m111p456s789z1122";

    fn round() -> Round {
        Round {
            zhuangfeng: Feng::South,
            jushu: Jushu::new(2).unwrap(),
            jicun: Jicun {
                changbang: 3,
                lizhibang: 4,
            },
        }
    }

    fn qipai(own_shoupai: &str) -> Qipai {
        Qipai {
            round: round(),
            defen: Seats::from([10000, 20000, 30000, 36000]),
            baopai: pai("m1"),
            shoupai: waiting_zimo(own_shoupai),
        }
    }

    fn init_board() -> Board {
        let mut board = Board::new(&kaiju());
        board.apply(&Message::Qipai(qipai(OWN_SHOUPAI)));
        board
    }

    fn zimo(board: &mut Board, menfeng: Feng, t: &str) {
        let pai = (menfeng == OWN).then(|| pai(t));
        board.apply(&Message::Zimo(Zimo { menfeng, pai }));
    }

    fn dapai(board: &mut Board, menfeng: Feng, t: &str, from: DapaiFrom, kind: DapaiKind) {
        board.apply(&Message::Dapai(DapaiMessage {
            menfeng,
            dapai: dapai_of(t, from),
            kind,
        }));
    }

    fn fulou(board: &mut Board, menfeng: Feng, m: &str) {
        board.apply(&Message::Fulou(FulouMessage {
            menfeng,
            m: fulou_mianzi(m),
        }));
    }

    fn gang(board: &mut Board, menfeng: Feng, m: &str) {
        board.apply(&Message::Gang(GangMessage {
            menfeng,
            m: gang_of(m),
        }));
    }

    fn result(fenpei: [i32; 4]) -> HuleResult {
        HuleResult {
            hupai: Vec::new(),
            detail: HuleDetail::Damanguan(Damanguan::from(DamanguanMultiple::Single)),
            defen: 2000,
            fenpei: Seats::from(fenpei),
        }
    }

    fn hule(menfeng: Feng, shoupai: &str, baojia: Option<Feng>, fenpei: [i32; 4]) -> Message {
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
            shoupai: Seats::from(shoupai.map(|s| s.map(self::shoupai))),
            fenpei: Seats::from(fenpei),
        })
    }

    fn defen(board: &Board) -> [i32; 4] {
        PlayerId::ALL.map(|i| board.defen()[i])
    }

    fn jicun(board: &Board) -> Jicun {
        board.round().jicun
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
    fn qipai_sets_round_defen_shoupai_and_baopai() {
        let board = init_board();
        assert_eq!(board.round().zhuangfeng, Feng::South);
        assert_eq!(board.round().jushu.get(), 2);
        assert_eq!(jicun(&board).changbang, 3);
        assert_eq!(jicun(&board).lizhibang, 4);
        assert_eq!(board.baopai(), [pai("m1")]);
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(board.shoupai(), &shoupai(OWN_SHOUPAI));
        assert_eq!(board.paishu().get(), 70);
        assert_eq!(board.lunban(), None);
        for feng in Feng::ALL {
            assert_eq!(board.he(feng).iter().count(), 0);
            assert_eq!(board.open_shoupai(feng).bingpai(), 13);
            assert!(board.open_shoupai(feng).fulou_list().is_empty());
        }
    }

    #[test]
    fn qipai_resets_the_previous_deal() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Normal);
        board.apply(&Message::Qipai(qipai(OWN_SHOUPAI)));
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
        assert_eq!(board.open_shoupai(OWN).bingpai(), 14);
    }

    #[test]
    fn zimo_of_another_seat_adds_a_concealed_tile() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        assert_eq!(board.lunban(), Some(Feng::South));
        assert_eq!(board.open_shoupai(Feng::South).bingpai(), 14);
        assert_eq!(board.shoupai(), &shoupai(OWN_SHOUPAI));
    }

    #[test]
    fn gangzimo_draws_like_zimo() {
        let mut board = init_board();
        board.apply(&Message::Gangzimo(Zimo {
            menfeng: OWN,
            pai: Some(pai("m1")),
        }));
        assert_eq!(board.paishu().get(), 69);
        assert_eq!(board.open_shoupai(OWN).bingpai(), 14);
    }

    #[test]
    fn zimo_after_lizhi_declaration_establishes_lizhi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Lizhi);
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        zimo(&mut board, Feng::South, "");
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(jicun(&board).lizhibang, 5);
    }

    /// dapai(dapai)
    #[test]
    fn dapai_leaves_shoupai_and_goes_to_river() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Normal);
        assert_eq!(board.shoupai(), &shoupai(OWN_SHOUPAI));
        let he: Vec<_> = board.he(OWN).iter().collect();
        assert_eq!(he.len(), 1);
        assert_eq!(he[0].dapai, dapai_of("m1", DapaiFrom::Moqie));
        assert_eq!(board.open_shoupai(OWN).bingpai(), 13);
    }

    #[test]
    fn lizhi_records_the_river_lengths_at_the_declaration() {
        let mut board = init_board();
        let south = Feng::South;
        zimo(&mut board, south, "");
        dapai(
            &mut board,
            south,
            "p1",
            DapaiFrom::Shouqie,
            DapaiKind::Normal,
        );
        assert!(board.he_len_at_lizhi(south).is_none());

        zimo(&mut board, Feng::West, "");
        dapai(
            &mut board,
            Feng::West,
            "p2",
            DapaiFrom::Shouqie,
            DapaiKind::Lizhi,
        );
        zimo(&mut board, Feng::North, "");
        dapai(
            &mut board,
            Feng::North,
            "p3",
            DapaiFrom::Shouqie,
            DapaiKind::Normal,
        );

        let lengths = board.he_len_at_lizhi(Feng::West).unwrap();
        assert_eq!(Feng::ALL.map(|feng| lengths[feng]), [0, 1, 1, 0]);

        board.apply(&Message::Qipai(qipai(OWN_SHOUPAI)));
        assert!(board.he_len_at_lizhi(Feng::West).is_none());
    }

    #[test]
    fn dapai_of_another_seat_goes_to_river_and_shows_lizhi() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Lizhi,
        );
        assert_eq!(board.he(Feng::South).iter().count(), 1);
        assert!(board.open_shoupai(Feng::South).is_lizhi());
        assert_eq!(board.shoupai(), &shoupai(OWN_SHOUPAI));
    }

    /// fulou(fulou)
    #[test]
    fn fulou_takes_the_discard_and_moves_turn() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Normal);
        fulou(&mut board, Feng::West, "m111=");
        let he: Vec<_> = board.he(OWN).iter().collect();
        assert_eq!(he[0].called_from, Some(crate::Relative::Across));
        assert_eq!(board.lunban(), Some(Feng::West));
        assert_eq!(
            board.open_shoupai(Feng::West).fulou_list(),
            [Fulou::parse("m111=").unwrap()]
        );
        assert_eq!(board.open_shoupai(Feng::West).bingpai(), 11);
    }

    #[test]
    fn own_fulou_updates_the_shoupai() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "m1",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        fulou(&mut board, OWN, "m111-");
        assert_eq!(board.shoupai().to_notation(), "m1p456s789z1122,m111-,");
    }

    #[test]
    fn fulou_after_lizhi_declaration_establishes_lizhi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Lizhi);
        fulou(&mut board, Feng::West, "m111=");
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(jicun(&board).lizhibang, 5);
    }

    /// gang(gang)
    #[test]
    fn gang_adds_a_fulou() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        gang(&mut board, OWN, "m1111");
        assert_eq!(board.shoupai().to_notation(), "p456s789z1122,m1111");
        assert_eq!(
            board.open_shoupai(OWN).fulou_list(),
            [Fulou::parse("m1111").unwrap()]
        );
        assert_eq!(board.open_shoupai(OWN).bingpai(), 10);
    }

    #[test]
    fn jiagang_replaces_the_peng_in_an_open_shoupai() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        fulou(&mut board, Feng::West, "p444-");
        dapai(
            &mut board,
            Feng::West,
            "s1",
            DapaiFrom::Shouqie,
            DapaiKind::Normal,
        );
        zimo(&mut board, Feng::West, "");
        gang(&mut board, Feng::West, "p444-4");
        assert_eq!(
            board.open_shoupai(Feng::West).fulou_list(),
            [Fulou::parse("p444-4").unwrap()]
        );
        assert_eq!(board.open_shoupai(Feng::West).bingpai(), 10);
    }

    /// kaigang(kaigang)
    #[test]
    fn kaigang_adds_a_baopai() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        gang(&mut board, OWN, "m1111");
        board.apply(&Message::Kaigang(Kaigang { baopai: pai("s9") }));
        assert_eq!(board.baopai(), [pai("m1"), pai("s9")]);
    }

    /// hule(hule)
    #[test]
    fn hule_reveals_the_winning_shoupai_and_fubaopai() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        board.apply(&Message::Hule(Hule {
            menfeng: OWN,
            shoupai: after_zimo("m123p456s789z1122z2*"),
            baojia: None,
            fubaopai: Some(vec![pai("s9")]),
            result: result([0; 4]),
        }));
        assert_eq!(board.revealed(OWN), Some(&shoupai("m123p456s789z1122z2*")));
        assert_eq!(board.fubaopai(), Some([pai("s9")].as_slice()));
    }

    #[test]
    fn hule_by_ron_reveals_the_shoupai_without_the_winning_tile() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::West,
            "m444678p44s33p4,s505=",
            Some(Feng::South),
            [0, -2900, 6900, 0],
        ));
        assert_eq!(
            board.revealed(Feng::West),
            Some(&shoupai("m444678p44s33,s505="))
        );
    }

    #[test]
    fn double_ron_applies_the_first_payments_and_clears_jicun() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::West,
            "m444678p44s33p4,s505=",
            Some(Feng::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Feng::East,
            "p06s12344p4,z777-,p333+",
            Some(Feng::South),
            [0, -2900, 2900, 0],
        ));
        assert_eq!(jicun(&board), Jicun::default());
        assert_eq!(defen(&board), [17100, 36900, 36000, 10000]);
    }

    /// pingju(pingju)
    #[test]
    fn pingju_reveals_the_shoupai() {
        let mut board = init_board();
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, Some("m123p456s789z1122"), None, None],
            [0; 4],
        ));
        assert_eq!(
            board.revealed(Feng::South),
            Some(&shoupai("m123p456s789z1122"))
        );
        assert_eq!(board.revealed(Feng::East), None);
    }

    #[test]
    fn pingju_after_lizhi_declaration_establishes_lizhi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Lizhi);
        board.apply(&pingju(
            PingjuKind::Exhaustive,
            [None, None, None, None],
            [0; 4],
        ));
        assert_eq!(defen(&board), [20000, 30000, 36000, 9000]);
        assert_eq!(jicun(&board).lizhibang, 5);
    }

    #[test]
    fn triple_ron_does_not_establish_lizhi() {
        let mut board = init_board();
        zimo(&mut board, OWN, "m1");
        dapai(&mut board, OWN, "m1", DapaiFrom::Moqie, DapaiKind::Lizhi);
        board.apply(&pingju(
            PingjuKind::TripleRong,
            [None, None, None, None],
            [0; 4],
        ));
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(jicun(&board).lizhibang, 4);
    }

    /// last()
    #[test]
    fn last_applies_payments_of_a_tsumo() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        board.apply(&hule(
            Feng::South,
            "p06s12344p4,z777-,p333+",
            None,
            [-1300, 6900, -800, -800],
        ));
        board.last();
        assert_eq!(defen(&board), [26900, 29200, 35200, 8700]);
    }

    #[test]
    fn last_resets_changbang_after_a_non_dealer_win() {
        let mut board = init_board();
        zimo(&mut board, Feng::West, "");
        dapai(
            &mut board,
            Feng::West,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::South,
            "p06s12344p4,z777-,p333+",
            Some(Feng::West),
            [0, 6900, -2900, 0],
        ));
        board.last();
        assert_eq!(jicun(&board), Jicun::default());
    }

    #[test]
    fn last_adds_changbang_after_a_dealer_win() {
        let mut board = init_board();
        zimo(&mut board, Feng::West, "");
        dapai(
            &mut board,
            Feng::West,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::East,
            "p06s12344p4,z777-,p333+",
            Some(Feng::West),
            [7200, 0, -3200, 0],
        ));
        board.last();
        assert_eq!(jicun(&board).changbang, 4);
        assert_eq!(jicun(&board).lizhibang, 0);
    }

    #[test]
    fn last_after_double_ron_without_dealer() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::West,
            "m444678p44s33p4,s505=",
            Some(Feng::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Feng::North,
            "p06s12344p4,z777-,p333+",
            Some(Feng::South),
            [0, -2000, 0, 2000],
        ));
        board.last();
        assert_eq!(defen(&board), [15100, 36900, 38000, 10000]);
        assert_eq!(jicun(&board), Jicun::default());
    }

    #[test]
    fn last_after_double_ron_with_dealer() {
        let mut board = init_board();
        zimo(&mut board, Feng::South, "");
        dapai(
            &mut board,
            Feng::South,
            "p4",
            DapaiFrom::Moqie,
            DapaiKind::Normal,
        );
        board.apply(&hule(
            Feng::West,
            "m444678p44s33p4,s505=",
            Some(Feng::South),
            [0, -2900, 6900, 0],
        ));
        board.apply(&hule(
            Feng::East,
            "p06s12344p4,z777-,p333+",
            Some(Feng::South),
            [2900, -2900, 0, 0],
        ));
        board.last();
        assert_eq!(defen(&board), [14200, 36900, 36000, 12900]);
        assert_eq!(jicun(&board).changbang, 4);
        assert_eq!(jicun(&board).lizhibang, 0);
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
        assert_eq!(jicun(&board).changbang, 4);
        assert_eq!(jicun(&board).lizhibang, 4);
    }

    #[test]
    fn last_does_nothing_without_a_win_or_draw() {
        let mut board = init_board();
        board.last();
        assert_eq!(defen(&board), [20000, 30000, 36000, 10000]);
        assert_eq!(jicun(&board), round().jicun);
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
        assert_eq!(board.menfeng(id(3)), Feng::East);
        assert_eq!(board.menfeng(id(0)), Feng::South);
    }
}
