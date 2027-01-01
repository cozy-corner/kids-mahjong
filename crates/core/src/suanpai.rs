//! 牌数の把握。見えている牌から、残りの枚数・牌の価値・捨て牌の危険度を数える。

use crate::he::Discarded;
use crate::player::Player;
use crate::seat::{Seats, Wind};
use crate::shoupai::{HongpaiCounts, ShoupaiView, TileCounts};
use crate::tile::{N_KIND, NPai, Rank, Suit, Tile, TileKind};

fn shupai(suit: Suit, n: i32) -> Option<TileKind> {
    let rank = u8::try_from(n).ok().and_then(Rank::new)?;
    Some(TileKind::Shupai(suit, rank))
}

/// 牌数の把握。自席から見える牌を卓の情報から数えて、牌の残り枚数・価値・捨て牌の危険度を求める。
#[derive(Debug, Clone)]
pub struct SuanPai {
    paishu: TileCounts,
    hongpai: HongpaiCounts,
    zhuangfeng: Wind,
    menfeng: Wind,
    baopai: Vec<TileKind>,
    dapai: Seats<[bool; N_KIND]>,
}

impl SuanPai {
    /// `player` の卓の情報から作る。配牌の前は panic する。
    pub fn new(player: &Player) -> SuanPai {
        let model = player.model();
        let red_tiles = player.rule().hongpai;
        let mut suanpai = SuanPai::from_hongpai(HongpaiCounts::new(
            red_tiles.man(),
            red_tiles.pin(),
            red_tiles.sou(),
        ));
        suanpai.zhuangfeng = model.round().zhuangfeng;
        suanpai.menfeng = player.menfeng();
        suanpai.baopai = model.baopai().iter().map(|tile| tile.kind()).collect();

        for &tile in model.baopai() {
            suanpai.decrease(tile);
        }
        for tile in player.shoupai().concealed_tiles() {
            suanpai.decrease(tile);
        }
        for menfeng in Wind::ALL {
            let melds = if menfeng == suanpai.menfeng {
                player.shoupai().melds()
            } else {
                model.open_hand(menfeng).melds().to_vec()
            };
            for fulou in melds {
                for &tile in fulou.tiles().as_slice() {
                    suanpai.decrease(tile);
                }
            }
            // 鳴かれた牌は、副露のほうで数える。
            for discarded in model.he(menfeng) {
                if discarded.called_from.is_none() {
                    suanpai.decrease(discarded.discard.tile);
                }
            }
        }

        for menfeng in Wind::ALL {
            suanpai.add_dapai(menfeng, model.he(menfeng));
            if menfeng != suanpai.menfeng
                && let Some(lengths) = model.he_len_at_lizhi(menfeng)
            {
                for other in Wind::ALL {
                    suanpai.add_dapai(menfeng, model.he(other).iter().skip(lengths[other]));
                }
            }
        }
        suanpai
    }

