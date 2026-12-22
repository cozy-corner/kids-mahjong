use super::Strategy;
use crate::hand::{Discard, DiscardKind, Hand, HandBody, TileCounts, WaitingZimo};
use crate::hule::Win;
use crate::meld::{Call, Kan, Meld, MeldCount, Relative};
use crate::message::Message;
use crate::player::Player;
use crate::seat::Wind;
use crate::suanpai::SuanPai;
use crate::tile::{Honor, Suit, Tile, TileCount, TileKind};
use crate::xiangting::{Shanten, xiangting, xiangting_counts};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum YakuShanten {
    Finite(Shanten),
    Infinity,
}

impl YakuShanten {
    fn finite(n: i8) -> YakuShanten {
        YakuShanten::Finite(Shanten::new(n).expect("向聴数の範囲"))
    }
}

struct Shape<'a> {
    counts: TileCounts,
    melds: &'a [Meld],
    meld_count: MeldCount,
    drawn_from_meld: bool,
}

impl<'a> Shape<'a> {
    fn of(hand: &'a HandBody) -> Shape<'a> {
        Shape {
            counts: *hand.kind_counts(),
            melds: hand.melds(),
            meld_count: hand.meld_count(),
            drawn_from_meld: hand.drawn_from_meld(),
        }
    }

    fn is_menqian(&self) -> bool {
        self.melds.iter().all(|meld| matches!(meld, Meld::Ankan(_)))
    }

    fn shanten(&self) -> Shanten {
        xiangting_counts(&self.counts, self.meld_count, self.drawn_from_meld)
    }

    fn with(&self, edit: impl FnOnce(&mut TileCounts)) -> Shape<'a> {
        let mut counts = self.counts;
        edit(&mut counts);
        Shape { counts, ..*self }
    }
}

fn meld_kinds(meld: &Meld) -> impl Iterator<Item = TileKind> {
    meld.tiles().into_iter().map(|tile| tile.kind())
}

fn wait_count(count: TileCount) -> TileCount {
    count
        .checked_add(TileCount::ONE)
        .expect("引く牌は手の内に4枚ない")
}

fn after_dapai(hand: &Hand, discard: Discard) -> WaitingZimo {
    match hand {
        Hand::AfterZimo(hand) => hand.clone().dapai(discard, DiscardKind::Normal),
        Hand::AfterFulou(hand) => hand.clone().dapai(discard, DiscardKind::Normal),
        Hand::WaitingZimo(_) => panic!("打牌はツモ後か副露直後の手牌でする"),
    }
}

fn riichi_seats(player: &Player) -> Vec<Wind> {
    Wind::ALL
        .into_iter()
        .filter(|&seat| player.model().open_hand(seat).is_riichi())
        .collect()
}

/// 思考ルーチン 0201。
#[derive(Debug, Clone, Default)]
pub struct Player0201 {
    suanpai: Option<SuanPai>,
}

impl Player0201 {
    /// 作る。
    pub fn new() -> Player0201 {
        Player0201::default()
    }

    pub(super) fn suanpai(&self) -> &SuanPai {
        self.suanpai.as_ref().expect("開局の通知のあと")
    }

    fn xiangting(&self, player: &Player, shape: &Shape) -> YakuShanten {
        let zhuangfeng = player.model().round().zhuangfeng;
        let menfeng = player.menfeng();
        [
            self.xiangting_menqian(shape),
            self.xiangting_fanpai(shape, zhuangfeng, menfeng),
            self.xiangting_duanyao(player, shape),
            self.xiangting_duidui(shape),
            self.xiangting_yise(shape, Suit::Man),
            self.xiangting_yise(shape, Suit::Pin),
            self.xiangting_yise(shape, Suit::Sou),
        ]
        .into_iter()
        .fold(YakuShanten::Infinity, YakuShanten::min)
    }

