//! 牌数の把握。見えている牌から、残りの枚数・牌の価値・捨て牌の危険度を数える。

use crate::hand::{DiscardKind, TileCounts};
use crate::meld::{Call, Kan};
use crate::message::{Dapai, Fulou, Gang, Message, Qipai, Zimo};
use crate::rule::Rule;
use crate::seat::{Seats, Wind};
use crate::tile::{KIND_COUNT, Rank, Suit, Tile, TileCount, TileKind};

fn suit_index(suit: Suit) -> usize {
    match suit {
        Suit::Man => 0,
        Suit::Pin => 1,
        Suit::Sou => 2,
    }
}

fn number(suit: Suit, n: i32) -> Option<TileKind> {
    let rank = u8::try_from(n).ok().and_then(Rank::new)?;
    Some(TileKind::Number(suit, rank))
}

/// 牌数の把握。自席から見えた牌を数えて、牌の残り枚数・価値・捨て牌の危険度を求める。
#[derive(Debug, Clone)]
pub struct SuanPai {
    hongpai: [TileCount; 3],
    paishu: TileCounts,
    reds: [TileCount; 3],
    zhuangfeng: Wind,
    menfeng: Wind,
    baopai: Vec<TileKind>,
    dapai: Seats<[bool; KIND_COUNT]>,
    lizhi: Seats<bool>,
    last_dapai: Option<Tile>,
}

impl SuanPai {
    /// 牌が1枚も見えていない状態で作る。赤5の枚数は `rule` に従う。
    pub fn new(rule: &Rule) -> SuanPai {
        let red_tiles = rule.red_tiles;
        SuanPai::from_hongpai([red_tiles.man(), red_tiles.pin(), red_tiles.sou()])
    }

    fn from_hongpai(hongpai: [TileCount; 3]) -> SuanPai {
        let mut paishu = TileCounts::new();
        for kind in TileKind::all() {
            paishu[kind] = TileCount::new(4).expect("4枚");
        }
        SuanPai {
            hongpai,
            paishu,
            reds: hongpai,
            zhuangfeng: Wind::East,
            menfeng: Wind::East,
            baopai: Vec::new(),
            dapai: Seats::from_fn(|| [false; KIND_COUNT]),
            lizhi: Seats::from_fn(|| false),
            last_dapai: None,
        }
    }

    /// 通知を反映する。`seat` は自席の門風。配牌は、それまでに数えた牌を捨てて数え直す。
    pub fn on_message(&mut self, message: &Message, seat: Wind) {
        self.menfeng = seat;
        match message {
            Message::Qipai(qipai) => self.qipai(qipai),
            Message::Zimo(zimo) | Message::Gangzimo(zimo) => self.zimo(zimo),
            Message::Dapai(dapai) => self.dapai(dapai),
            Message::Fulou(fulou) => self.fulou(fulou),
            Message::Gang(gang) => self.gang(gang),
            Message::Kaigang(kaigang) => {
                self.baopai.push(kaigang.baopai.kind());
                self.decrease(kaigang.baopai);
            }
            Message::Kaiju(_) | Message::Hule(_) | Message::Pingju(_) | Message::Jieju(_) => {}
        }
    }

    fn decrease(&mut self, tile: Tile) {
        let kind = tile.kind();
        self.paishu[kind] = self.paishu[kind]
            .checked_sub(TileCount::ONE)
            .expect("見えた牌は4枚まで");
        if let (true, TileKind::Number(suit, _)) = (tile.is_red(), kind) {
            let reds = &mut self.reds[suit_index(suit)];
            *reds = reds
                .checked_sub(TileCount::ONE)
                .expect("見えた赤牌は牌山の枚数まで");
        }
    }

    fn qipai(&mut self, qipai: &Qipai) {
        let mut fresh = SuanPai::from_hongpai(self.hongpai);
        fresh.zhuangfeng = qipai.round.zhuangfeng;
        fresh.menfeng = self.menfeng;
        fresh.baopai = vec![qipai.baopai.kind()];
        *self = fresh;
        self.decrease(qipai.baopai);
        for tile in qipai.shoupai.concealed_tiles() {
            self.decrease(tile);
        }
        for meld in qipai.shoupai.melds() {
            for &tile in meld.tiles().as_slice() {
                self.decrease(tile);
            }
        }
    }

    fn zimo(&mut self, zimo: &Zimo) {
        if let Some(tile) = zimo.tile {
            self.decrease(tile);
        }
    }

    fn dapai(&mut self, dapai: &Dapai) {
        let tile = dapai.discard.tile;
        if dapai.menfeng != self.menfeng {
            self.decrease(tile);
            if dapai.kind == DiscardKind::Riichi {
                self.lizhi[dapai.menfeng] = true;
            }
        }
        self.last_dapai = Some(tile);
        let slot = TileCounts::slot(tile.kind());
        self.dapai[dapai.menfeng][slot] = true;
        for wind in Wind::ALL {
            if self.lizhi[wind] {
                self.dapai[wind][slot] = true;
            }
        }
    }

