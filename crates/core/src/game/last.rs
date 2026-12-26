use super::{Phase, Shared, qipai};
use crate::message::{Jieju, Message, Placing};
use crate::rule::{Extension, GameLength, RankPoint};
use crate::seat::{PlayerId, Players, Wind};
use crate::seating::{Jushu, Seating};

/// 原点。順位点の基準と、オーラス止め・延長戦の終了に使う。
const RETURN_POINTS: i32 = 30000;

/// 場の数。一局戦は0。
fn changshu(length: GameLength) -> u8 {
    match length {
        GameLength::OneRound => 0,
        GameLength::East => 1,
        GameLength::EastSouth => 2,
        GameLength::Full => 4,
    }
}

/// 規定の最終局の通し番号。一局戦は0。
pub(super) fn initial_max_jushu(length: GameLength) -> u8 {
    match changshu(length) {
        0 => 0,
        n => n * 4 - 1,
    }
}

/// 局の通し番号（東一局が0、南四局が7）。
fn sum_jushu(round: crate::seating::Round) -> u8 {
    round.zhuangfeng as u8 * 4 + round.jushu.get()
}

/// 起家に近い席から並べた席。
fn from_qijia(qijia: PlayerId) -> [PlayerId; 4] {
    std::array::from_fn(|i| PlayerId::ALL[(usize::from(qijia.get()) + i) % 4])
}

/// 局が終わった後、局を進めて、次の局か終局へ移る。
/// `lianzhuang` は親の連荘、`no_game` は途中流局。
pub(super) fn last(shared: &mut Shared, lianzhuang: bool, no_game: bool) -> Phase {
    let mut sum = sum_jushu(shared.round);
    if !lianzhuang {
        sum += 1;
    }

    let mut is_over = false;
    let mut guanjun: Option<PlayerId> = None;
    for id in from_qijia(shared.qijia) {
        let defen = shared.defen[id];
        if defen < 0 && shared.rule.end_on_bust {
            is_over = true;
        }
        if defen >= RETURN_POINTS && guanjun.is_none_or(|top| defen > shared.defen[top]) {
            guanjun = Some(id);
        }
    }

    let length = changshu(shared.rule.game_length);
    if 15 < sum || (length + 1) * 4 - 1 < sum {
        is_over = true;
    } else if shared.max_jushu < sum {
        if shared.rule.extension == Extension::None
            || shared.rule.game_length == GameLength::OneRound
            || guanjun.is_some()
        {
            is_over = true;
        } else {
            shared.max_jushu += match shared.rule.extension {
                Extension::FixedFourRounds => 4,
                Extension::DealerPrioritySuddenDeath => 1,
                Extension::None | Extension::SuddenDeath => 0,
            };
        }
    } else if shared.max_jushu == sum
        && shared.rule.stop_at_last_round
        && guanjun == Some(Seating::new(shared.qijia, shared.round.jushu).player_id(Wind::East))
        && lianzhuang
        && !no_game
    {
        is_over = true;
    }

    if is_over {
        return jieju(shared);
    }
    shared.round.zhuangfeng = Wind::ALL[usize::from(sum / 4)];
    shared.round.jushu = Jushu::new(sum % 4).expect("局数は0〜3");
    qipai::qipai(shared)
}

/// 順位・順位点を計算して、終局を通知する。
fn jieju(shared: &mut Shared) -> Phase {
    let mut paiming: Vec<PlayerId> = Vec::new();
    for id in from_qijia(shared.qijia) {
        let at = paiming
            .iter()
            .position(|&other| shared.defen[id] > shared.defen[other])
            .unwrap_or(paiming.len());
        paiming.insert(at, id);
    }
    shared.defen[paiming[0]] += i32::from(shared.round.deposits.riichi_sticks) * 1000;

    let rank = rank_of(&paiming);
    let point = points_of(shared, &paiming);
    let message = Message::Jieju(Jieju {
        defen: shared.defen,
        rank,
        point,
    });
    let messages = PlayerId::ALL.map(|id| (id, message.clone())).to_vec();
    let phase = Phase::Jieju;
    shared.call_players(&phase, messages);
    phase
}