    fn xiangting_menqian(&self, shape: &Shape) -> YakuShanten {
        if shape.is_menqian() {
            YakuShanten::Finite(shape.shanten())
        } else {
            YakuShanten::Infinity
        }
    }

    fn xiangting_fanpai(&self, shape: &Shape, zhuangfeng: Wind, menfeng: Wind) -> YakuShanten {
        let mut n_fanpai = 0;
        let mut back = None;
        let fanpai = [
            zhuangfeng.honor(),
            menfeng.honor(),
            Honor::White,
            Honor::Green,
            Honor::Red,
        ];
        for honor in fanpai {
            let kind = TileKind::Honor(honor);
            match shape.counts[kind].get() {
                3.. => n_fanpai += 1,
                2 if self.suanpai().paishu(kind) > 0 => back = Some(kind),
                _ => {}
            }
            n_fanpai += shape
                .melds
                .iter()
                .filter(|meld| meld_kinds(meld).next() == Some(kind))
                .count();
        }
        if n_fanpai > 0 {
            return YakuShanten::Finite(shape.shanten());
        }
        match back {
            Some(kind) => {
                let triplet = shape.with(|counts| {
                    counts[kind] = TileCount::new(3).expect("3枚");
                });
                let n = triplet.shanten().get() + 1;
                YakuShanten::finite(n)
            }
            None => YakuShanten::Infinity,
        }
    }

    fn xiangting_duanyao(&self, player: &Player, shape: &Shape) -> YakuShanten {
        if !player.rule().open_tanyao && !shape.is_menqian() {
            return YakuShanten::Infinity;
        }
        if shape
            .melds
            .iter()
            .any(|meld| meld_kinds(meld).any(TileKind::is_yaojiu))
        {
            return YakuShanten::Infinity;
        }
        let tanyao = shape.with(|counts| {
            for kind in TileKind::all().filter(|kind| kind.is_yaojiu()) {
                counts[kind] = TileCount::ZERO;
            }
        });
        YakuShanten::Finite(tanyao.shanten())
    }

    fn xiangting_duidui(&self, shape: &Shape) -> YakuShanten {
        if shape.melds.iter().any(|meld| matches!(meld, Meld::Chi(_))) {
            return YakuShanten::Infinity;
        }
        let mut n_kezi = i8::try_from(shape.melds.len()).expect("副露は4つまで");
        let mut n_duizi = 0;
        for (_, count) in shape.counts.iter() {
            match count.get() {
                3.. => n_kezi += 1,
                2 => n_duizi += 1,
                _ => {}
            }
        }
        if n_kezi + n_duizi > 5 {
            n_duizi = 5 - n_kezi;
        }
        YakuShanten::finite(8 - n_kezi * 2 - n_duizi)
    }

    fn xiangting_yise(&self, shape: &Shape, suit: Suit) -> YakuShanten {
        let in_suit = |kind: TileKind| match kind {
            TileKind::Number(s, _) => s == suit,
            TileKind::Honor(_) => true,
        };
        if shape
            .melds
            .iter()
            .any(|meld| !meld_kinds(meld).all(in_suit))
        {
            return YakuShanten::Infinity;
        }
        let yise = shape.with(|counts| {
            for kind in TileKind::all().filter(|&kind| !in_suit(kind)) {
                counts[kind] = TileCount::ZERO;
            }
        });
        YakuShanten::Finite(yise.shanten())
    }

    fn tingpai(&self, player: &Player, hand: &WaitingZimo) -> Vec<TileKind> {
        let shape = Shape::of(hand);
        let n = self.xiangting(player, &shape);
        TileKind::all()
            .filter(|&kind| shape.counts[kind].get() < 4)
            .filter(|&kind| {
                let drawn = Shape {
                    drawn_from_meld: false,
                    ..shape.with(|counts| counts[kind] = wait_count(counts[kind]))
                };
                self.xiangting(player, &drawn) < n
            })
            .collect()
    }
}

