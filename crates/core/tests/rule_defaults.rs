use mahjong_core::rule::{
    DealerContinuation, Extension, GameLength, Kuikae, RedTiles, RiichiAnkan, Rule,
    SimultaneousWins,
};

#[test]
fn defaults_match_majiang_rule_js() {
    let r = Rule::default();
    assert_eq!(r.starting_points, 25000);
    assert_eq!(r.rank_points, [20.0, 10.0, -10.0, -20.0]);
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
    assert!(RedTiles::new(4, 0, 2).is_some());
    assert!(RedTiles::new(0, 5, 0).is_none());
    let r = RedTiles::new(2, 1, 0).unwrap();
    assert_eq!((r.man(), r.pin(), r.sou()), (2, 1, 0));
}