fn rank_of(paiming: &[PlayerId]) -> Players<Placing> {
    let mut rank = Players::from([Placing::ALL[0]; 4]);
    for (&id, placing) in paiming.iter().zip(Placing::ALL) {
        rank[id] = placing;
    }
    rank
}

/// 順位点を足した最終得点。順位点が整数だけなら千点未満を四捨五入して整数、小数があれば小数点以下1桁。
fn points_of(shared: &Shared, paiming: &[PlayerId]) -> Players<RankPoint> {
    let rank_points = shared.rule.rank_points;
    let table = [
        rank_points.first,
        rank_points.second,
        rank_points.third,
        rank_points.fourth,
    ];
    let whole_only = table
        .iter()
        .all(|point| matches!(point, RankPoint::Whole(_)));
    let point_of = |value: i32| {
        if whole_only {
            RankPoint::Whole(value)
        } else {
            RankPoint::Tenths(value)
        }
    };
    let mut total = 0;
    let mut point = Players::from([RankPoint::Whole(0); 4]);
    for (&id, rank_point) in paiming.iter().zip(table).skip(1) {
        let bonus = match rank_point {
            RankPoint::Whole(n) => n * 1000,
            RankPoint::Tenths(n) => n * 100,
        };
        let points = shared.defen[id] - RETURN_POINTS + bonus;
        let value = if whole_only {
            (points + 500).div_euclid(1000)
        } else {
            (points + 50).div_euclid(100)
        };
        total += value;
        point[id] = point_of(value);
    }
    point[paiming[0]] = point_of(-total);
    point
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Player, Response};
    use crate::message::Reply;
    use crate::rng::Seed;
    use crate::rule::{RankPoints, Rule};

    struct Quiet;

    impl Player for Quiet {
        fn action(&mut self, _: &Message) -> Response {
            Response::Reply(Reply::None)
        }
    }

    /// 起家が席0で、指定の局・持ち点にある対局。
    fn game_at(rule: Rule, defen: [i32; 4], zhuangfeng: Wind, jushu: u8) -> Game {
        let players = Players::from(PlayerId::ALL.map(|_| Box::new(Quiet) as Box<dyn Player>));
        let mut game = Game::new(rule, Seed(0), players);
        game.shared.qijia = PlayerId::ALL[0];
        game.shared.defen = Players::from(defen);
        game.shared.round.zhuangfeng = zhuangfeng;
        game.shared.round.jushu = Jushu::new(jushu).unwrap();
        game
    }

    fn rule_of(game_length: GameLength) -> Rule {
        Rule {
            game_length,
            ..Rule::default()
        }
    }

    const EVEN: [i32; 4] = [25000; 4];
    const ASCENDING: [i32; 4] = [10000, 20000, 30000, 40000];

    fn finished(game: &mut Game, lianzhuang: bool, no_game: bool) -> bool {
        matches!(last(&mut game.shared, lianzhuang, no_game), Phase::Jieju)
    }

    fn round_of(game: &Game) -> (Wind, u8) {
        (game.shared.round.zhuangfeng, game.shared.round.jushu.get())
    }

    #[test]
    fn dealer_continuation_keeps_the_round() {
        let mut game = game_at(Rule::default(), EVEN, Wind::East, 0);
        assert!(!finished(&mut game, true, false));
        assert_eq!(round_of(&game), (Wind::East, 0));
    }

    #[test]
    fn dealer_rotation_advances_the_round() {
        let mut game = game_at(Rule::default(), EVEN, Wind::East, 3);
        assert!(!finished(&mut game, false, false));
        assert_eq!(round_of(&game), (Wind::South, 0));
    }

    #[test]
    fn east_ends_after_east_four() {
        let mut game = game_at(rule_of(GameLength::East), ASCENDING, Wind::East, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn east_south_ends_after_south_four() {
        let mut game = game_at(rule_of(GameLength::EastSouth), ASCENDING, Wind::South, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn full_ends_after_north_four() {
        let mut game = game_at(rule_of(GameLength::Full), ASCENDING, Wind::North, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn bust_ends_the_match_even_when_the_dealer_continues() {
        let mut game = game_at(Rule::default(), [50100, 30000, 20000, -100], Wind::East, 0);
        assert!(finished(&mut game, true, false));
    }

    #[test]
    fn the_match_continues_after_a_bust_without_end_on_bust() {
        let rule = Rule {
            end_on_bust: false,
            ..Rule::default()
        };
        let mut game = game_at(rule, [50100, 30000, 20000, -100], Wind::East, 0);
        assert!(!finished(&mut game, false, false));
    }

    #[test]
    fn the_dealer_on_top_ends_the_last_round_of_east() {
        let defen = [10000, 20000, 30000, 40000];
        let mut game = game_at(rule_of(GameLength::East), defen, Wind::East, 3);
        assert!(finished(&mut game, true, false));
    }

    #[test]
    fn the_dealer_on_top_ends_the_last_round_of_east_south() {
        let mut game = game_at(Rule::default(), ASCENDING, Wind::South, 3);
        assert!(finished(&mut game, true, false));
    }

    #[test]
    fn an_abortive_draw_does_not_end_the_last_round() {
        let mut game = game_at(Rule::default(), ASCENDING, Wind::South, 3);
        assert!(!finished(&mut game, true, true));
    }

    #[test]
    fn the_last_round_continues_without_stop_at_last_round() {
        let rule = Rule {
            stop_at_last_round: false,
            ..Rule::default()
        };
        let mut game = game_at(rule, ASCENDING, Wind::South, 3);
        assert!(!finished(&mut game, true, false));
    }

    #[test]
    fn a_dealer_who_is_not_on_top_keeps_the_last_round_going() {
        let mut game = game_at(
            Rule::default(),
            [40000, 30000, 20000, 10000],
            Wind::South,
            3,
        );
        assert!(!finished(&mut game, true, false));
    }

    #[test]
    fn the_top_tie_goes_to_the_seat_nearest_to_qijia() {
        // 起家が席2、南四局の親は席1。席1と席3が同点トップで、起家に近いのは席3なので、親はトップではない。
        let mut game = game_at(
            Rule::default(),
            [10000, 40000, 10000, 40000],
            Wind::South,
            3,
        );
        game.shared.qijia = PlayerId::ALL[2];
        assert!(!finished(&mut game, true, false));
    }

    #[test]
    fn full_has_no_extension() {
        let mut game = game_at(rule_of(GameLength::Full), EVEN, Wind::North, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn no_extension_ends_after_the_regulation() {
        let rule = Rule {
            extension: Extension::None,
            ..Rule::default()
        };
        let mut game = game_at(rule, EVEN, Wind::South, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn extension_starts_when_nobody_reaches_the_return_points() {
        let mut game = game_at(Rule::default(), EVEN, Wind::South, 3);
        assert!(!finished(&mut game, false, false));
        assert_eq!(round_of(&game), (Wind::West, 0));
    }

    #[test]
    fn sudden_death_ends_in_the_extension_when_someone_reaches_the_return_points() {
        let mut game = game_at(Rule::default(), ASCENDING, Wind::West, 0);
        assert!(finished(&mut game, false, false));
        assert_eq!(game.shared.max_jushu, 7);
    }

    #[test]
    fn dealer_priority_sudden_death_extends_one_round_at_a_time() {
        let rule = Rule {
            extension: Extension::DealerPrioritySuddenDeath,
            ..Rule::default()
        };
        let mut game = game_at(rule, EVEN, Wind::South, 3);
        assert!(!finished(&mut game, false, false));
        assert_eq!(game.shared.max_jushu, 8);
    }

    #[test]
    fn fixed_four_rounds_extends_four_rounds() {
        let rule = Rule {
            extension: Extension::FixedFourRounds,
            ..Rule::default()
        };
        let mut game = game_at(rule, EVEN, Wind::South, 3);
        assert!(!finished(&mut game, false, false));
        assert_eq!(game.shared.max_jushu, 11);
    }

    #[test]
    fn the_extension_ends_after_west_four() {
        let mut game = game_at(Rule::default(), EVEN, Wind::West, 3);
        assert!(finished(&mut game, false, false));
    }

    #[test]
    fn one_round_has_no_extension() {
        let mut game = game_at(rule_of(GameLength::OneRound), EVEN, Wind::East, 0);
        assert!(finished(&mut game, false, false));
    }

    fn placing(n: u8) -> Placing {
        Placing::new(n).unwrap()
    }

    fn jieju_of(game: &mut Game) -> Jieju {
        let Phase::Jieju = jieju(&mut game.shared) else {
            panic!("終局する");
        };
        let delivered = std::mem::take(&mut game.shared.delivered);
        match &delivered[0].1 {
            Message::Jieju(jieju) => jieju.clone(),
            other => panic!("終局の通知ではない: {other:?}"),
        }
    }

    fn tenths(values: [i32; 4]) -> Players<RankPoint> {
        Players::from(values.map(RankPoint::Tenths))
    }

    fn whole(values: [i32; 4]) -> Players<RankPoint> {
        Players::from(values.map(RankPoint::Whole))
    }

    fn decimal_rank_points() -> Rule {
        Rule {
            rank_points: RankPoints {
                first: RankPoint::Tenths(200),
                second: RankPoint::Tenths(100),
                third: RankPoint::Tenths(-100),
                fourth: RankPoint::Tenths(-200),
            },
            ..Rule::default()
        }
    }

    fn whole_rank_points() -> Rule {
        Rule {
            rank_points: RankPoints {
                first: RankPoint::Whole(20),
                second: RankPoint::Whole(10),
                third: RankPoint::Whole(-10),
                fourth: RankPoint::Whole(-20),
            },
            ..Rule::default()
        }
    }

    const MIXED: [i32; 4] = [20400, 28500, 20500, 30600];

    #[test]
    fn jieju_ranks_the_players_and_keeps_the_decimal_point() {
        let mut game = game_at(decimal_rank_points(), MIXED, Wind::South, 3);
        let result = jieju_of(&mut game);
        assert_eq!(result.defen, Players::from(MIXED));
        assert_eq!(result.rank, Players::from([4, 2, 3, 1].map(placing)));
        assert_eq!(result.point, tenths([-296, 85, -195, 406]));
    }

    #[test]
    fn jieju_rounds_the_points_when_the_rank_points_are_whole() {
        let mut game = game_at(whole_rank_points(), MIXED, Wind::South, 3);
        let result = jieju_of(&mut game);
        assert_eq!(result.point, whole([-30, 9, -19, 40]));
    }

    #[test]
    fn jieju_rounds_negative_points_half_up() {
        let mut game = game_at(
            whole_rank_points(),
            [-1500, 83800, 6000, 11700],
            Wind::South,
            3,
        );
        let result = jieju_of(&mut game);
        assert_eq!(result.point, whole([-51, 93, -34, -8]));
    }

    #[test]
    fn jieju_puts_a_tie_in_favour_of_the_seat_nearer_to_qijia() {
        let mut game = game_at(whole_rank_points(), EVEN, Wind::South, 3);
        game.shared.qijia = PlayerId::ALL[2];
        let result = jieju_of(&mut game);
        assert_eq!(result.rank, Players::from([3, 4, 1, 2].map(placing)));
        assert_eq!(result.point, whole([-15, -25, 35, 5]));
    }

    #[test]
    fn jieju_gives_the_deposits_to_the_winner() {
        let mut game = game_at(Rule::default(), [9000, 19000, 29000, 40000], Wind::South, 3);
        game.shared.round.deposits.riichi_sticks = 3;
        let result = jieju_of(&mut game);
        assert_eq!(result.defen, Players::from([9000, 19000, 29000, 43000]));
    }

    #[test]
    fn jieju_changes_the_rank_points_with_the_rule() {
        let rule = Rule {
            rank_points: RankPoints {
                first: RankPoint::Whole(30),
                second: RankPoint::Whole(10),
                third: RankPoint::Whole(-10),
                fourth: RankPoint::Whole(-30),
            },
            ..Rule::default()
        };
        let mut game = game_at(rule, EVEN, Wind::South, 3);
        game.shared.qijia = PlayerId::ALL[2];
        let result = jieju_of(&mut game);
        assert_eq!(result.point, whole([-15, -35, 45, 5]));
    }
}
