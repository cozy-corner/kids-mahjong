use super::{Strategy, after_dapai, lizhi_seats};
use crate::fulou::{Fulou, FulouMianzi, Gang, NFulou, Relative};
use crate::hule::Hule;
use crate::pai::{NPai, Pai, PaiKind, Suit, Zipai};
use crate::player::Player;
use crate::seat::Feng;
use crate::shoupai::{
    Dapai, DapaiKind, PaiCounts, Shoupai, ShoupaiCounts, ShoupaiView, WaitingZimo, fulou_shoupai,
    gang_shoupai,
};
use crate::suanpai::SuanPai;
use crate::xiangting::{Xiangting, xiangting, xiangting_counts};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum HupaiXiangting {
    Finite(Xiangting),
    Infinity,
}

impl HupaiXiangting {
    fn finite(n: i8) -> HupaiXiangting {
        HupaiXiangting::Finite(Xiangting::new(n).expect("向聴数の範囲"))
    }
}

struct Shape {
    counts: PaiCounts,
    fulou: Vec<Fulou>,
    n_fulou: NFulou,
    after_fulou: bool,
}

impl Shape {
    fn of(shoupai: &impl ShoupaiView) -> Shape {
        Shape {
            counts: *shoupai.kind_counts(),
            fulou: shoupai.fulou_list(),
            n_fulou: shoupai.n_fulou(),
            after_fulou: shoupai.is_after_fulou(),
        }
    }

    fn is_menqian(&self) -> bool {
        self.fulou
            .iter()
            .all(|fulou| matches!(fulou, Fulou::Angang(_)))
    }

    fn xiangting(&self) -> Xiangting {
        xiangting_counts(&self.counts, self.n_fulou, self.after_fulou)
    }

    fn with(&self, edit: impl FnOnce(&mut PaiCounts)) -> Shape {
        let mut counts = self.counts;
        edit(&mut counts);
        Shape {
            counts,
            fulou: self.fulou.clone(),
            ..*self
        }
    }
}

fn fulou_kinds(fulou: &Fulou) -> impl Iterator<Item = PaiKind> {
    fulou.pai().into_iter().map(|pai| pai.kind())
}

fn n_tingpai(count: NPai) -> NPai {
    count
        .checked_add(NPai::ONE)
        .expect("引く牌は手の内に4枚ない")
}

fn xiangting_menqian(shape: &Shape) -> HupaiXiangting {
    if shape.is_menqian() {
        HupaiXiangting::Finite(shape.xiangting())
    } else {
        HupaiXiangting::Infinity
    }
}

fn xiangting_duanyao(player: &Player, shape: &Shape) -> HupaiXiangting {
    if !player.rule().open_duanyao && !shape.is_menqian() {
        return HupaiXiangting::Infinity;
    }
    if shape
        .fulou
        .iter()
        .any(|fulou| fulou_kinds(fulou).any(PaiKind::is_yaojiu))
    {
        return HupaiXiangting::Infinity;
    }
    let tanyao = shape.with(|counts| {
        for kind in PaiKind::all().filter(|kind| kind.is_yaojiu()) {
            counts[kind] = NPai::ZERO;
        }
    });
    HupaiXiangting::Finite(tanyao.xiangting())
}

fn xiangting_duidui(shape: &Shape) -> HupaiXiangting {
    if shape
        .fulou
        .iter()
        .any(|fulou| matches!(fulou, Fulou::Chi(_)))
    {
        return HupaiXiangting::Infinity;
    }
    let mut n_kezi = i8::try_from(shape.fulou.len()).expect("副露は4つまで");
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
    HupaiXiangting::finite(8 - n_kezi * 2 - n_duizi)
}

fn xiangting_yise(shape: &Shape, suit: Suit) -> HupaiXiangting {
    let in_suit = |kind: PaiKind| match kind {
        PaiKind::Shupai(s, _) => s == suit,
        PaiKind::Zipai(_) => true,
    };
    if shape
        .fulou
        .iter()
        .any(|fulou| !fulou_kinds(fulou).all(in_suit))
    {
        return HupaiXiangting::Infinity;
    }
    let yise = shape.with(|counts| {
        for kind in PaiKind::all().filter(|&kind| !in_suit(kind)) {
            counts[kind] = NPai::ZERO;
        }
    });
    HupaiXiangting::Finite(yise.xiangting())
}

