use crate::tile::TileCount;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedTiles {
    man: TileCount,
    pin: TileCount,
    sou: TileCount,
}

impl RedTiles {
    pub fn new(man: TileCount, pin: TileCount, sou: TileCount) -> RedTiles {
        RedTiles { man, pin, sou }
    }

    pub fn man(self) -> TileCount {
        self.man
    }

    pub fn pin(self) -> TileCount {
        self.pin
    }

    pub fn sou(self) -> TileCount {
        self.sou
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartingPoints(u32);

impl StartingPoints {
    pub const MAX: u32 = i32::MAX.unsigned_abs();

    pub fn new(points: u32) -> Option<StartingPoints> {
        (points <= StartingPoints::MAX).then_some(StartingPoints(points))
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankPoint {
    Whole(i32),
    Tenths(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kuikae {
    Forbidden,
    Suji,
    SujiAndGenbutsu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameLength {
    OneRound,
    East,
    EastSouth,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimultaneousWins {
    HeadBump,
    Double,
    Triple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealerContinuation {
    None,
    Win,
    Tenpai,
    Noten,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extension {
    None,
    SuddenDeath,
    DealerPrioritySuddenDeath,
    FixedFourRounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiichiAnkan {
    Forbidden,
    KeepShape,
    KeepWaits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankPoints {
    pub first: RankPoint,
    pub second: RankPoint,
    pub third: RankPoint,
    pub fourth: RankPoint,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub starting_points: StartingPoints,
    pub rank_points: RankPoints,
    pub double_wind_pair_two_fu: bool,
    pub red_tiles: RedTiles,
    pub open_tanyao: bool,
    pub kuikae: Kuikae,
    pub game_length: GameLength,
    pub abortive_draws: bool,
    pub nagashi_mangan: bool,
    pub noten_declaration: bool,
    pub noten_penalty: bool,
    pub simultaneous_wins: SimultaneousWins,
    pub dealer_continuation: DealerContinuation,
    pub end_on_bust: bool,
    pub stop_at_last_round: bool,
    pub extension: Extension,
    pub ippatsu: bool,
    pub ura_dora: bool,
    pub kan_dora: bool,
    pub kan_ura_dora: bool,
    pub kan_dora_delayed: bool,
    pub riichi_without_draw: bool,
    pub riichi_ankan: RiichiAnkan,
    pub yakuman_compound: bool,
    pub double_yakuman: bool,
    pub counted_yakuman: bool,
    pub yakuman_pao: bool,
    pub round_up_mangan: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule {
            starting_points: StartingPoints(25000),
            rank_points: RankPoints {
                first: RankPoint::Whole(20),
                second: RankPoint::Whole(10),
                third: RankPoint::Whole(-10),
                fourth: RankPoint::Whole(-20),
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
            RankPoints {
                first: RankPoint::Whole(20),
                second: RankPoint::Whole(10),
                third: RankPoint::Whole(-10),
                fourth: RankPoint::Whole(-20),
            }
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
        assert_eq!(
            StartingPoints::new(StartingPoints::MAX).unwrap().get(),
            i32::MAX.unsigned_abs()
        );
        assert_eq!(StartingPoints::new(0).unwrap().get(), 0);
        assert!(i32::try_from(StartingPoints::MAX).is_ok());
    }

    #[test]
    fn rank_points_keep_the_decimal_point() {
        assert_ne!(RankPoint::Whole(10), RankPoint::Tenths(100));
        assert_eq!(RankPoint::Tenths(15), RankPoint::Tenths(15));
    }
}
