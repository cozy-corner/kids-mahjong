use super::mianzi::{Exposure, Group, Shape, Wait};
use super::param::Completion;
use crate::hand::HandBody;
use crate::meld::Meld;
use crate::rule::Rule;
use crate::seat::Wind;
use crate::tile::{Rank, Tile, TileKind};

const MAX_FU: u8 = 170;
const FU_BOUND: &str = "fu is at most 20 + 6 pair + 4 * 32 quads + 10 closed ron = 164";

/// 符。20〜170 の10の倍数か、七対子の25だけを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fu(u8);

impl Fu {
    pub(super) const SEVEN_PAIRS: Fu = Fu(25);

    /// `n` から符を作る。20〜170 の10の倍数でも25でもなければ `None`。
    pub fn new(n: u8) -> Option<Fu> {
        let rounded = n.is_multiple_of(10) && (20..=MAX_FU).contains(&n);
        (rounded || n == Fu::SEVEN_PAIRS.0).then_some(Fu(n))
    }

    /// 符を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hudi {
    pub(super) fu: Fu,
    pub(super) menqian: bool,
    pub(super) pinghu: bool,
}

fn pair_fu(kind: TileKind, round_wind: Wind, seat_wind: Wind, rule: &Rule) -> u8 {
    let TileKind::Honor(honor) = kind else {
        return 0;
    };
    let mut fu = 0;
    if honor == round_wind.honor() {
        fu += 2;
    }
    if honor == seat_wind.honor() {
        fu += 2;
    }
    if honor.is_dragon() {
        fu += 2;
    }
    if rule.double_wind_pair_two_fu && fu > 2 {
        2
    } else {
        fu
    }
}

/// 符の内訳の項目。`Ankezi`・`FulouKezi` は槓子も含む。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HudiItem {
    /// 副底。基本の20符。
    Fudi,
    /// 門前のロン。
    MenqianRong,
    /// ツモ。
    Zimo,
    /// 暗刻・暗槓。
    Ankezi,
    /// 明刻・明槓。
    FulouKezi,
    /// ロンで完成した刻子。
    RongKezi,
    /// 符のつく雀頭。
    Jiangpai,
    /// 連風牌の雀頭が4符のときの、場風の2符。
    Zhuangfeng,
    /// 連風牌の雀頭が4符のときの、自風の2符。
    Menfeng,
    /// 嵌張待ち。
    Kanzhang,
    /// 辺張待ち。
    Bianzhang,
    /// 単騎待ち。
    Danqi,
    /// 七対子。
    Qiduizi,
}

/// 符の内訳の1行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudiRow {
    item: HudiItem,
    fu: u8,
    tiles: Vec<Tile>,
    hulepai: Option<usize>,
    fulou: Option<Meld>,
    yaojiu: bool,
}

impl HudiRow {
    /// 項目。
    pub fn item(&self) -> HudiItem {
        self.item
    }

    /// この項目の符。
    pub fn fu(&self) -> u8 {
        self.fu
    }

    /// 数字順で、赤5は同じ数字の先。和了牌が同じ牌の中にあれば最後。牌を持たない項目は空。
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// 待ちの行と `RongKezi` の行で、和了牌が `tiles` の何番目か。
    pub fn hulepai(&self) -> Option<usize> {
        self.hulepai
    }

    /// 鳴いた組と暗槓の行の副露。手の内の組の行は `None`。
    pub fn fulou(&self) -> Option<Meld> {
        self.fulou
    }

    /// 刻子・槓子の行で、牌が幺九牌か。ほかの行は `false`。
    pub fn yaojiu(&self) -> bool {
        self.yaojiu
    }
}

/// 符の内訳。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudiList {
    rows: Vec<HudiRow>,
    total: u8,
    fu: Fu,
}

impl HudiList {
    /// 内訳の行。
    pub fn rows(&self) -> &[HudiRow] {
        &self.rows
    }

    /// 行の符の合計。切り上げる前の値。鳴いて符がないロンは20で、`fu` は30。
    pub fn total(&self) -> u8 {
        self.total
    }

    /// 切り上げた後の符。
    pub fn fu(&self) -> Fu {
        self.fu
    }

    pub(super) fn qiduizi() -> HudiList {
        let fu = Fu::SEVEN_PAIRS.get();
        HudiList {
            rows: vec![HudiRow {
                item: HudiItem::Qiduizi,
                fu,
                tiles: Vec::new(),
                hulepai: None,
                fulou: None,
                yaojiu: false,
            }],
            total: fu,
            fu: Fu::SEVEN_PAIRS,
        }
    }
}

