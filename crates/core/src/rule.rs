#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedTiles {
    man: u8,
    pin: u8,
    sou: u8,
}

impl RedTiles {
    pub fn new(man: u8, pin: u8, sou: u8) -> Option<RedTiles> {
        [man, pin, sou]
            .iter()
            .all(|&n| n <= 4)
            .then_some(RedTiles { man, pin, sou })
    }

    pub fn man(self) -> u8 {
        self.man
    }

    pub fn pin(self) -> u8 {
        self.pin
    }

    pub fn sou(self) -> u8 {
        self.sou
    }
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RankPoints {
    pub first: f64,
    pub second: f64,
    pub third: f64,
    pub fourth: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub starting_points: u32,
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
            starting_points: 25000,
            rank_points: RankPoints {
                first: 20.0,
                second: 10.0,
                third: -10.0,
                fourth: -20.0,
            },
            double_wind_pair_two_fu: false,
            red_tiles: RedTiles {
                man: 1,
                pin: 1,
                sou: 1,
            },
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
        assert_eq!(r.starting_points, 25000);
        assert_eq!(
            r.rank_points,
            RankPoints {
                first: 20.0,
                second: 10.0,
                third: -10.0,
                fourth: -20.0,
            }
        );
        assert!(!r.double_wind_pair_two_fu);
        assert_eq!(r.red_tiles, RedTiles::new(1, 1, 1).unwrap());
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
    fn red_tiles_are_range_checked() {
        assert!(RedTiles::new(0, 0, 5).is_none());
        assert!(RedTiles::new(255, 0, 0).is_none());
        let d = Rule::default().red_tiles;
        assert_eq!((d.man(), d.pin(), d.sou()), (1, 1, 1));
        assert!(RedTiles::new(4, 0, 2).is_some());
        assert!(RedTiles::new(0, 5, 0).is_none());
        let r = RedTiles::new(2, 1, 0).unwrap();
        assert_eq!((r.man(), r.pin(), r.sou()), (2, 1, 0));
    }
}