fn xiangting_fanpai(
    suanpai: &SuanPai,
    shape: &Shape,
    zhuangfeng: Feng,
    menfeng: Feng,
) -> HupaiXiangting {
    let mut n_fanpai = 0;
    let mut back = None;
    let fanpai = [
        zhuangfeng.zipai(),
        menfeng.zipai(),
        Zipai::White,
        Zipai::Green,
        Zipai::Red,
    ];
    for zipai in fanpai {
        let kind = PaiKind::Zipai(zipai);
        match shape.counts[kind].get() {
            3.. => n_fanpai += 1,
            2 if suanpai.paishu(kind) > 0 => back = Some(kind),
            _ => {}
        }
        n_fanpai += shape
            .fulou
            .iter()
            .filter(|fulou| fulou_kinds(fulou).next() == Some(kind))
            .count();
    }
    if n_fanpai > 0 {
        return HupaiXiangting::Finite(shape.xiangting());
    }
    match back {
        Some(kind) => {
            let triplet = shape.with(|counts| {
                counts[kind] = NPai::new(3).expect("3枚");
            });
            let n = triplet.xiangting().get() + 1;
            HupaiXiangting::finite(n)
        }
        None => HupaiXiangting::Infinity,
    }
}

/// 思考ルーチン 0201。
#[derive(Debug, Clone, Default)]
pub struct Player0201;

impl Player0201 {
    /// 作る。
    pub fn new() -> Player0201 {
        Player0201
    }

    fn xiangting(&self, player: &Player, suanpai: &SuanPai, shape: &Shape) -> HupaiXiangting {
        let zhuangfeng = player.model().round().zhuangfeng;
        let menfeng = player.menfeng();
        [
            xiangting_menqian(shape),
            xiangting_fanpai(suanpai, shape, zhuangfeng, menfeng),
            xiangting_duanyao(player, shape),
            xiangting_duidui(shape),
            xiangting_yise(shape, Suit::Man),
            xiangting_yise(shape, Suit::Pin),
            xiangting_yise(shape, Suit::Sou),
        ]
        .into_iter()
        .fold(HupaiXiangting::Infinity, HupaiXiangting::min)
    }

    fn tingpai(&self, player: &Player, suanpai: &SuanPai, shoupai: &WaitingZimo) -> Vec<PaiKind> {
        let shape = Shape::of(shoupai);
        let n = self.xiangting(player, suanpai, &shape);
        PaiKind::all()
            .filter(|&kind| shape.counts[kind].get() < 4)
            .filter(|&kind| {
                let zimo = Shape {
                    after_fulou: false,
                    ..shape.with(|counts| counts[kind] = n_tingpai(counts[kind]))
                };
                self.xiangting(player, suanpai, &zimo) < n
            })
            .collect()
    }
}

impl Strategy for Player0201 {
    fn select_hule(&self, player: &Player, hule_kind: Hule) -> bool {
        player.allow_hule(player.shoupai(), hule_kind)
    }

    fn select_pingju(&self, player: &Player) -> bool {
        let shoupai = player.shoupai();
        xiangting(shoupai).get() >= 4 && player.allow_pingju(shoupai)
    }

    fn select_fulou(&self, player: &Player, pai: Pai, from: Relative) -> Option<FulouMianzi> {
        let shoupai = player.shoupai();
        let Shoupai::WaitingZimo(waiting) = shoupai else {
            return None;
        };
        let suanpai = SuanPai::new(player);
        let n = self.xiangting(player, &suanpai, &Shape::of(shoupai));
        if !lizhi_seats(player).is_empty() && n > HupaiXiangting::finite(1) {
            return None;
        }

        for gang in player
            .get_daminggang_mianzi(shoupai, pai, from)
            .unwrap_or_default()
        {
            let fulou = FulouMianzi::Daminggang(gang);
            if self.xiangting(
                player,
                &suanpai,
                &Shape::of(&fulou_shoupai(waiting.clone(), fulou)),
            ) == n
            {
                return Some(fulou);
            }
        }

        if n == HupaiXiangting::finite(0) {
            return None;
        }
        let pengs = player
            .get_peng_mianzi(shoupai, pai, from)
            .unwrap_or_default();
        let chis = player
            .get_chi_mianzi(shoupai, pai, from)
            .unwrap_or_default();
        pengs
            .into_iter()
            .map(FulouMianzi::Peng)
            .chain(chis.into_iter().map(FulouMianzi::Chi))
            .find(|&fulou| {
                self.xiangting(
                    player,
                    &suanpai,
                    &Shape::of(&fulou_shoupai(waiting.clone(), fulou)),
                ) < n
            })
    }

