//! ルール設定。

use crate::tile::TileCount;

/// 色ごとの赤5の枚数。各色0〜4枚。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedTiles {
    man: TileCount,
    pin: TileCount,
    sou: TileCount,
}

impl RedTiles {
    /// 色ごとの赤5の枚数から作る。
    pub fn new(man: TileCount, pin: TileCount, sou: TileCount) -> RedTiles {
        RedTiles { man, pin, sou }
    }

    /// 萬子の赤5の枚数。
    pub fn man(self) -> TileCount {
        self.man
    }

    /// 筒子の赤5の枚数。
    pub fn pin(self) -> TileCount {
        self.pin
    }

    /// 索子の赤5の枚数。
    pub fn sou(self) -> TileCount {
        self.sou
    }
}

/// 開始時の持ち点（点）。0〜99999を表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartingPoints(u32);

impl StartingPoints {
    /// 持ち点の上限。
    pub const MAX: u32 = 99999;

    /// `points` から持ち点を作る。`MAX` を超えれば `None`。
    pub fn new(points: u32) -> Option<StartingPoints> {
        (points <= StartingPoints::MAX).then_some(StartingPoints(points))
    }

    /// 持ち点を点数で返す。
    pub fn get(self) -> u32 {
        self.0
    }

    /// 持ち点を符号つきの点数で返す。`MAX` が `i32` の範囲内なので、切り捨てはない。
    pub fn to_i32(self) -> i32 {
        self.0 as i32
    }
}

/// 順位点の1つの値。千点を単位とし、小数点の表記を区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankPoint {
    /// 整数で書いた値。`Whole(20)` は20。
    Whole(i32),
    /// 小数点以下1桁で書いた値を10倍した整数。`Tenths(15)` は1.5。
    Tenths(i32),
}

/// 喰い替え（副露で取った牌と同じ牌・筋の牌をすぐに切ること）の許可の範囲。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kuikae {
    /// 喰い替えを禁止する。
    Forbidden,
    /// 筋の喰い替えだけ許可する。
    Suji,
    /// 筋と現物の喰い替えを許可する。
    SujiAndGenbutsu,
}

/// 対局の長さ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameLength {
    /// 一局戦。
    OneRound,
    /// 東風戦。東場のみ。
    East,
    /// 東南戦（半荘）。東場と南場。
    EastSouth,
    /// 一荘戦。東南西北の4場。
    Full,
}

/// 1つの打牌に複数の和了があるときに、通す和了の数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimultaneousWins {
    /// 頭ハネ。打牌した席に最も近い1人だけが和了する。
    HeadBump,
    /// ダブロン。2人まで和了できる。
    Double,
    /// トリプルロン。3人まで和了できる。
    Triple,
}

/// 親が連荘する条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealerContinuation {
    /// 連荘しない。
    None,
    /// 親が和了したとき連荘する。
    Win,
    /// 親が和了または聴牌のとき連荘する。
    Tenpai,
    /// 親が流局でノーテンでも連荘する。
    Noten,
}

/// 規定の局数を終えて決着がつかないときの延長戦の方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extension {
    /// 延長戦を行わない。
    None,
    /// サドンデス。決着がつくまで続ける。
    SuddenDeath,
    /// 親の連荘を優先するサドンデス。
    DealerPrioritySuddenDeath,
    /// 延長戦を4局に固定する。
    FixedFourRounds,
}

/// リーチ後の暗槓の許可の範囲。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiichiAnkan {
    /// リーチ後の暗槓を禁止する。
    Forbidden,
    /// 牌姿（面子の分解）が変わらない暗槓だけ許可する。
    KeepShape,
    /// 待ちが変わらない暗槓だけ許可する。
    KeepWaits,
}

/// 順位ごとの順位点。どれも絶対値が `MAX`（千点）以内。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankPoints {
    first: RankPoint,
    second: RankPoint,
    third: RankPoint,
    fourth: RankPoint,
}

impl RankPoints {
    /// 順位点の絶対値の上限（千点）。
    pub const MAX: u32 = 3000;

