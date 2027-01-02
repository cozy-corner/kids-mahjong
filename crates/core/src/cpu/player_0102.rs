use super::{Strategy, after_dapai, lizhi_seats};
use crate::fulou::{FulouMianzi, Gang, Relative};
use crate::hule::Hule;
use crate::pai::Pai;
use crate::player::Player;
use crate::shoupai::gang_shoupai;
use crate::shoupai::{Dapai, DapaiKind, Shoupai};
use crate::suanpai::SuanPai;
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
    fn select_hule(&self, player: &Player, hule_kind: Hule) -> bool {
        player.allow_hule(player.shoupai(), hule_kind)
    }

    fn select_pingju(&self, player: &Player) -> bool {
        let shoupai = player.shoupai();
        xiangting(shoupai).get() >= 4 && player.allow_pingju(shoupai)
    }

    fn select_fulou(&self, _player: &Player, _pai: Pai, _from: Relative) -> Option<FulouMianzi> {
        None
    }

    fn select_gang(&self, player: &Player) -> Option<Gang> {
        let shoupai = player.shoupai();
        let Shoupai::AfterZimo(zimo) = shoupai else {
            return None;
        };
        let n = xiangting(shoupai);
        player
            .get_gang_mianzi(shoupai)
            .unwrap_or_default()
            .into_iter()
            .find(|&gang| xiangting(&gang_shoupai(zimo.clone(), gang)) == n)
    }

    fn select_dapai(&self, player: &Player) -> (Dapai, DapaiKind) {
        let shoupai = player.shoupai();
        let candidates = player.get_dapai(shoupai).expect("打牌できる手牌");
        let suanpai = SuanPai::new(player);

        let lizhi_seats = lizhi_seats(player);
        let weixian = |pai: Pai| {
            lizhi_seats
                .iter()
                .map(|&seat| suanpai.suan_weixian(pai, seat))
                .max()
                .unwrap_or(0)
        };
        let anquan = if lizhi_seats.is_empty() {
            None
        } else {
            candidates.iter().copied().min_by_key(|d| weixian(d.pai))
        };

        let n = xiangting(shoupai);
        let mut dapai = None;
        let mut max = 0.0;
        for &p in &candidates {
            dapai.get_or_insert(p);
            let after = after_dapai(shoupai, p);
            if xiangting(&after) > n {
                continue;
            }
            let mut x = 1.0 - f64::from(suanpai.paijia(p.pai)) / 100.0;
            for wait in tingpai(&after) {
                x += f64::from(suanpai.paishu(wait.kind()));
            }
            if x >= max {
                max = x;
                dapai = Some(p);
            }
        }
        let mut dapai = dapai.expect("打牌の候補がある");

        if let Some(anquan) = anquan
            && (n.get() > 1 || n.get() == 1 && weixian(dapai.pai) > 5)
        {
            dapai = anquan;
        }

        let kind = if player.allow_lizhi_with(shoupai, dapai) {
            DapaiKind::Lizhi
        } else {
            DapaiKind::Normal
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
    use crate::hule::Rong;
    use crate::message::Message;
    use crate::message::testing::{self, gang_of, pai, zimo};
    use crate::rule::Rule;
    use crate::seat::Feng;
    use crate::shoupai::DapaiFrom;

    const OWN: Feng = Feng::East;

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
            table.feed(&testing::qipai(Feng::East, 0, baopai, own_shoupai));
            table
        }

        fn after_zimo(own_shoupai: &str, zimo: &str) -> Table {
            let mut table = Table::new(own_shoupai);
            table.zimo(zimo);
            table
        }

        fn feed(&mut self, message: &Message) {
            self.player.on_message(message);
        }

        fn zimo(&mut self, s: &str) {
            self.feed(&zimo(OWN, Some(s)));
        }

        fn dapai(&mut self, menfeng: Feng, s: &str, kind: DapaiKind) {
            self.feed(&testing::dapai(menfeng, s, DapaiFrom::Shouqie, kind));
        }
    }

    fn selected(table: &Table) -> (Pai, DapaiFrom, DapaiKind) {
        let (dapai, kind) = table.cpu.select_dapai(&table.player);
        (dapai.pai, dapai.from, kind)
    }

    fn shouqie_dapai(s: &str) -> (Pai, DapaiFrom, DapaiKind) {
        (pai(s), DapaiFrom::Shouqie, DapaiKind::Normal)
    }

    fn rong(s: &str) -> Rong {
        Rong {
            pai: pai(s),
            from: Relative::Next,
        }
    }

    #[test]
    fn select_hule_by_tsumo() {
        let table = Table::after_zimo("m123p456s789z1122", "z2");
        assert!(table.cpu.select_hule(&table.player, Hule::Zimo));
    }

    #[test]
    fn select_hule_by_lingshang() {
        let table = Table::after_zimo("m123p456s789z1,z222=2", "z1");
        assert!(table.cpu.select_hule(&table.player, Hule::Lingshang));
    }

    #[test]
    fn select_hule_by_ron() {
        let table = Table::new("m123p456s789z1122");
        assert!(table.cpu.select_hule(&table.player, Hule::Rong(rong("z1"))));
    }

    #[test]
    fn select_hule_by_qianggang() {
        let table = Table::new("m13p456s789z11,z222=");
        let hule_kind = Hule::Qianggang(rong("m2"));
        assert!(table.cpu.select_hule(&table.player, hule_kind));
    }

    #[test]
    fn select_pingju_with_nine_kinds() {
        let table = Table::after_zimo("m19p234s56z123456", "z7");
        assert!(table.cpu.select_pingju(&table.player));
    }

    #[test]
    fn select_pingju_not_with_ten_kinds() {
        let table = Table::after_zimo("m19p134s56z123456", "z7");
        assert!(!table.cpu.select_pingju(&table.player));
    }

    #[test]
    fn select_fulou_never_calls() {
        let mut table = Table::new("m11233z55566677");
        table.dapai(Feng::South, "z7", DapaiKind::Normal);
        let fulou = table
            .cpu
            .select_fulou(&table.player, pai("z7"), Relative::Next);
        assert_eq!(fulou, None);
    }

    #[test]
    fn select_gang_when_the_shanten_stays() {
        let table = Table::after_zimo("m123p456s789z1222", "z2");
        assert_eq!(table.cpu.select_gang(&table.player), Some(gang_of("z2222")));
    }

    #[test]
    fn select_gang_not_when_the_shanten_goes_back() {
        let table = Table::after_zimo("m122223p456s789z1", "z2");
        assert_eq!(table.cpu.select_gang(&table.player), None);
    }

    #[test]
    fn select_gang_against_a_lizhi_even_when_not_tenpai() {
        let mut table = Table::new("m123p456s578z1222");
        table.dapai(Feng::West, "z1", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(table.cpu.select_gang(&table.player), Some(gang_of("z2222")));
    }

    #[test]
    fn select_dapai_the_rightmost_of_the_most_waits() {
        let mut table = Table::with("m26789p24s2449z57", "z5");
        table.zimo("m4");
        assert_eq!(selected(&table), shouqie_dapai("z5"));
    }

    #[test]
    fn select_dapai_the_cheaper_tile_among_equals() {
        let mut table = Table::with("m188p3346789s113", "z2");
        table.zimo("m0");
        assert_eq!(selected(&table), shouqie_dapai("m1"));
    }

    #[test]
    fn select_dapai_folds_against_a_lizhi_when_two_shanten_or_more() {
        let mut table = Table::new("m23p456s578z11223");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z4");
        assert_eq!(selected(&table), shouqie_dapai("p5"));
    }

    #[test]
    fn select_dapai_pushes_a_safe_enough_tile_when_one_shanten() {
        let mut table = Table::new("m123p456s578z1122");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z4");
        assert_eq!(
            selected(&table),
            (pai("z4"), DapaiFrom::Moqie, DapaiKind::Normal)
        );
    }

    #[test]
    fn select_dapai_does_not_push_a_dangerous_tile_when_one_shanten() {
        let mut table = Table::new("m1123p456s578z112");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(selected(&table), shouqie_dapai("p5"));
    }

    #[test]
    fn select_dapai_declares_lizhi_when_tenpai_against_a_lizhi() {
        let mut table = Table::new("m123p456s5789z112");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(
            selected(&table),
            (pai("s5"), DapaiFrom::Shouqie, DapaiKind::Lizhi)
        );
    }

    #[test]
    fn select_dapai_always_declares_lizhi_when_it_can() {
        let table = Table::after_zimo("m123p456s789z1223", "z3");
        let (_, _, kind) = selected(&table);
        assert_eq!(kind, DapaiKind::Lizhi);
    }

    #[test]
    fn select_daopai_when_tenpai_at_the_end() {
        let mut table = Table::new("m123p456s789z1122");
        assert!(!table.cpu.select_daopai(&table.player));
        for _ in 0..70 {
            table.feed(&zimo(Feng::South, None));
        }
        assert!(table.cpu.select_daopai(&table.player));
    }

    /// 打牌する
    #[test]
    fn select_dapai_after_a_draw() {
        let table = Table::after_zimo("m26789p24s2449z57", "m4");
        assert_eq!(selected(&table), shouqie_dapai("z7"));
    }

    /// 打牌すること
    #[test]
    fn select_dapai_after_a_call() {
        let mut table = Table::new("m123p456s789z1123");
        table.dapai(Feng::South, "z1", DapaiKind::Normal);
        table.feed(&testing::fulou(OWN, "z111+"));
        assert_eq!(selected(&table), shouqie_dapai("z3"));
    }
}