impl Strategy for Player0201 {
    fn select_hule(&self, player: &Player, win: Win) -> bool {
        player.allow_hule(player.shoupai(), win)
    }

    fn select_pingju(&self, player: &Player) -> bool {
        let hand = player.shoupai();
        xiangting(hand).get() >= 4 && player.allow_pingju(hand)
    }

    fn select_fulou(&self, player: &Player, tile: Tile, from: Relative) -> Option<Call> {
        let hand = player.shoupai();
        let Hand::WaitingZimo(waiting) = hand else {
            return None;
        };
        let n = self.xiangting(player, &Shape::of(hand));
        if !riichi_seats(player).is_empty() && n > YakuShanten::finite(1) {
            return None;
        }

        for kan in player
            .get_daiminkan_mianzi(hand, tile, from)
            .unwrap_or_default()
        {
            let call = Call::Daiminkan(kan);
            if self.xiangting(player, &Shape::of(&waiting.clone().fulou(call))) == n {
                return Some(call);
            }
        }

        if n == YakuShanten::finite(0) {
            return None;
        }
        let pons = player.get_peng_mianzi(hand, tile, from).unwrap_or_default();
        let chis = player.get_chi_mianzi(hand, tile, from).unwrap_or_default();
        pons.into_iter()
            .map(Call::Pon)
            .chain(chis.into_iter().map(Call::Chi))
            .find(|&call| self.xiangting(player, &Shape::of(&waiting.clone().fulou(call))) < n)
    }

    fn select_gang(&self, player: &Player) -> Option<Kan> {
        let hand = player.shoupai();
        let Hand::AfterZimo(drawn) = hand else {
            return None;
        };
        let n = self.xiangting(player, &Shape::of(hand));
        if !riichi_seats(player).is_empty() && n > YakuShanten::finite(0) {
            return None;
        }
        player
            .get_gang_mianzi(hand)
            .unwrap_or_default()
            .into_iter()
            .find(|&kan| self.xiangting(player, &Shape::of(&drawn.clone().gang(kan))) == n)
    }

    fn select_dapai(&self, player: &Player) -> (Discard, DiscardKind) {
        let hand = player.shoupai();
        let candidates = player.get_dapai(hand).expect("打牌できる手牌");
        let suanpai = self.suanpai();

        let riichi_seats = riichi_seats(player);
        let weixian = |tile: Tile| {
            riichi_seats
                .iter()
                .map(|&seat| suanpai.suan_weixian(tile, seat))
                .max()
                .unwrap_or(0)
        };
        let anquan = if riichi_seats.is_empty() {
            None
        } else {
            candidates.iter().copied().min_by_key(|d| weixian(d.tile))
        };

        let n = self.xiangting(player, &Shape::of(hand));
        let mut dapai = None;
        let mut max = 0.0;
        for &discard in &candidates {
            dapai.get_or_insert(discard);
            let after = after_dapai(hand, discard);
            if self.xiangting(player, &Shape::of(&after)) > n {
                continue;
            }
            let mut x = 1.0 - f64::from(suanpai.paijia(discard.tile)) / 100.0;
            for kind in self.tingpai(player, &after) {
                x += f64::from(suanpai.paishu(kind));
            }
            if x >= max {
                max = x;
                dapai = Some(discard);
            }
        }
        let mut dapai = dapai.expect("打牌の候補がある");

        if let Some(anquan) = anquan
            && (n > YakuShanten::finite(1)
                || n == YakuShanten::finite(1) && weixian(dapai.tile) > 5)
        {
            dapai = anquan;
        }

        let kind = if player.allow_lizhi_with(hand, dapai) {
            DiscardKind::Riichi
        } else {
            DiscardKind::Normal
        };
        (dapai, kind)
    }

    fn select_daopai(&self, player: &Player) -> bool {
        player.model().paishu().is_empty() && xiangting(player.shoupai()).get() == 0
    }