/// 内訳の1項目と、その符を持つ面子の番号。
#[derive(Debug, Clone, Copy)]
pub(super) struct Part {
    item: HudiItem,
    fu: u8,
    mianzi: Option<usize>,
}

fn part(item: HudiItem, fu: u8, mianzi: Option<usize>) -> Part {
    Part { item, fu, mianzi }
}

fn sum(parts: &[Part]) -> u8 {
    parts.iter().map(|p| p.fu).sum()
}

pub(super) fn get_hudi(
    groups: &[Group],
    completion: Completion,
    round_wind: Wind,
    seat_wind: Wind,
    rule: &Rule,
) -> (Hudi, Vec<Part>) {
    let menqian = groups.iter().all(|g| g.exposure == Exposure::Concealed);
    let mut kezi = Vec::new();
    let mut jiangpai = Vec::new();
    let mut waits = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        match g.shape {
            Shape::Pair(kind) => {
                let fu = pair_fu(kind, round_wind, seat_wind, rule);
                // 4符になるのは、場風と自風が重なる牌だけ。
                if fu == 4 {
                    jiangpai.push(part(HudiItem::Zhuangfeng, 2, Some(i)));
                    jiangpai.push(part(HudiItem::Menfeng, 2, Some(i)));
                } else if fu > 0 {
                    jiangpai.push(part(HudiItem::Jiangpai, fu, Some(i)));
                }
                if g.wait.is_some() {
                    waits.push(part(HudiItem::Danqi, 2, Some(i)));
                }
            }
            Shape::Kezi(_) | Shape::Gangzi(_) => {
                let mut fu = 2;
                if g.shape.has_yaojiu() {
                    fu *= 2;
                }
                let item = if g.is_concealed_kezi(completion) {
                    fu *= 2;
                    HudiItem::Ankezi
                } else if g.exposure == Exposure::Open {
                    HudiItem::FulouKezi
                } else {
                    HudiItem::RongKezi
                };
                if matches!(g.shape, Shape::Gangzi(_)) {
                    fu *= 4;
                }
                kezi.push(part(item, fu, Some(i)));
            }
            Shape::Shunzi(..) => match g.wait {
                Some(Wait::Kanchan) => waits.push(part(HudiItem::Kanzhang, 2, Some(i))),
                Some(Wait::Penchan) => waits.push(part(HudiItem::Bianzhang, 2, Some(i))),
                _ => {}
            },
        }
    }
    let mut parts = vec![part(HudiItem::Fudi, 20, None)];
    parts.extend(kezi);
    parts.extend(jiangpai);
    parts.extend(waits);
    let pinghu = menqian && sum(&parts) == 20;
    let by_completion = match completion {
        Completion::Tsumo if !pinghu => Some((HudiItem::Zimo, 2)),
        Completion::Tsumo => None,
        Completion::Ron if menqian => Some((HudiItem::MenqianRong, 10)),
        Completion::Ron => None,
    };
    if let Some((item, fu)) = by_completion {
        parts.insert(1, part(item, fu, None));
    }
    // 鳴いて符がないロンは、20符ではなく30符にする。
    let open_ron_without_fu = completion == Completion::Ron && !menqian && sum(&parts) == 20;
    let fu = if open_ron_without_fu {
        30
    } else {
        sum(&parts).div_ceil(10) * 10
    };
    let hudi = Hudi {
        fu: Fu::new(fu).expect(FU_BOUND),
        menqian,
        pinghu,
    };
    (hudi, parts)
}

fn kinds(shape: Shape) -> Vec<TileKind> {
    match shape {
        Shape::Pair(k) => vec![k; 2],
        Shape::Kezi(k) => vec![k; 3],
        Shape::Gangzi(k) => vec![k; 4],
        Shape::Shunzi(suit, low) => (low.get()..low.get() + 3)
            .map(|n| TileKind::Number(suit, Rank::new(n).expect("a run ends at 9 or lower")))
            .collect(),
    }
}

fn concealed_group(shape: Shape, pool: &mut Vec<Tile>, mut win: Option<Tile>) -> Vec<Tile> {
    let mut kinds = kinds(shape);
    let win_at = win.map(|w| {
        let at = kinds
            .iter()
            .rposition(|&k| k == w.kind())
            .expect("the waiting group holds the hulepai tile");
        kinds.remove(at);
        at
    });
    let mut tiles: Vec<Tile> = kinds
        .into_iter()
        .map(|kind| {
            let at = pool.iter().position(|t| t.kind() == kind);
            pool.remove(at.expect("the hand holds every concealed group"))
        })
        .collect();
    if let (Some(at), Some(w)) = (win_at, win.take()) {
        tiles.insert(at, w);
    }
    tiles
}

