use super::{Strategy, after_dapai, riichi_seats};
use crate::fulou::{Call, Kan, Relative};
use crate::hule::Win;
use crate::player::Player;
use crate::shoupai::gang_shoupai;
use crate::shoupai::{Discard, DiscardKind, Shoupai};
use crate::suanpai::SuanPai;
use crate::tile::Tile;
use crate::xiangting::{tingpai, xiangting};

/// 思考ルーチン 0102。
#[derive(Debug, Clone, Default)]
pub struct Player0102;

impl Player0102 {
    /// 作る。
    pub fn new() -> Player0102 {
        Player0102
    }
}

impl Strategy for Player0102 {
    fn select_hule(&self, player: &Player, win: Win) -> bool {
        player.allow_hule(player.shoupai(), win)
    }

    fn select_pingju(&self, player: &Player) -> bool {
        let shoupai = player.shoupai();
        xiangting(shoupai).get() >= 4 && player.allow_pingju(shoupai)
    }

    fn select_fulou(&self, _player: &Player, _tile: Tile, _from: Relative) -> Option<Call> {
        None
    }

    fn select_gang(&self, player: &Player) -> Option<Kan> {
        let shoupai = player.shoupai();
        let Shoupai::AfterZimo(drawn) = shoupai else {
            return None;
        };
        let n = xiangting(shoupai);
        player
            .get_gang_mianzi(shoupai)
            .unwrap_or_default()
            .into_iter()
            .find(|&kan| xiangting(&gang_shoupai(drawn.clone(), kan)) == n)
    }

    fn select_dapai(&self, player: &Player) -> (Discard, DiscardKind) {
        let shoupai = player.shoupai();
        let candidates = player.get_dapai(shoupai).expect("打牌できる手牌");
        let suanpai = SuanPai::new(player);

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

        let n = xiangting(shoupai);
        let mut dapai = None;
        let mut max = 0.0;
        for &discard in &candidates {
            dapai.get_or_insert(discard);
            let after = after_dapai(shoupai, discard);
            if xiangting(&after) > n {
                continue;
            }
            let mut x = 1.0 - f64::from(suanpai.paijia(discard.tile)) / 100.0;
            for wait in tingpai(&after) {
                x += f64::from(suanpai.paishu(wait.kind()));
            }
            if x >= max {
                max = x;
                dapai = Some(discard);
            }
        }
        let mut dapai = dapai.expect("打牌の候補がある");

        if let Some(anquan) = anquan
            && (n.get() > 1 || n.get() == 1 && weixian(dapai.tile) > 5)
        {
            dapai = anquan;
        }

        let kind = if player.allow_lizhi_with(shoupai, dapai) {
            DiscardKind::Riichi
        } else {
            DiscardKind::Normal
        };
        (dapai, kind)
    }

