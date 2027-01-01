use super::mianzi::{Exposure, Group, Shape, Wait};
use super::param::Completion;
use crate::fulou::Fulou;
use crate::rule::Rule;
use crate::seat::Wind;
use crate::shoupai::ShoupaiView;
use crate::tile::{Rank, Tile, TileKind};

const MAX_FU: u8 = 170;
const FU_BOUND: &str = "fu is at most 20 + 6 pair + 4 * 32 quads + 10 closed ron = 164";

/// 符。20〜170 の10の倍数か、七対子の25だけを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fu(u8);

impl Fu {
    pub(super) const QIDUI: Fu = Fu(25);

    /// `n` から符を作る。20〜170 の10の倍数でも25でもなければ `None`。
    pub fn new(n: u8) -> Option<Fu> {
        let rounded = n.is_multiple_of(10) && (20..=MAX_FU).contains(&n);
        (rounded || n == Fu::QIDUI.0).then_some(Fu(n))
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

/// 雀頭の符の項目。1項目は2符。
fn jiangpai_fu(kind: TileKind, zhuangfeng: Wind, menfeng: Wind, rule: &Rule) -> Vec<HudiItem> {
    let TileKind::Zipai(honor) = kind else {
        return Vec::new();
    };
    let mut items = Vec::new();
    if honor == zhuangfeng.zipai() {
        items.push(HudiItem::Zhuangfeng);
    }
    if honor == menfeng.zipai() {
        items.push(HudiItem::Menfeng);
    }
    if honor.is_sanyuanpai() {
        items.push(HudiItem::Jiangpai);
    }
    let double_wind = honor == zhuangfeng.zipai() && honor == menfeng.zipai();
    if rule.double_wind_jiangpai_two_fu && double_wind {
        return vec![HudiItem::Jiangpai];
    }
    items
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
    /// 三元牌の雀頭。連風牌を2符にする設定では、連風牌の雀頭も。
    Jiangpai,
    /// 場風の雀頭。
    Zhuangfeng,
    /// 自風の雀頭。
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
    fulou: Option<Fulou>,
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
    pub fn fulou(&self) -> Option<Fulou> {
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
        let fu = Fu::QIDUI.get();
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
            fu: Fu::QIDUI,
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
    zhuangfeng: Wind,
    menfeng: Wind,
    rule: &Rule,
) -> (Hudi, Vec<Part>) {
    let menqian = groups.iter().all(|g| g.exposure == Exposure::Concealed);
    let mut kezi = Vec::new();
    let mut jiangpai = Vec::new();
    let mut waits = Vec::new();
    for (i, g) in groups.iter().enumerate() {
        match g.shape {
            Shape::Jiangpai(kind) => {
                let items = jiangpai_fu(kind, zhuangfeng, menfeng, rule);
                jiangpai.extend(items.into_iter().map(|item| part(item, 2, Some(i))));
                if g.wait.is_some() {
                    waits.push(part(HudiItem::Danqi, 2, Some(i)));
                }
            }
            Shape::Kezi(_) | Shape::Gangzi(_) => {
                let mut fu = 2;
                if g.shape.has_yaojiu() {
                    fu *= 2;
                }
                let item = if g.is_ankezi(completion) {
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
                Some(Wait::Kanzhang) => waits.push(part(HudiItem::Kanzhang, 2, Some(i))),
                Some(Wait::Bianzhang) => waits.push(part(HudiItem::Bianzhang, 2, Some(i))),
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
        Completion::Zimo if !pinghu => Some((HudiItem::Zimo, 2)),
        Completion::Zimo => None,
        Completion::Rong if menqian => Some((HudiItem::MenqianRong, 10)),
        Completion::Rong => None,
    };
    if let Some((item, fu)) = by_completion {
        parts.insert(1, part(item, fu, None));
    }
    // 鳴いて符がないロンは、20符ではなく30符にする。
    let open_ron_without_fu = completion == Completion::Rong && !menqian && sum(&parts) == 20;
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
        Shape::Jiangpai(k) => vec![k; 2],
        Shape::Kezi(k) => vec![k; 3],
        Shape::Gangzi(k) => vec![k; 4],
        Shape::Shunzi(suit, low) => (low.get()..low.get() + 3)
            .map(|n| TileKind::Shupai(suit, Rank::new(n).expect("a run ends at 9 or lower")))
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

/// `parts` に、手牌の実際の牌を割り当てる。`groups` の末尾は `shoupai` の副露と同じ順。
pub(super) fn hudi_list(
    fu: Fu,
    parts: &[Part],
    groups: &[Group],
    shoupai: &impl ShoupaiView,
    win_tile: Tile,
    completion: Completion,
) -> HudiList {
    let mut pool = shoupai.concealed_tiles();
    if completion == Completion::Zimo {
        let at = pool.iter().position(|&t| t == win_tile);
        pool.remove(at.expect("the hand holds the drawn tile"));
    }
    let first_fulou = groups.len() - shoupai.melds().len();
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
                .get_or_insert_with(|| match i.checked_sub(first_fulou) {
                    Some(m) => {
                        let mut tiles: Vec<Tile> = shoupai.melds()[m].tiles().into_iter().collect();
                        tiles.sort_by_key(|t| (t.kind(), !t.is_hongpai()));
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
                fulou: i.checked_sub(first_fulou).map(|m| shoupai.melds()[m]),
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
    use super::super::mianzi::hule_mianzi_yiban;
    use super::*;
    use crate::shoupai::Shoupai;
    use crate::shoupai::ShoupaiCounts;
    use crate::tile::Tile;

    fn fu_list(shoupai: &str, win: &str, completion: Completion, rule: &Rule) -> Vec<u8> {
        let shoupai = Shoupai::from_notation(shoupai).unwrap();
        let win = Tile::parse(win).unwrap().kind();
        hule_mianzi_yiban(shoupai.kind_counts(), &shoupai.melds(), win)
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
            fu_list("m2366p234456s789m4", "m4", Completion::Zimo, &rule),
            [20]
        );
        let shoupai = Shoupai::from_notation("m2366p234456s789m4").unwrap();
        let win = Tile::parse("m4").unwrap().kind();
        let g = &hule_mianzi_yiban(shoupai.kind_counts(), &shoupai.melds(), win)[0];
        let (ron, _) = get_hudi(g, Completion::Rong, Wind::East, Wind::South, &rule);
        assert_eq!((ron.fu.get(), ron.pinghu), (30, true));
    }

    #[test]
    fn waits_and_triplets() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m1366p456s789z111m2", "m2", Completion::Zimo, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m1266p456s789z111m3", "m3", Completion::Rong, &rule),
            [40]
        );
        assert_eq!(
            fu_list("m11234p456s789z11z1", "z1", Completion::Rong, &rule),
            [40]
        );
    }

    #[test]
    fn double_wind_pair() {
        let mut rule = Rule::default();
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Zimo, &rule),
            [40]
        );
        rule.double_wind_jiangpai_two_fu = true;
        assert_eq!(
            fu_list("m222234p456s789z1z1", "z1", Completion::Zimo, &rule),
            [30]
        );
    }

    #[test]
    fn open_shoupai() {
        let rule = Rule::default();
        assert_eq!(
            fu_list("m2366p456789m4,s7-89", "m4", Completion::Rong, &rule),
            [30]
        );
        assert_eq!(
            fu_list("m2366p456789m4,z1111+", "m4", Completion::Zimo, &rule),
            [40]
        );
    }
}