    fn fulou(&mut self, fulou: &Fulou) {
        if fulou.menfeng == self.menfeng {
            return;
        }
        match fulou.meld {
            Call::Chi(chi) => {
                for tile in chi.own() {
                    self.decrease(tile.into());
                }
            }
            Call::Pon(pon) => {
                let called = self.last_dapai.expect("副露の前に打牌がある");
                let mut tiles = pon.tiles().to_vec();
                let index = tiles
                    .iter()
                    .position(|&tile| tile == called)
                    .expect("鳴かれた牌が副露に含まれる");
                tiles.remove(index);
                for tile in tiles {
                    self.decrease(tile);
                }
            }
            Call::Daiminkan(kan) => {
                for tile in kan.own() {
                    self.decrease(tile);
                }
            }
        }
    }

    fn gang(&mut self, gang: &Gang) {
        if gang.menfeng == self.menfeng {
            return;
        }
        match gang.meld {
            Kan::Ankan(ankan) => {
                for tile in ankan.tiles() {
                    self.decrease(tile);
                }
            }
            Kan::Kakan(kakan) => self.decrease(kakan.added()),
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
        number(suit, n).map_or(0, |kind| u32::from(self.paishu(kind)))
    }

    /// 牌 `tile` の価値。待ちになりやすい牌ほど大きく、ドラや役牌に関わる牌ほど大きい。
    pub fn paijia(&self, tile: Tile) -> u32 {
        let kind = tile.kind();
        let value = match kind {
            TileKind::Honor(honor) => {
                let mut value = u32::from(self.paishu(kind)) * self.weight(Some(kind));
                if honor == self.zhuangfeng.honor() {
                    value *= 2;
                }
                if honor == self.menfeng.honor() {
                    value *= 2;
                }
                if honor.is_dragon() {
                    value *= 2;
                }
                value
            }
            TileKind::Number(suit, rank) => self.number_paijia(tile, suit, i32::from(rank.get())),
        };
        value * self.weight(Some(kind))
    }

    fn number_paijia(&self, tile: Tile, suit: Suit, n: i32) -> u32 {
        let count = |i: i32| self.remaining(suit, i);
        let left = count(n - 2).min(count(n - 1));
        let center = count(n - 1).min(count(n + 1));
        let right = count(n + 1).min(count(n + 2));
        let n_pai = [left, left.max(center), count(n), center.max(right), right];
        let weight = |i: i32| self.weight(number(suit, i));
        let mut value: u32 = (0..5).map(|i| n_pai[i] * weight(n - 2 + i as i32)).sum();
        let red = u32::from(self.reds[suit_index(suit)].get());
        if (3..=7).contains(&n) {
            value += red.min(n_pai[(7 - n) as usize]) * weight(5);
        }
        if tile.is_red() {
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
        let TileKind::Number(suit, rank) = kind else {
            return u32::from(self.paishu(kind).min(3));
        };
        let n = i32::from(rank.get());
        let suji = |m: i32| discarded(number(suit, m));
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
    use crate::hand::testing::waiting_zimo;
    use crate::hand::{Discard, DiscardFrom};
    use crate::hule::Deposits;
    use crate::meld::Meld;
    use crate::message::Kaigang;
    use crate::rule::RedTiles;
    use crate::seating::{Jushu, Round};

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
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

    fn reds(m: u8, p: u8, s: u8) -> Rule {
        let count = |n| TileCount::new(n).unwrap();
        Rule {
            red_tiles: RedTiles::new(count(m), count(p), count(s)),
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
            counts[0] = suanpai.reds[suit_index(suit_of(suit))].get();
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

    fn qipai(zhuangfeng: Wind, baopai: &str, own_hand: &str) -> Message {
        Message::Qipai(Qipai {
            round: Round {
                zhuangfeng,
                jushu: Jushu::ALL[0],
                deposits: Deposits::default(),
            },
            defen: Seats::from([25000; 4]),
            baopai: tile(baopai),
            shoupai: waiting_zimo(own_hand),
        })
    }

    fn zimo(menfeng: Wind, drawn: Option<&str>) -> Message {
        Message::Zimo(Zimo {
            menfeng,
            tile: drawn.map(tile),
        })
    }

    fn dapai(menfeng: Wind, s: &str, kind: DiscardKind) -> Message {
        Message::Dapai(Dapai {
            menfeng,
            discard: Discard {
                tile: tile(s),
                from: DiscardFrom::Hand,
            },
            kind,
        })
    }

    fn fulou(menfeng: Wind, meld: &str) -> Message {
        Message::Fulou(Fulou {
            menfeng,
            meld: call(meld),
        })
    }

    fn gang(menfeng: Wind, meld: &str) -> Message {
        Message::Gang(Gang {
            menfeng,
            meld: kan(meld),
        })
    }

    fn kaigang(baopai: &str) -> Message {
        Message::Kaigang(Kaigang {
            baopai: tile(baopai),
        })
    }

    const OWN: Wind = Wind::East;
    const OTHER: Wind = Wind::South;

    /// ドラ表示牌 `z1` だけが見えている卓。
    fn table() -> SuanPai {
        let mut suanpai = SuanPai::new(&Rule::default());
        suanpai.on_message(&kaigang("z1"), OWN);
        suanpai
    }

    #[test]
    fn new_counts_four_of_each_kind_and_the_red_fives_of_the_rule() {
        let suanpai = SuanPai::new(&reds(1, 2, 3));
        assert_eq!(counts(&suanpai, 'm'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [2, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [3, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(honors(&suanpai), [0, 4, 4, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn qipai_counts_the_indicator_and_the_own_hand() {
        let mut suanpai = SuanPai::new(&Rule::default());
        suanpai.on_message(&qipai(Wind::South, "m1", "m123p406s789z1122"), Wind::West);
        assert_eq!(suanpai.zhuangfeng, Wind::South);
        assert_eq!(suanpai.menfeng, Wind::West);
        assert_eq!(suanpai.baopai, [tile("m1").kind()]);
        assert_eq!(counts(&suanpai, 'm'), [1, 2, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 4, 3, 3, 3, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [1, 4, 4, 4, 4, 4, 4, 3, 3, 3]);
        assert_eq!(honors(&suanpai), [0, 2, 2, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn qipai_counts_a_hand_with_melds() {
        let mut suanpai = SuanPai::new(&Rule::default());
        suanpai.on_message(&qipai(Wind::South, "m1", "p406s789z1122,m12-3"), Wind::West);
        assert_eq!(counts(&suanpai, 'm'), [1, 2, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 4, 3, 3, 3, 4, 4, 4]);
        assert_eq!(counts(&suanpai, 's'), [1, 4, 4, 4, 4, 4, 4, 3, 3, 3]);
        assert_eq!(honors(&suanpai), [0, 2, 2, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn a_new_deal_starts_the_count_over() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(OTHER, "m1", DiscardKind::Riichi), OWN);
        suanpai.on_message(&qipai(Wind::East, "z2", "m123p456s789z1234"), OWN);
        assert_eq!(counts(&suanpai, 'm'), [1, 3, 3, 3, 4, 4, 4, 4, 4, 4]);
        assert_eq!(suanpai.suan_weixian(tile("m1"), OTHER), 6);
    }

    #[test]
    fn the_own_draw_is_counted_and_another_seats_is_not() {
        let mut suanpai = table();
        suanpai.on_message(&zimo(OWN, Some("m0")), OWN);
        assert_eq!(counts(&suanpai, 'm'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);

        let mut suanpai = table();
        suanpai.on_message(&zimo(OTHER, None), OWN);
        assert_eq!(counts(&suanpai, 'm'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);
    }

    #[test]
    fn a_rinshan_draw_is_counted_like_a_draw() {
        let mut suanpai = table();
        let Message::Zimo(drawn) = zimo(OWN, Some("m0")) else {
            unreachable!()
        };
        suanpai.on_message(&Message::Gangzimo(drawn), OWN);
        assert_eq!(counts(&suanpai, 'm'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);
    }

    #[test]
    fn only_another_seats_discard_is_counted() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(OWN, "m0", DiscardKind::Normal), OWN);
        assert_eq!(counts(&suanpai, 'm'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);

        let mut suanpai = table();
        suanpai.on_message(&dapai(OTHER, "m0", DiscardKind::Normal), OWN);
        assert_eq!(counts(&suanpai, 'm'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);
    }

    #[test]
    fn another_seats_chi_counts_the_tiles_from_its_hand() {
        let mut suanpai = table();
        suanpai.on_message(&fulou(OWN, "p34-0"), OWN);
        assert_eq!(counts(&suanpai, 'p'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);

        let mut suanpai = table();
        suanpai.on_message(&fulou(OTHER, "p34-0"), OWN);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 3, 4, 3, 4, 4, 4, 4]);
    }

    #[test]
    fn another_seats_pon_counts_the_two_tiles_besides_the_discard() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(Wind::West, "p0", DiscardKind::Normal), OWN);
        suanpai.on_message(&fulou(OTHER, "p505="), OWN);
        assert_eq!(counts(&suanpai, 'p'), [0, 4, 4, 4, 4, 1, 4, 4, 4, 4]);
    }

    #[test]
    fn another_seats_daiminkan_counts_the_three_tiles_from_its_hand() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(Wind::West, "s5", DiscardKind::Normal), OWN);
        suanpai.on_message(&fulou(OTHER, "s5505="), OWN);
        assert_eq!(counts(&suanpai, 's'), [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]);
    }

    #[test]
    fn another_seats_kan_counts_what_is_new_to_us() {
        let mut suanpai = table();
        suanpai.on_message(&gang(OWN, "s5550"), OWN);
        assert_eq!(counts(&suanpai, 's'), [1, 4, 4, 4, 4, 4, 4, 4, 4, 4]);

        let mut suanpai = table();
        suanpai.on_message(&gang(OTHER, "s5550"), OWN);
        assert_eq!(counts(&suanpai, 's'), [0, 4, 4, 4, 4, 0, 4, 4, 4, 4]);

        let mut suanpai = table();
        suanpai.on_message(&gang(OTHER, "s555+0"), OWN);
        assert_eq!(counts(&suanpai, 's'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);
    }

    #[test]
    fn a_new_indicator_is_added_and_counted() {
        let mut suanpai = table();
        suanpai.on_message(&kaigang("s0"), OWN);
        assert_eq!(suanpai.baopai, [tile("z1").kind(), tile("s0").kind()]);
        assert_eq!(counts(&suanpai, 's'), [0, 4, 4, 4, 4, 3, 4, 4, 4, 4]);
    }

    fn paijia_all(suanpai: &SuanPai, suit: char) -> [u32; 10] {
        std::array::from_fn(|n| suanpai.paijia(tile(&format!("{suit}{n}"))))
    }

    #[test]
    fn paijia_at_the_start() {
        let suanpai = SuanPai::new(&reds(0, 1, 2));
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
        let mut suanpai = SuanPai::new(&Rule::default());
        suanpai.on_message(&qipai(Wind::East, "z1", "m233p055s778z1123"), OWN);
        suanpai.on_message(&kaigang("z1"), OWN);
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

    fn danger(suanpai: &SuanPai, s: &str) -> u32 {
        suanpai.suan_weixian(tile(s), OTHER)
    }

    #[test]
    fn a_tile_the_seat_has_discarded_is_safe() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(OTHER, "z1", DiscardKind::Normal), OWN);
        assert_eq!(danger(&suanpai, "z1"), 0);
    }

    #[test]
    fn an_honor_gets_safer_as_it_is_seen() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(OTHER, "z1", DiscardKind::Normal), OWN);
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(danger(&suanpai, "z2"));
            suanpai.on_message(&dapai(Wind::West, "z2", DiscardKind::Normal), OWN);
        }
        assert_eq!(seen, [3, 3, 2, 1]);
        assert_eq!(danger(&suanpai, "z2"), 0);
    }

    #[test]
    fn a_number_with_no_suji_is_dangerous_by_its_position() {
        let suanpai = table();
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
            assert_eq!(danger(&suanpai, s), expected, "{s}");
        }
    }

    #[test]
    fn a_number_with_suji_is_safer() {
        let mut suanpai = table();
        for (discard, checks) in [
            ("m4", vec![("m1", 3)]),
            ("m6", vec![("m9", 3)]),
            ("m5", vec![("m2", 4), ("m8", 4)]),
            ("m6", vec![("m3", 5), ("m7", 5)]),
        ] {
            suanpai.on_message(&dapai(OTHER, discard, DiscardKind::Normal), OWN);
            for (s, expected) in checks {
                assert_eq!(danger(&suanpai, s), expected, "{s} after {discard}");
            }
        }
    }

    #[test]
    fn the_middle_numbers_count_the_suji_on_both_sides() {
        let mut suanpai = table();
        for (discard, s, expected) in [
            ("p1", "p4", 8),
            ("p2", "p5", 8),
            ("p3", "p6", 8),
            ("p7", "p4", 4),
            ("p8", "p0", 4),
            ("p9", "p6", 4),
        ] {
            suanpai.on_message(&dapai(OTHER, discard, DiscardKind::Normal), OWN);
            assert_eq!(danger(&suanpai, s), expected, "{s} after {discard}");
        }
    }

    #[test]
    fn a_riichi_seat_is_safe_on_every_tile_discarded_after_the_declaration() {
        let mut suanpai = table();
        suanpai.on_message(&dapai(OTHER, "m1", DiscardKind::Riichi), OWN);
        suanpai.on_message(&dapai(Wind::West, "p5", DiscardKind::Normal), OWN);
        assert_eq!(danger(&suanpai, "p0"), 0);
        assert_eq!(suanpai.suan_weixian(tile("p5"), Wind::North), 12);
    }
}