    fn select_daopai(&self, player: &Player) -> bool {
        player.model().paishu().is_empty() && xiangting(player.shoupai()).get() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hule::Ron;
    use crate::message::Message;
    use crate::message::testing::{self, kan, tile, zimo};
    use crate::rule::Rule;
    use crate::seat::Wind;
    use crate::shoupai::DiscardFrom;

    const OWN: Wind = Wind::East;

    struct Table {
        player: Player,
        cpu: Player0102,
    }

    impl Table {
        fn new(own_shoupai: &str) -> Table {
            Table::with(own_shoupai, "m1")
        }

        fn with(own_shoupai: &str, baopai: &str) -> Table {
            let Message::Kaiju(kaiju) = testing::kaiju(Rule::default()) else {
                unreachable!()
            };
            let mut table = Table {
                player: Player::new(&kaiju),
                cpu: Player0102::new(),
            };
            table.feed(&testing::qipai(Wind::East, 0, baopai, own_shoupai));
            table
        }

        fn drawn(own_shoupai: &str, drawn: &str) -> Table {
            let mut table = Table::new(own_shoupai);
            table.draw(drawn);
            table
        }

        fn feed(&mut self, message: &Message) {
            self.player.on_message(message);
        }

        fn draw(&mut self, drawn: &str) {
            self.feed(&zimo(OWN, Some(drawn)));
        }

        fn discard(&mut self, menfeng: Wind, s: &str, kind: DiscardKind) {
            self.feed(&testing::dapai(menfeng, s, DiscardFrom::Hand, kind));
        }
    }

    fn selected(table: &Table) -> (Tile, DiscardFrom, DiscardKind) {
        let (discard, kind) = table.cpu.select_dapai(&table.player);
        (discard.tile, discard.from, kind)
    }

    fn from_hand(s: &str) -> (Tile, DiscardFrom, DiscardKind) {
        (tile(s), DiscardFrom::Hand, DiscardKind::Normal)
    }

    fn ron(s: &str) -> Ron {
        Ron {
            tile: tile(s),
            from: Relative::Next,
        }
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
        assert!(table.cpu.select_hule(&table.player, Win::Ron(ron("z1"))));
    }

    #[test]
    fn select_hule_by_chankan() {
        let table = Table::new("m13p456s789z11,z222=");
        let win = Win::Chankan(ron("m2"));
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
    fn select_fulou_never_calls() {
        let mut table = Table::new("m11233z55566677");
        table.discard(Wind::South, "z7", DiscardKind::Normal);
        let call = table
            .cpu
            .select_fulou(&table.player, tile("z7"), Relative::Next);
        assert_eq!(call, None);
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
    fn select_gang_against_a_riichi_even_when_not_tenpai() {
        let mut table = Table::new("m123p456s578z1222");
        table.discard(Wind::West, "z1", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(table.cpu.select_gang(&table.player), Some(kan("z2222")));
    }

    #[test]
    fn select_dapai_the_rightmost_of_the_most_waits() {
        let mut table = Table::with("m26789p24s2449z57", "z5");
        table.draw("m4");
        assert_eq!(selected(&table), from_hand("z5"));
    }

    #[test]
    fn select_dapai_the_cheaper_tile_among_equals() {
        let mut table = Table::with("m188p3346789s113", "z2");
        table.draw("m0");
        assert_eq!(selected(&table), from_hand("m1"));
    }

    #[test]
    fn select_dapai_folds_against_a_riichi_when_two_shanten_or_more() {
        let mut table = Table::new("m23p456s578z11223");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z4");
        assert_eq!(selected(&table), from_hand("p5"));
    }

    #[test]
    fn select_dapai_pushes_a_safe_enough_tile_when_one_shanten() {
        let mut table = Table::new("m123p456s578z1122");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z4");
        assert_eq!(
            selected(&table),
            (tile("z4"), DiscardFrom::Drawn, DiscardKind::Normal)
        );
    }

    #[test]
    fn select_dapai_does_not_push_a_dangerous_tile_when_one_shanten() {
        let mut table = Table::new("m1123p456s578z112");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(selected(&table), from_hand("p5"));
    }

    #[test]
    fn select_dapai_declares_riichi_when_tenpai_against_a_riichi() {
        let mut table = Table::new("m123p456s5789z112");
        table.discard(Wind::North, "p5", DiscardKind::Riichi);
        table.draw("z2");
        assert_eq!(
            selected(&table),
            (tile("s5"), DiscardFrom::Hand, DiscardKind::Riichi)
        );
    }

    #[test]
    fn select_dapai_always_declares_riichi_when_it_can() {
        let table = Table::drawn("m123p456s789z1223", "z3");
        let (_, _, kind) = selected(&table);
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

    /// 打牌する
    #[test]
    fn select_dapai_after_a_draw() {
        let table = Table::drawn("m26789p24s2449z57", "m4");
        assert_eq!(selected(&table), from_hand("z7"));
    }

    /// 打牌すること
    #[test]
    fn select_dapai_after_a_call() {
        let mut table = Table::new("m123p456s789z1123");
        table.discard(Wind::South, "z1", DiscardKind::Normal);
        table.feed(&testing::fulou(OWN, "z111+"));
        assert_eq!(selected(&table), from_hand("z3"));
    }
}