    /// 1位から4位の順位点から作る。絶対値が `MAX` を超えるものがあれば `None`。
    pub fn new(
        first: RankPoint,
        second: RankPoint,
        third: RankPoint,
        fourth: RankPoint,
    ) -> Option<RankPoints> {
        let in_range = |point| match point {
            RankPoint::Whole(n) => n.unsigned_abs() <= RankPoints::MAX,
            RankPoint::Tenths(n) => n.unsigned_abs() <= RankPoints::MAX * 10,
        };
        [first, second, third, fourth]
            .into_iter()
            .all(in_range)
            .then_some(RankPoints {
                first,
                second,
                third,
                fourth,
            })
    }

    /// 1位の順位点。
    pub fn first(self) -> RankPoint {
        self.first
    }

    /// 2位の順位点。
    pub fn second(self) -> RankPoint {
        self.second
    }

    /// 3位の順位点。
    pub fn third(self) -> RankPoint {
        self.third
    }

    /// 4位の順位点。
    pub fn fourth(self) -> RankPoint {
        self.fourth
    }
}

/// ルール設定。各項目は、対局と和了の判定の選択肢を決める。`Default` は標準の設定。
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// 開始時の持ち点。
    pub starting_points: StartingPoints,
    /// 対局終了時の順位点。
    pub rank_points: RankPoints,
    /// 場風と自風が同じ風の雀頭を2符にするか。しないと4符。
    pub double_wind_pair_two_fu: bool,
    /// 牌山に入れる赤5の枚数（色ごと）。
    pub red_tiles: RedTiles,
    /// 副露した手でも断幺九を認めるか（喰いタン）。
    pub open_tanyao: bool,
    /// 喰い替えの許可の範囲。
    pub kuikae: Kuikae,
    /// 対局の長さ。
    pub game_length: GameLength,
    /// 途中流局（九種九牌・四風連打・四家立直・四開槓）を認めるか。三家和は `simultaneous_wins` で決まる。
    pub abortive_draws: bool,
    /// 流し満貫を認めるか。
    pub nagashi_mangan: bool,
    /// 流局時のノーテン宣言を認めるか。
    pub noten_declaration: bool,
    /// 流局時にノーテン罰符を支払うか。
    pub noten_penalty: bool,
    /// 同時に和了できる人数。
    pub simultaneous_wins: SimultaneousWins,
    /// 親の連荘の条件。
    pub dealer_continuation: DealerContinuation,
    /// 持ち点が0未満になった人が出たら対局を終えるか（飛び終了）。
    pub end_on_bust: bool,
    /// 最終局で、親が連荘してトップなら対局を終えるか（オーラス止め）。
    pub stop_at_last_round: bool,
    /// 延長戦の方式。
    pub extension: Extension,
    /// 一発を認めるか。
    pub ippatsu: bool,
    /// 裏ドラを認めるか。
    pub ura_dora: bool,
    /// カンドラを認めるか。
    pub kan_dora: bool,
    /// カン裏ドラを認めるか。
    pub kan_ura_dora: bool,
    /// カンドラを後めくりにするか（明槓・加槓のとき、打牌の後にめくる）。
    pub kan_dora_delayed: bool,
    /// 自分にツモ番が残っていなくても、リーチを認めるか。
    pub riichi_without_draw: bool,
    /// リーチ後の暗槓の許可の範囲。
    pub riichi_ankan: RiichiAnkan,
    /// 複数の役満の複合を認めるか。
    pub yakuman_compound: bool,
    /// ダブル役満（役満の倍数を2倍にする役）を認めるか。
    pub double_yakuman: bool,
    /// 13翻以上を役満として数える（数え役満）か。
    pub counted_yakuman: bool,
    /// 役満の責任払い（パオ）を認めるか。
    pub yakuman_pao: bool,
    /// 切り上げ満貫（30符4翻・60符3翻を満貫にする）を認めるか。
    pub round_up_mangan: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule {
            starting_points: StartingPoints(25000),
            rank_points: RankPoints {
                first: RankPoint::Tenths(200),
                second: RankPoint::Tenths(100),
                third: RankPoint::Tenths(-100),
                fourth: RankPoint::Tenths(-200),
            },
            double_wind_pair_two_fu: false,
            red_tiles: RedTiles::new(TileCount::ONE, TileCount::ONE, TileCount::ONE),
            open_tanyao: true,
            kuikae: Kuikae::Forbidden,
            game_length: GameLength::EastSouth,
            abortive_draws: true,
            nagashi_mangan: true,
            noten_declaration: false,
            noten_penalty: true,
            simultaneous_wins: SimultaneousWins::Double,
            dealer_continuation: DealerContinuation::Tenpai,
            end_on_bust: true,
            stop_at_last_round: true,
            extension: Extension::SuddenDeath,
            ippatsu: true,
            ura_dora: true,
            kan_dora: true,
            kan_ura_dora: true,
            kan_dora_delayed: true,
            riichi_without_draw: false,
            riichi_ankan: RiichiAnkan::KeepWaits,
            yakuman_compound: true,
            double_yakuman: true,
            counted_yakuman: true,
            yakuman_pao: true,
            round_up_mangan: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_majiang_rule_js() {
        let r = Rule::default();
        assert_eq!(r.starting_points, StartingPoints::new(25000).unwrap());
        assert_eq!(
            r.rank_points,
            RankPoints::new(
                RankPoint::Tenths(200),
                RankPoint::Tenths(100),
                RankPoint::Tenths(-100),
                RankPoint::Tenths(-200)
            )
            .unwrap()
        );
        assert!(!r.double_wind_pair_two_fu);
        assert_eq!(
            r.red_tiles,
            RedTiles::new(TileCount::ONE, TileCount::ONE, TileCount::ONE)
        );
        assert!(r.open_tanyao);
        assert_eq!(r.kuikae, Kuikae::Forbidden);
        assert_eq!(r.game_length, GameLength::EastSouth);
        assert!(r.abortive_draws);
        assert!(r.nagashi_mangan);
        assert!(!r.noten_declaration);
        assert!(r.noten_penalty);
        assert_eq!(r.simultaneous_wins, SimultaneousWins::Double);
        assert_eq!(r.dealer_continuation, DealerContinuation::Tenpai);
        assert!(r.end_on_bust);
        assert!(r.stop_at_last_round);
        assert_eq!(r.extension, Extension::SuddenDeath);
        assert!(r.ippatsu);
        assert!(r.ura_dora);
        assert!(r.kan_dora);
        assert!(r.kan_ura_dora);
        assert!(r.kan_dora_delayed);
        assert!(!r.riichi_without_draw);
        assert_eq!(r.riichi_ankan, RiichiAnkan::KeepWaits);
        assert!(r.yakuman_compound);
        assert!(r.double_yakuman);
        assert!(r.counted_yakuman);
        assert!(r.yakuman_pao);
        assert!(!r.round_up_mangan);
    }

    #[test]
    fn red_tiles_hold_checked_counts_per_suit() {
        let d = Rule::default().red_tiles;
        assert_eq!((d.man().get(), d.pin().get(), d.sou().get()), (1, 1, 1));
        let count = |n| TileCount::new(n).unwrap();
        let r = RedTiles::new(count(2), count(1), count(0));
        assert_eq!((r.man().get(), r.pin().get(), r.sou().get()), (2, 1, 0));
        assert!(TileCount::new(5).is_none());
    }

    #[test]
    fn starting_points_are_range_checked() {
        assert!(StartingPoints::new(u32::MAX).is_none());
        assert!(StartingPoints::new(StartingPoints::MAX + 1).is_none());
        assert_eq!(StartingPoints::new(99999).unwrap().get(), 99999);
        assert!(StartingPoints::new(100_000).is_none());
        assert_eq!(StartingPoints::new(0).unwrap().get(), 0);
    }

    #[test]
    fn rank_points_are_range_checked() {
        let points = |point| {
            let zero = RankPoint::Whole(0);
            [
                RankPoints::new(point, zero, zero, zero),
                RankPoints::new(zero, point, zero, zero),
                RankPoints::new(zero, zero, point, zero),
                RankPoints::new(zero, zero, zero, point),
            ]
        };
        for point in [
            RankPoint::Whole(3000),
            RankPoint::Whole(-3000),
            RankPoint::Tenths(30000),
            RankPoint::Tenths(-30000),
        ] {
            assert!(points(point).iter().all(Option::is_some), "{point:?}");
        }
        for point in [
            RankPoint::Whole(3001),
            RankPoint::Whole(i32::MIN),
            RankPoint::Tenths(30001),
            RankPoint::Tenths(-30001),
        ] {
            assert!(points(point).iter().all(Option::is_none), "{point:?}");
        }
    }

    #[test]
    fn rank_points_keep_the_decimal_point() {
        assert_ne!(RankPoint::Whole(10), RankPoint::Tenths(100));
        assert_eq!(RankPoint::Tenths(15), RankPoint::Tenths(15));
    }
}