    fn add_dapai<'a>(&mut self, menfeng: Wind, he: impl IntoIterator<Item = &'a Discarded>) {
        for discarded in he {
            let slot = TileCounts::slot(discarded.discard.tile.kind());
            self.dapai[menfeng][slot] = true;
        }
    }

    fn from_hongpai(hongpai: HongpaiCounts) -> SuanPai {
        let mut paishu = TileCounts::new();
        for kind in TileKind::all() {
            paishu[kind] = NPai::new(4).expect("4枚");
        }
        SuanPai {
            paishu,
            hongpai,
            zhuangfeng: Wind::East,
            menfeng: Wind::East,
            baopai: Vec::new(),
            dapai: Seats::from_fn(|| [false; N_KIND]),
        }
    }

    fn decrease(&mut self, tile: Tile) {
        let kind = tile.kind();
        self.paishu[kind] = self.paishu[kind]
            .checked_sub(NPai::ONE)
            .expect("見えた牌は4枚まで");
        if let (true, TileKind::Shupai(suit, _)) = (tile.is_hongpai(), kind) {
            assert!(self.hongpai.take(suit), "見えた赤牌は牌山の枚数まで");
        }
    }

    /// 牌種 `kind` の、まだ見えていない枚数。赤5も数える。
    pub fn paishu(&self, kind: TileKind) -> u8 {
        self.paishu[kind].get()
    }

    fn weight(&self, kind: Option<TileKind>) -> u32 {
        let Some(kind) = kind else {
            return 0;
        };
        let doubled = self
            .baopai
            .iter()
            .filter(|&&indicator| TileKind::zhenbaopai(indicator) == kind)
            .count();
        1 << doubled
    }

    fn remaining(&self, suit: Suit, n: i32) -> u32 {
        shupai(suit, n).map_or(0, |kind| u32::from(self.paishu(kind)))
    }

    /// 牌 `tile` の価値。待ちになりやすい牌ほど大きく、ドラや役牌に関わる牌ほど大きい。
    pub fn paijia(&self, tile: Tile) -> u32 {
        let kind = tile.kind();
        let value = match kind {
            TileKind::Zipai(honor) => {
                let mut value = u32::from(self.paishu(kind)) * self.weight(Some(kind));
                if honor == self.zhuangfeng.zipai() {
                    value *= 2;
                }
                if honor == self.menfeng.zipai() {
                    value *= 2;
                }
                if honor.is_sanyuanpai() {
                    value *= 2;
                }
                value
            }
            TileKind::Shupai(suit, rank) => self.shupai_paijia(tile, suit, i32::from(rank.get())),
        };
        value * self.weight(Some(kind))
    }

    fn shupai_paijia(&self, tile: Tile, suit: Suit, n: i32) -> u32 {
        let count = |i: i32| self.remaining(suit, i);
        let left = count(n - 2).min(count(n - 1));
        let center = count(n - 1).min(count(n + 1));
        let right = count(n + 1).min(count(n + 2));
        let n_pai = [left, left.max(center), count(n), center.max(right), right];
        let weight = |i: i32| self.weight(shupai(suit, i));
        let mut value: u32 = (0..5).map(|i| n_pai[i] * weight(n - 2 + i as i32)).sum();
        let red = u32::from(self.hongpai[suit].get());
        if (3..=7).contains(&n) {
            value += red.min(n_pai[(7 - n) as usize]) * weight(5);
        }
        if tile.is_hongpai() {
            value *= 2;
        }
        value
    }

    /// 席 `menfeng` の打牌に対する、牌 `tile` の危険度。現物は0。
    pub fn suan_weixian(&self, tile: Tile, menfeng: Wind) -> u32 {
        let kind = tile.kind();
        let discarded = |kind: Option<TileKind>| {
            kind.is_some_and(|kind| self.dapai[menfeng][TileCounts::slot(kind)])
        };
        if discarded(Some(kind)) {
            return 0;
        }
        let TileKind::Shupai(suit, rank) = kind else {
            return u32::from(self.paishu(kind).min(3));
        };
        let n = i32::from(rank.get());
        let suji = |m: i32| discarded(shupai(suit, m));
        match n {
            1 => 6 - 3 * u32::from(suji(4)),
            2 => 8 - 4 * u32::from(suji(5)),
            3 => 8 - 3 * u32::from(suji(6)),
            7 => 8 - 3 * u32::from(suji(4)),
            8 => 8 - 4 * u32::from(suji(5)),
            9 => 6 - 3 * u32::from(suji(6)),
            _ => match (suji(n - 3), suji(n + 3)) {
                (true, true) => 4,
                (false, false) => 12,
                _ => 8,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;
    use crate::message::testing;
    use crate::message::testing::{fulou, gang, kaigang, tile, zimo};
    use crate::player::Player;
    use crate::rule::Hongpai;
    use crate::rule::Rule;
    use crate::shoupai::{DiscardFrom, DiscardKind};

    fn reds(m: u8, p: u8, s: u8) -> Rule {
        let count = |n| NPai::new(n).unwrap();
        Rule {
            hongpai: Hongpai::new(count(m), count(p), count(s)),
            ..Rule::default()
        }
    }

    /// 赤5の残りと、1〜9の残り枚数。
    fn counts(suanpai: &SuanPai, suit: char) -> [u8; 10] {
        let suit_of = |c| match c {
            'm' => Suit::Man,
            'p' => Suit::Pin,
            _ => Suit::Sou,
        };
        let mut counts = [0; 10];
        if suit != 'z' {
            counts[0] = suanpai.hongpai[suit_of(suit)].get();
        }
        for n in 1..=9u8 {
            counts[usize::from(n)] = suanpai.paishu(tile(&format!("{suit}{n}")).kind());
        }
        counts
    }

    fn honors(suanpai: &SuanPai) -> [u8; 8] {
        let mut counts = [0; 8];
        for n in 1..=7u8 {
            counts[usize::from(n)] = suanpai.paishu(tile(&format!("z{n}")).kind());
        }
        counts
    }

    fn dapai(menfeng: Wind, s: &str, kind: DiscardKind) -> Message {
        testing::dapai(menfeng, s, DiscardFrom::Hand, kind)
    }

    const OWN: Wind = Wind::East;
    const OTHER: Wind = Wind::South;

    /// 席0から見た卓。
    struct Table(Player);

    impl Table {
        fn deal(rule: Rule, zhuangfeng: Wind, jushu: u8, baopai: &str, own_shoupai: &str) -> Table {
            let Message::Kaiju(kaiju) = testing::kaiju(rule) else {
                unreachable!()
            };
            let mut table = Table(Player::new(&kaiju));
            table.feed(&testing::qipai(zhuangfeng, jushu, baopai, own_shoupai));
            table
        }

        fn feed(&mut self, message: &Message) {
            self.0.on_message(message);
        }

        fn suanpai(&self) -> SuanPai {
            SuanPai::new(&self.0)
        }
    }

    /// 自席は東家で、ドラ表示牌 `z1` と、字牌だけの手牌が見えている卓。
    fn table_with(own_shoupai: &str) -> Table {
        Table::deal(Rule::default(), Wind::East, 0, "z1", own_shoupai)
    }

    fn table() -> Table {
        table_with("z3555566667777")
    }

    #[test]
    fn from_hongpai_counts_four_of_each_kind_and_the_red_fives() {
        let count = |n| NPai::new(n).unwrap();
        let suanpai = SuanPai::from_hongpai(HongpaiCounts::new(count(1), count(2), count(3)));
        assert_eq!(counts(&suanpai, 'm'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [2, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [3, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(honors(&suanpai), [0, 4, 4, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn the_red_fives_follow_the_rule() {
        let table = Table::deal(reds(1, 2, 3), Wind::East, 0, "z1", "z3555566667777");
        let suanpai = table.suanpai();
        assert_eq!(counts(&suanpai, 'm')[0], 1);
        assert_eq!(counts(&suanpai, 'p')[0], 2);
        assert_eq!(counts(&suanpai, 's')[0], 3);
    }

    #[test]
    fn the_indicator_and_the_own_shoupai_are_counted() {
        let table = Table::deal(Rule::default(), Wind::South, 2, "m1", "m123p406s789z1122");
        let suanpai = table.suanpai();
        assert_eq!(suanpai.zhuangfeng, Wind::South);
        assert_eq!(suanpai.menfeng, Wind::West);
        assert_eq!(suanpai.baopai, [tile("m1").kind()]);
        assert_eq!(counts(&suanpai, 'm'), [1, 2, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 4, 3, 3, 3, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [1, 4, 4, 4, 4, 4, 4, 3, 3, 3]);
        assert_eq!(honors(&suanpai), [0, 2, 2, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn the_own_melds_are_counted() {
        let table = Table::deal(Rule::default(), Wind::South, 2, "m1", "p406s789z1122,m12-3");
        let suanpai = table.suanpai();
        assert_eq!(counts(&suanpai, 'm'), [1, 2, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 4, 3, 3, 3, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [1, 4, 4, 4, 4, 4, 4, 3, 3, 3]);
        assert_eq!(honors(&suanpai), [0, 2, 2, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn a_new_deal_starts_the_count_over() {
        let mut table = table();
        table.feed(&dapai(OTHER, "m1", DiscardKind::Lizhi));
        table.feed(&testing::qipai(Wind::East, 0, "z2", "m123p456s789z1234"));
        let suanpai = table.suanpai();
        assert_eq!(counts(&suanpai, 'm'), [1, 3, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(suanpai.suan_weixian(tile("m1"), OTHER), 6);
    }

    #[test]
    fn the_own_draw_is_counted_and_another_seats_is_not() {
        let mut own = table();
        own.feed(&zimo(OWN, Some("m0")));
        assert_eq!(counts(&own.suanpai(), 'm'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);

        let mut other = table();
        other.feed(&zimo(OTHER, None));
        assert_eq!(
            counts(&other.suanpai(), 'm'),
            [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]
        );
    }

    #[test]
    fn a_lingshang_draw_is_counted_like_a_draw() {
        let mut table = table();
        let Message::Zimo(drawn) = zimo(OWN, Some("m0")) else {
            unreachable!()
        };
        table.feed(&Message::Gangzimo(drawn));
        assert_eq!(
            counts(&table.suanpai(), 'm'),
            [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]
        );
    }

    #[test]
    fn a_discard_is_counted_once_whoever_discards_it() {
        let mut own = table();
        own.feed(&zimo(OWN, Some("m0")));
        own.feed(&testing::dapai(
            OWN,
            "m0",
            DiscardFrom::Drawn,
            DiscardKind::Normal,
        ));
        assert_eq!(counts(&own.suanpai(), 'm'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);

        let mut other = table();
        other.feed(&dapai(OTHER, "m0", DiscardKind::Normal));
        assert_eq!(
            counts(&other.suanpai(), 'm'),
            [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]
        );
    }

    #[test]
    fn the_tiles_of_a_chi_are_counted_once() {
        let mut other = table();
        other.feed(&dapai(OTHER, "p4", DiscardKind::Normal));
        other.feed(&fulou(Wind::West, "p34-0"));
        assert_eq!(
            counts(&other.suanpai(), 'p'),
            [0, 4, 4, 3, 3, 3, 4, 4, 4, 4]
        );

        let mut own = table_with("p30z55556666777");
        own.feed(&dapai(Wind::North, "p4", DiscardKind::Normal));
        own.feed(&fulou(OWN, "p34-0"));
        assert_eq!(counts(&own.suanpai(), 'p'), [0, 4, 4, 3, 3, 3, 4, 4, 4, 4]);
    }

    #[test]
    fn the_tiles_of_a_peng_are_counted_once() {
        let mut table = table();
        table.feed(&dapai(Wind::West, "p0", DiscardKind::Normal));
        table.feed(&fulou(OTHER, "p550="));
        assert_eq!(
            counts(&table.suanpai(), 'p'),
            [0, 4, 4, 4, 4, 1, 4, 4, 4, 4]
        );
    }

    #[test]
    fn the_tiles_of_a_daiminkan_are_counted_once() {
        let mut table = table();
        table.feed(&dapai(Wind::West, "s5", DiscardKind::Normal));
        table.feed(&fulou(OTHER, "s5505="));
        assert_eq!(
            counts(&table.suanpai(), 's'),
            [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]
        );
    }

    #[test]
    fn the_tiles_of_a_kan_are_counted_once() {
        let mut own = table_with("s5550z555566667");
        own.feed(&zimo(OWN, Some("z2")));
        own.feed(&gang(OWN, "s5550"));
        assert_eq!(counts(&own.suanpai(), 's'), [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]);

        let mut ankan = table();
        ankan.feed(&gang(OTHER, "s5550"));
        assert_eq!(
            counts(&ankan.suanpai(), 's'),
            [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]
        );

        let mut kakan = table();
        kakan.feed(&dapai(Wind::West, "s5", DiscardKind::Normal));
        kakan.feed(&fulou(OTHER, "s555+"));
        kakan.feed(&gang(OTHER, "s555+0"));
        assert_eq!(
            counts(&kakan.suanpai(), 's'),
            [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]
        );
    }

    #[test]
    fn a_new_indicator_is_added_and_counted() {
        let mut table = table();
        table.feed(&kaigang("s0"));
        let suanpai = table.suanpai();
        assert_eq!(suanpai.baopai, [tile("z1").kind(), tile("s0").kind()]);
        assert_eq!(counts(&suanpai, 's'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);
    }

    fn paijia_all(suanpai: &SuanPai, suit: char) -> [u32; 10] {
        std::array::from_fn(|n| suanpai.paijia(tile(&format!("{suit}{n}"))))
    }

    #[test]
    fn paijia_at_the_start() {
        let suanpai = {
            let count = |n| NPai::new(n).unwrap();
            SuanPai::from_hongpai(HongpaiCounts::new(count(0), count(1), count(2)))
        };
        assert_eq!(
            paijia_all(&suanpai, 'm'),
            [40, 12, 16, 20, 20, 20, 20, 20, 16, 12]
        );
        assert_eq!(
            paijia_all(&suanpai, 'p'),
            [42, 12, 16, 21, 21, 21, 21, 21, 16, 12]
        );
        assert_eq!(
            paijia_all(&suanpai, 's'),
            [44, 12, 16, 22, 22, 22, 22, 22, 16, 12]
        );
        for n in 1..=7 {
            let expected = [0, 16, 4, 4, 4, 8, 8, 8][n];
            assert_eq!(suanpai.paijia(tile(&format!("z{n}"))), expected);
        }
    }

    #[test]
    fn paijia_after_the_deal() {
        let mut table = table_with("m233p055s778z1123");
        table.feed(&kaigang("z1"));
        let suanpai = table.suanpai();
        assert_eq!(
            paijia_all(&suanpai, 'm'),
            [38, 8, 9, 17, 17, 19, 21, 21, 16, 12]
        );
        assert_eq!(
            paijia_all(&suanpai, 'p'),
            [34, 12, 16, 17, 14, 17, 14, 17, 16, 12]
        );
        assert_eq!(
            paijia_all(&suanpai, 's'),
            [38, 12, 16, 21, 21, 19, 17, 17, 9, 8]
        );
        for n in 1..=7 {
            let expected = [0, 0, 48, 3, 4, 8, 8, 8][n];
            assert_eq!(suanpai.paijia(tile(&format!("z{n}"))), expected);
        }
    }

    fn danger(table: &Table, s: &str) -> u32 {
        table.suanpai().suan_weixian(tile(s), OTHER)
    }

    #[test]
    fn a_tile_the_seat_has_discarded_is_safe() {
        let mut table = table();
        table.feed(&dapai(OTHER, "z1", DiscardKind::Normal));
        assert_eq!(danger(&table, "z1"), 0);
    }

    #[test]
    fn an_honor_gets_safer_as_it_is_seen() {
        let mut table = table();
        table.feed(&dapai(OTHER, "z1", DiscardKind::Normal));
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(danger(&table, "z2"));
            table.feed(&dapai(Wind::West, "z2", DiscardKind::Normal));
        }
        assert_eq!(seen, [3, 3, 2, 1]);
        assert_eq!(danger(&table, "z2"), 0);
    }

    #[test]
    fn a_number_with_no_suji_is_dangerous_by_its_position() {
        let table = table();
        for (s, expected) in [
            ("m1", 6),
            ("m9", 6),
            ("m2", 8),
            ("m8", 8),
            ("m3", 8),
            ("m7", 8),
            ("m4", 12),
            ("m5", 12),
            ("m6", 12),
        ] {
            assert_eq!(danger(&table, s), expected, "{s}");
        }
    }

    #[test]
    fn a_number_with_suji_is_safer() {
        let mut table = table();
        for (discard, checks) in [
            ("m4", vec![("m1", 3)]),
            ("m6", vec![("m9", 3)]),
            ("m5", vec![("m2", 4), ("m8", 4)]),
            ("m6", vec![("m3", 5), ("m7", 5)]),
        ] {
            table.feed(&dapai(OTHER, discard, DiscardKind::Normal));
            for (s, expected) in checks {
                assert_eq!(danger(&table, s), expected, "{s} after {discard}");
            }
        }
    }

    #[test]
    fn the_middle_numbers_count_the_suji_on_both_sides() {
        let mut table = table();
        for (discard, s, expected) in [
            ("p1", "p4", 8),
            ("p2", "p5", 8),
            ("p3", "p6", 8),
            ("p7", "p4", 4),
            ("p8", "p0", 4),
            ("p9", "p6", 4),
        ] {
            table.feed(&dapai(OTHER, discard, DiscardKind::Normal));
            assert_eq!(danger(&table, s), expected, "{s} after {discard}");
        }
    }

    #[test]
    fn a_lizhi_seat_is_safe_on_every_tile_discarded_after_the_declaration() {
        let mut table = table();
        table.feed(&dapai(OTHER, "m1", DiscardKind::Lizhi));
        table.feed(&dapai(Wind::West, "p5", DiscardKind::Normal));
        assert_eq!(danger(&table, "p0"), 0);
        assert_eq!(table.suanpai().suan_weixian(tile("p5"), Wind::North), 12);
    }

    #[test]
    fn a_discard_before_the_lizhi_is_not_safe_against_it() {
        let mut table = table();
        table.feed(&dapai(Wind::West, "p5", DiscardKind::Normal));
        table.feed(&dapai(OTHER, "m1", DiscardKind::Lizhi));
        assert_eq!(danger(&table, "p5"), 12);
    }

    #[test]
    fn the_own_lizhi_does_not_make_later_discards_safe_against_the_own_seat() {
        let mut table = table();
        table.feed(&zimo(OWN, Some("m1")));
        table.feed(&testing::dapai(
            OWN,
            "m1",
            DiscardFrom::Drawn,
            DiscardKind::Lizhi,
        ));
        table.feed(&dapai(Wind::West, "p5", DiscardKind::Normal));
        assert_eq!(table.suanpai().suan_weixian(tile("p5"), OWN), 12);
    }
}