    fn select_gang(&self, player: &Player) -> Option<Gang> {
        let shoupai = player.shoupai();
        let Shoupai::AfterZimo(zimo) = shoupai else {
            return None;
        };
        let suanpai = SuanPai::new(player);
        let n = self.xiangting(player, &suanpai, &Shape::of(shoupai));
        if !lizhi_seats(player).is_empty() && n > HupaiXiangting::finite(0) {
            return None;
        }
        player
            .get_gang_mianzi(shoupai)
            .unwrap_or_default()
            .into_iter()
            .find(|&gang| {
                self.xiangting(
                    player,
                    &suanpai,
                    &Shape::of(&gang_shoupai(zimo.clone(), gang)),
                ) == n
            })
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

        let n = self.xiangting(player, &suanpai, &Shape::of(shoupai));
        let mut dapai = None;
        let mut max = 0.0;
        for &p in &candidates {
            dapai.get_or_insert(p);
            let after = after_dapai(shoupai, p);
            if self.xiangting(player, &suanpai, &Shape::of(&after)) > n {
                continue;
            }
            let mut x = 1.0 - f64::from(suanpai.paijia(p.pai)) / 100.0;
            for kind in self.tingpai(player, &suanpai, &after) {
                x += f64::from(suanpai.paishu(kind));
            }
            if x >= max {
                max = x;
                dapai = Some(p);
            }
        }
        let mut dapai = dapai.expect("打牌の候補がある");

        if let Some(anquan) = anquan
            && (n > HupaiXiangting::finite(1)
                || n == HupaiXiangting::finite(1) && weixian(dapai.pai) > 5)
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
    use crate::message::testing::{self, fulou_mianzi, gang_of, pai, zimo};
    use crate::rule::Rule;
    use crate::shoupai::DapaiFrom;

    const OWN: Feng = Feng::East;

    struct Table {
        player: Player,
        cpu: Player0201,
    }

    impl Table {
        fn new(own_shoupai: &str) -> Table {
            Table::with(Rule::default(), own_shoupai, "m1")
        }

        fn with(rule: Rule, own_shoupai: &str, baopai: &str) -> Table {
            let Message::Kaiju(kaiju) = testing::kaiju(rule) else {
                unreachable!()
            };
            let mut table = Table {
                player: Player::new(&kaiju),
                cpu: Player0201::new(),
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

        fn xiangting(&self, notation: &str) -> HupaiXiangting {
            let shoupai = Shoupai::from_notation(notation).unwrap();
            self.cpu.xiangting(
                &self.player,
                &SuanPai::new(&self.player),
                &Shape::of(&shoupai),
            )
        }

        fn tingpai(&self, notation: &str) -> Vec<PaiKind> {
            let Shoupai::WaitingZimo(shoupai) = Shoupai::from_notation(notation).unwrap() else {
                panic!("ツモ待ちの手牌でない: {notation}");
            };
            self.cpu
                .tingpai(&self.player, &SuanPai::new(&self.player), &shoupai)
        }

        fn select_fulou(&self, menfeng: Feng, s: &str) -> Option<FulouMianzi> {
            let from = OWN.relative_to(menfeng).unwrap();
            self.cpu.select_fulou(&self.player, pai(s), from)
        }
    }

    fn shouqie_dapai(s: &str) -> (Dapai, DapaiKind) {
        (
            Dapai {
                pai: pai(s),
                from: DapaiFrom::Shouqie,
            },
            DapaiKind::Normal,
        )
    }

    fn kinds(paistr: &[&str]) -> Vec<PaiKind> {
        paistr.iter().map(|s| pai(s).kind()).collect()
    }

    fn rong(s: &str, from: Relative) -> Rong {
        Rong { pai: pai(s), from }
    }

    fn infinity() -> HupaiXiangting {
        HupaiXiangting::Infinity
    }

    fn finite(n: i8) -> HupaiXiangting {
        HupaiXiangting::finite(n)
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
        let hule_kind = Hule::Rong(rong("z1", Relative::Next));
        assert!(table.cpu.select_hule(&table.player, hule_kind));
    }

    #[test]
    fn select_hule_by_qianggang() {
        let table = Table::new("m13p456s789z11,z222=");
        let hule_kind = Hule::Qianggang(rong("m2", Relative::Next));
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
    fn select_fulou_when_it_advances_with_a_hupai() {
        let mut table = Table::new("m123p456s58z11234");
        table.dapai(Feng::West, "z1", DapaiKind::Normal);
        assert_eq!(
            table.select_fulou(Feng::West, "z1"),
            Some(fulou_mianzi("z111="))
        );
    }

    #[test]
    fn select_fulou_not_without_a_hupai() {
        let mut table = Table::new("m123p456s78z11223");
        table.dapai(Feng::West, "z2", DapaiKind::Normal);
        assert_eq!(table.select_fulou(Feng::West, "z2"), None);
    }

    #[test]
    fn select_fulou_daminggang_when_the_shanten_stays() {
        let mut table = Table::new("m123p456s58z11123");
        table.dapai(Feng::West, "z1", DapaiKind::Normal);
        assert_eq!(
            table.select_fulou(Feng::West, "z1"),
            Some(fulou_mianzi("z1111="))
        );
    }

    #[test]
    fn select_fulou_not_daminggang_without_a_hupai() {
        let mut table = Table::new("m123p456s58z12223");
        table.dapai(Feng::West, "z2", DapaiKind::Normal);
        assert_eq!(table.select_fulou(Feng::West, "z2"), None);
    }

    #[test]
    fn select_fulou_not_against_a_lizhi_when_two_shanten_or_more() {
        let mut table = Table::new("m123p456s58z11234");
        table.dapai(Feng::West, "z1", DapaiKind::Lizhi);
        assert_eq!(table.select_fulou(Feng::West, "z1"), None);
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
    fn select_gang_not_against_a_lizhi_when_not_tenpai() {
        let mut table = Table::new("m123p456s578z1222");
        table.dapai(Feng::West, "z1", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(table.cpu.select_gang(&table.player), None);
    }

    #[test]
    fn select_dapai_the_rightmost_of_the_most_waits() {
        let table = Table {
            ..Table::with(Rule::default(), "m26789p24s2449z57", "z5")
        };
        let mut table = table;
        table.zimo("m4");
        assert_eq!(table.cpu.select_dapai(&table.player), shouqie_dapai("z5"));
    }

    #[test]
    fn select_dapai_the_cheaper_tile_among_equals() {
        let mut table = Table::with(Rule::default(), "m188p3346789s113", "z2");
        table.zimo("m0");
        assert_eq!(table.cpu.select_dapai(&table.player), shouqie_dapai("m1"));
    }

    #[test]
    fn select_dapai_folds_against_a_lizhi_when_two_shanten_or_more() {
        let mut table = Table::new("m23p456s578z11223");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z4");
        assert_eq!(table.cpu.select_dapai(&table.player), shouqie_dapai("p5"));
    }

    #[test]
    fn select_dapai_pushes_a_safe_enough_tile_when_one_shanten() {
        let mut table = Table::new("m123p456s578z1122");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z4");
        let (dapai, kind) = table.cpu.select_dapai(&table.player);
        assert_eq!(
            (dapai.pai, dapai.from, kind),
            (pai("z4"), DapaiFrom::Moqie, DapaiKind::Normal)
        );
    }

    #[test]
    fn select_dapai_does_not_push_a_dangerous_tile_when_one_shanten() {
        let mut table = Table::new("m1123p456s578z112");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(table.cpu.select_dapai(&table.player), shouqie_dapai("p5"));
    }

    #[test]
    fn select_dapai_declares_lizhi_when_tenpai_against_a_lizhi() {
        let mut table = Table::new("m123p456s5789z112");
        table.dapai(Feng::North, "p5", DapaiKind::Lizhi);
        table.zimo("z2");
        assert_eq!(
            table.cpu.select_dapai(&table.player),
            (
                Dapai {
                    pai: pai("s5"),
                    from: DapaiFrom::Shouqie
                },
                DapaiKind::Lizhi
            )
        );
    }

    #[test]
    fn select_dapai_always_declares_lizhi_when_it_can() {
        let table = Table::after_zimo("m123p456s789z1223", "z3");
        let (_, kind) = table.cpu.select_dapai(&table.player);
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

    #[test]
    fn xiangting_is_infinity_for_an_open_shoupai_without_a_hupai() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("s789z44333,m123-,p456-"), infinity());
    }

    #[test]
    fn xiangting_of_a_fanpai_fulou() {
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
    fn xiangting_of_a_complete_shoupai_right_after_fulou() {
        let table = Table::new("m123p456s789z1123");
        assert_eq!(table.xiangting("m123p456s789z22,z111=,"), finite(0));
        assert_eq!(table.xiangting("m234p567s22,m678-,p345-,"), finite(0));
    }

    #[test]
    fn xiangting_without_open_tanyao() {
        let rule = Rule {
            open_duanyao: false,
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
    fn tingpai_of_an_open_shoupai_without_a_hupai_is_empty() {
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