    fn on_message(&mut self, player: &Player, message: &Message) {
        match message {
            Message::Kaiju(kaiju) => self.suanpai = Some(SuanPai::new(&kaiju.rule)),
            Message::Qipai(qipai) => {
                let menfeng = player.menfeng();
                self.suanpai
                    .as_mut()
                    .expect("開局の通知のあと")
                    .qipai(qipai, menfeng);
            }
            message => self
                .suanpai
                .as_mut()
                .expect("開局の通知のあと")
                .on_message(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::DiscardFrom;
    use crate::hule::Ron;
    use crate::message::testing::{self, call, kan, tile, zimo};
    use crate::rule::Rule;

    const OWN: Wind = Wind::East;

    struct Table {
        player: Player,
        cpu: Player0201,
    }

    impl Table {
        fn new(own_hand: &str) -> Table {
            Table::with(Rule::default(), own_hand, "m1")
        }

        fn with(rule: Rule, own_hand: &str, baopai: &str) -> Table {
            let Message::Kaiju(kaiju) = testing::kaiju(rule) else {
                unreachable!()
            };
            let mut table = Table {
                player: Player::new(&kaiju),
                cpu: Player0201::new(),
            };
            table.cpu.on_message(&table.player, &Message::Kaiju(kaiju));
            table.feed(&testing::qipai(Wind::East, 0, baopai, own_hand));
            table
        }

        fn drawn(own_hand: &str, drawn: &str) -> Table {
            let mut table = Table::new(own_hand);
            table.draw(drawn);
            table
        }

        fn feed(&mut self, message: &Message) {
            self.player.on_message(message);
            self.cpu.on_message(&self.player, message);
        }

        fn draw(&mut self, drawn: &str) {
            self.feed(&zimo(OWN, Some(drawn)));
        }

        fn discard(&mut self, menfeng: Wind, s: &str, kind: DiscardKind) {
            self.feed(&testing::dapai(menfeng, s, DiscardFrom::Hand, kind));
        }

        fn xiangting(&self, notation: &str) -> YakuShanten {
            let hand = Hand::from_notation(notation).unwrap();
            self.cpu.xiangting(&self.player, &Shape::of(&hand))
        }

        fn tingpai(&self, notation: &str) -> Vec<TileKind> {
            let Hand::WaitingZimo(hand) = Hand::from_notation(notation).unwrap() else {
                panic!("ツモ待ちの手牌でない: {notation}");
            };
            self.cpu.tingpai(&self.player, &hand)
        }

        fn select_fulou(&self, menfeng: Wind, s: &str) -> Option<Call> {
            let from = OWN.relative_to(menfeng).unwrap();
            self.cpu.select_fulou(&self.player, tile(s), from)
        }
    }

    fn hand_discard(s: &str) -> (Discard, DiscardKind) {
        (
            Discard {
                tile: tile(s),
                from: DiscardFrom::Hand,
            },
            DiscardKind::Normal,
        )
    }

    fn kinds(tiles: &[&str]) -> Vec<TileKind> {
        tiles.iter().map(|s| tile(s).kind()).collect()
    }

    fn ron(s: &str, from: Relative) -> Ron {
        Ron {
            tile: tile(s),
            from,
        }
    }

    fn infinity() -> YakuShanten {
        YakuShanten::Infinity
    }

    fn finite(n: i8) -> YakuShanten {
        YakuShanten::finite(n)
    }

    #[test]
    fn select_hule_by_tsumo() {
        let table = Table::drawn("m123p456s789z1122", "z2");
        assert!(table.cpu.select_hule(&table.player, Win::Tsumo));
    }

    #[test]
    fn select_hule_by_rinshan() {
        let table = Table::drawn("m123p456s789z1,z222=2", "z1");
        assert!(table.cpu.select_hule(&table.player, Win::Rinshan));
    }

    #[test]
    fn select_hule_by_ron() {
        let table = Table::new("m123p456s789z1122");
        let win = Win::Ron(ron("z1", Relative::Next));
        assert!(table.cpu.select_hule(&table.player, win));
    }

    #[test]
    fn select_hule_by_chankan() {
        let table = Table::new("m13p456s789z11,z222=");
        let win = Win::Chankan(ron("m2", Relative::Next));
        assert!(table.cpu.select_hule(&table.player, win));
    }

    #[test]
    fn select_pingju_with_nine_kinds() {
        let table = Table::drawn("m19p234s56z123456", "z7");
        assert!(table.cpu.select_pingju(&table.player));
    }

    #[test]
    fn select_pingju_not_with_ten_kinds() {
        let table = Table::drawn("m19p134s56z123456", "z7");
        assert!(!table.cpu.select_pingju(&table.player));
    }

    #[test]
    fn select_fulou_when_it_advances_with_a_yaku() {
        let mut table = Table::new("m123p456s58z11234");
        table.discard(Wind::West, "z1", DiscardKind::Normal);
        assert_eq!(table.select_fulou(Wind::West, "z1"), Some(call("z111=")));
    }

    #[test]
    fn select_fulou_not_without_a_yaku() {
        let mut table = Table::new("m123p456s78z11223");
        table.discard(Wind::West, "z2", DiscardKind::Normal);
        assert_eq!(table.select_fulou(Wind::West, "z2"), None);
    }

    #[test]
    fn select_fulou_daiminkan_when_the_shanten_stays() {
        let mut table = Table::new("m123p456s58z11123");
        table.discard(Wind::West, "z1", DiscardKind::Normal);
        assert_eq!(table.select_fulou(Wind::West, "z1"), Some(call("z1111=")));
    }

    #[test]
    fn select_fulou_not_daiminkan_without_a_yaku() {
        let mut table = Table::new("m123p456s58z12223");
        table.discard(Wind::West, "z2", DiscardKind::Normal);
        assert_eq!(table.select_fulou(Wind::West, "z2"), None);
    }

    #[test]
    fn select_fulou_not_against_a_riichi_when_two_shanten_or_more() {
        let mut table = Table::new("m123p456s58z11234");
        table.discard(Wind::West, "z1", DiscardKind::Riichi);
        assert_eq!(table.select_fulou(Wind::West, "z1"), None);
    }

    #[test]
    fn select_gang_when_the_shanten_stays() {
        let table = Table::drawn("m123p456s789z1222", "z2");
        assert_eq!(table.cpu.select_gang(&table.player), Some(kan("z2222")));
    }

    #[test]
    fn select_gang_not_when_the_shanten_goes_back() {
        let table = Table::drawn("m122223p456s789z1", "z2");
        assert_eq!(table.cpu.select_gang(&table.player), None);
    }

    #[test]
    fn select_gang_not_against_a_riichi_when_not_tenpai() {
        let mut table = Table::new("m123p456s578z1222");
        table.discard(Wind::West, "z1", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(table.cpu.select_gang(&table.player), None);
    }

    #[test]
    fn select_dapai_the_rightmost_of_the_most_waits() {
        let table = Table {
            ..Table::with(Rule::default(), "m26789p24s2449z57", "z5")
        };
        let mut table = table;
        table.draw("m4");
        assert_eq!(table.cpu.select_dapai(&table.player), hand_discard("z5"));
    }

    #[test]
    fn select_dapai_the_cheaper_tile_among_equals() {
        let mut table = Table::with(Rule::default(), "m188p3346789s113", "z2");
        table.draw("m0");
        assert_eq!(table.cpu.select_dapai(&table.player), hand_discard("m1"));
    }

    #[test]
    fn select_dapai_folds_against_a_riichi_when_two_shanten_or_more() {
        let mut table = Table::new("m23p456s578z11223");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z4");
        assert_eq!(table.cpu.select_dapai(&table.player), hand_discard("p5"));
    }

    #[test]
    fn select_dapai_pushes_a_safe_enough_tile_when_one_shanten() {
        let mut table = Table::new("m123p456s578z1122");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z4");
        let (discard, kind) = table.cpu.select_dapai(&table.player);
        assert_eq!(
            (discard.tile, discard.from, kind),
            (tile("z4"), DiscardFrom::Drawn, DiscardKind::Normal)
        );
    }

    #[test]
    fn select_dapai_does_not_push_a_dangerous_tile_when_one_shanten() {
        let mut table = Table::new("m1123p456s578z112");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(table.cpu.select_dapai(&table.player), hand_discard("p5"));
    }

    #[test]
    fn select_dapai_declares_riichi_when_tenpai_against_a_riichi() {
        let mut table = Table::new("m123p456s5789z112");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(
            table.cpu.select_dapai(&table.player),
            (
                Discard {
                    tile: tile("s5"),
                    from: DiscardFrom::Hand
                },
                DiscardKind::Riichi
            )
        );
    }

    #[test]
    fn select_dapai_always_declares_riichi_when_it_can() {
        let table = Table::drawn("m123p456s789z1223", "z3");
        let (_, kind) = table.cpu.select_dapai(&table.player);
        assert_eq!(kind, DiscardKind::Riichi);
    }

    #[test]
    fn select_daopai_when_tenpai_at_the_end() {
        let mut table = Table::new("m123p456s789z1122");
        assert!(!table.cpu.select_daopai(&table.player));
        for _ in 0..70 {
            table.feed(&zimo(Wind::South, None));
        }
        assert!(table.cpu.select_daopai(&table.player));
    }

    #[test]
    fn xiangting_is_infinity_for_an_open_hand_without_a_yaku() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("s789z44333,m123-,p456-"), infinity());
    }

    #[test]
    fn xiangting_of_a_fanpai_meld() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("m123p456s789z23,z111="), finite(0));
    }

