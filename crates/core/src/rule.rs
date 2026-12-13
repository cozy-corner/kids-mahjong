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

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub starting_points: u32,
    pub rank_points: [f64; 4],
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
            rank_points: [20.0, 10.0, -10.0, -20.0],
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