/// `parts` に、手牌の実際の牌を割り当てる。`groups` の末尾は `hand` の副露と同じ順。
pub(super) fn hudi_list(
    fu: Fu,
    parts: &[Part],
    groups: &[Group],
    hand: &HandBody,
    win_tile: Tile,
    completion: Completion,
) -> HudiList {
    let mut pool = hand.concealed_tiles();
    if completion == Completion::Tsumo {
        let at = pool.iter().position(|&t| t == win_tile);
        pool.remove(at.expect("the hand holds the drawn tile"));
    }
    let first_meld = groups.len() - hand.melds().len();
    let mut taken: Vec<Option<Vec<Tile>>> = vec![None; groups.len()];
    let rows = parts
        .iter()
        .map(|p| {
            let Some(i) = p.mianzi else {
                return HudiRow {
                    item: p.item,
                    fu: p.fu,
                    tiles: Vec::new(),
                    hulepai: None,
                    fulou: None,
                    yaojiu: false,
                };
            };
            let group = groups[i];
            let win = group.wait.map(|_| win_tile);
            let tiles = taken[i]
                .get_or_insert_with(|| match i.checked_sub(first_meld) {
                    Some(m) => {
                        let mut tiles: Vec<Tile> = hand.melds()[m].tiles().into_iter().collect();
                        tiles.sort_by_key(|t| (t.kind(), !t.is_red()));
                        tiles
                    }
                    None => concealed_group(group.shape, &mut pool, win),
                })
                .clone();
            let marked = matches!(
                p.item,
                HudiItem::Kanzhang | HudiItem::Bianzhang | HudiItem::Danqi | HudiItem::RongKezi
            );
            let hulepai = win.filter(|_| marked).map(|w| {
                tiles
                    .iter()
                    .rposition(|&t| t == w)
                    .expect("the waiting group holds the hulepai tile")
            });
            HudiRow {
                item: p.item,
                fu: p.fu,
                tiles,
                hulepai,
                fulou: i.checked_sub(first_meld).map(|m| hand.melds()[m]),
                yaojiu: matches!(group.shape, Shape::Kezi(_) | Shape::Gangzi(_))
                    && group.shape.has_yaojiu(),
            }
        })
        .collect();
    HudiList {
        rows,
        total: sum(parts),
        fu,
    }
}

#[cfg(test)]
mod tests {
    use super::super::mianzi::hule_mianzi;
    use super::*;
    use crate::hand::Hand;
    use crate::tile::Tile;

    fn fu_list(hand: &str, win: &str, completion: Completion, rule: &Rule) -> Vec<u8> {
        let hand = Hand::from_notation(hand).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi(hand.kind_counts(), hand.melds(), win)
            .iter()
            .map(|g| {
                get_hudi(g, completion, Wind::East, Wind::East, rule)
                    .0
                    .fu
                    .get()
            })
            .collect()
    }

    #[test]
    fn fu_is_range_checked() {
        for n in [0, 15, 21, 26, 180, 255] {
            assert_eq!(Fu::new(n), None, "{n}");
        }
        for n in [20, 25, 30, 110, 170] {
            assert_eq!(Fu::new(n).map(Fu::get), Some(n));
        }
    }

    #[test]
    fn pinghu_shape() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m2366p234456s789m4", "m4", Completion::Tsumo, &rule),
            [20]
        );
        let hand = Hand::from_notation("m2366p234456s789m4").unwrap();
        let win = Tile::parse("m4").unwrap().kind();
        let g = &hule_mianzi(hand.kind_counts(), hand.melds(), win)[0];
        let (ron, _) = get_hudi(g, Completion::Ron, Wind::East, Wind::South, &rule);
        assert_eq!((ron.fu.get(), ron.pinghu), (30, true));
    }

    #[test]
    fn waits_and_triplets() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m1366p456s789z111m2", "m2", Completion::Tsumo, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m1266p456s789z111m3", "m3", Completion::Ron, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m11234p456s789z11z1", "z1", Completion::Ron, &rule),
            [40]
        );
    }

    #[test]
    fn double_wind_pair() {
        let mut rule = Rule::default();
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Tsumo, &rule),
            [40]
        );
        rule.double_wind_pair_two_fu = true;
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Tsumo, &rule),
            [30]
        );
    }

    #[test]
    fn open_hands() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m2366p456789m4,s7-89", "m4", Completion::Ron, &rule),
            [30]
        );
        assert_eq!(
            fu_list("m2366p456789m4,z1111+", "m4", Completion::Tsumo, &rule),
            [40]
        );
    }
}