    #[test]
    fn xiangting_of_a_fanpai_triplet() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("p456s789z11123,m123-"), finite(0));
    }

    #[test]
    fn xiangting_of_a_fanpai_back() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("p456s789z11333,m123-"), finite(0));
    }

    #[test]
    fn xiangting_of_open_tanyao() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("m123p456m66777,s6-78"), finite(0));
    }

    #[test]
    fn xiangting_without_open_tanyao() {
        let rule = Rule {
            open_tanyao: false,
            ..Rule::default()
        };
        let table = Table::with(rule, "m123p456s789z1123", "m1");
        assert_eq!(table.xiangting("m123p456m66,s6-78,m777="), infinity());
    }

    #[test]
    fn xiangting_of_toitoi() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("p222789s99z333,m111+"), finite(1));
    }

    #[test]
    fn xiangting_of_six_pairs() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("p2277s5599z333,m111+,"), finite(1));
    }

    #[test]
    fn xiangting_of_a_flush() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("m2p89s2355z7,z333=,s7-89,"), finite(2));
    }

    #[test]
    fn tingpai_of_an_open_hand_without_a_yaku_is_empty() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.tingpai("s789z4433,m123-,p456-"), []);
    }

    #[test]
    fn tingpai_of_a_fanpai_back() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.tingpai("p456s789z1133,m123-"), kinds(&["z1"]));
    }

    #[test]
    fn tingpai_of_open_tanyao() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.tingpai("m23p456m66777,s6-78"), kinds(&["m4"]));
    }

    #[test]
    fn tingpai_of_toitoi() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(
            table.tingpai("p22278s99z333,m111+"),
            kinds(&["p7", "p8", "s9"])
        );
    }

    #[test]
    fn tingpai_of_a_flush() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(
            table.tingpai("p9s2355z7,z333=,s7-89"),
            kinds(&["s1", "s4", "s5", "z7"])
        );
    }
}
