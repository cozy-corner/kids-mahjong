use crate::counts::SuitMap;
use crate::tile::{Suit, TileCount};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedTiles(SuitMap<TileCount>);

impl RedTiles {
    pub fn new(man: TileCount, pin: TileCount, sou: TileCount) -> RedTiles {
        RedTiles(SuitMap::from_fn(|suit| match suit {
            Suit::Man => man,
            Suit::Pin => pin,
            Suit::Sou => sou,
        }))
    }

    pub fn count(self, suit: Suit) -> TileCount {
        self.0[suit]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StartingPoints(i32);

impl StartingPoints {
    const UNIT: i32 = 100;

    pub const fn new(points: i32) -> Option<StartingPoints> {
        if points >= 0 && points % StartingPoints::UNIT == 0 {
            Some(StartingPoints(points))
        } else {
            None
        }
    }

    pub fn get(self) -> i32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoubleWindPairFu {
    Four,
    Two,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RankPoint {
    Whole(i32),
    Tenths(i32),
}

impl RankPoint {
    pub fn tenths(self) -> i64 {
        match self {
            RankPoint::Whole(n) => i64::from(n) * 10,
            RankPoint::Tenths(n) => i64::from(n),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RankPoints {
    pub first: RankPoint,
    pub second: RankPoint,
    pub third: RankPoint,
    pub fourth: RankPoint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub starting_points: StartingPoints,
    pub rank_points: RankPoints,
    pub double_wind_pair_fu: DoubleWindPairFu,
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

const DEFAULT_STARTING_POINTS: StartingPoints = StartingPoints::new(25000).unwrap();

impl Default for Rule {
    fn default() -> Rule {
        Rule {
            starting_points: DEFAULT_STARTING_POINTS,
            rank_points: RankPoints {
                first: RankPoint::Tenths(200),
                second: RankPoint::Tenths(100),
                third: RankPoint::Tenths(-100),
                fourth: RankPoint::Tenths(-200),
            },
            double_wind_pair_fu: DoubleWindPairFu::Four,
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
        assert_eq!(r.starting_points.get(), 25000);
        assert_eq!(
            r.rank_points,
            RankPoints {
                first: RankPoint::Tenths(200),
                second: RankPoint::Tenths(100),
                third: RankPoint::Tenths(-100),
                fourth: RankPoint::Tenths(-200),
            }
        );
        assert_eq!(r.double_wind_pair_fu, DoubleWindPairFu::Four);
        for suit in Suit::ALL {
            assert_eq!(r.red_tiles.count(suit), TileCount::ONE);
        }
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
    fn rank_points_keep_how_they_are_written() {
        assert_eq!(RankPoint::Whole(-20).tenths(), -200);
        assert_eq!(RankPoint::Tenths(155).tenths(), 155);
        assert_ne!(RankPoint::Whole(20), RankPoint::Tenths(200));
    }

    #[test]
    fn starting_points_come_in_hundreds() {
        assert_eq!(StartingPoints::new(25050), None);
        assert_eq!(StartingPoints::new(-100), None);
        assert_eq!(StartingPoints::new(0).map(StartingPoints::get), Some(0));
        assert_eq!(
            StartingPoints::new(30000).map(StartingPoints::get),
            Some(30000)
        );
    }

    #[test]
    fn red_tiles_are_counted_per_suit() {
        let r = RedTiles::new(TileCount::TWO, TileCount::ONE, TileCount::ZERO);
        assert_eq!(
            Suit::ALL.map(|s| r.count(s)),
            [TileCount::TWO, TileCount::ONE, TileCount::ZERO]
        );
    }
}
