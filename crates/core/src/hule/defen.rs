use std::num::NonZeroU8;

use super::param::Deposits;
use crate::meld::Relative;
use crate::rule::Rule;
use crate::seat::{Seats, Wind};

const MANGAN: i32 = 2000;

pub(super) fn base_points(han: u8, fu: u8, rule: &Rule) -> i32 {
    match han {
        13.. if rule.counted_yakuman => MANGAN * 4,
        11.. => MANGAN * 3,
        8.. => MANGAN * 2,
        6.. => MANGAN * 3 / 2,
        _ => {
            let points = i32::from(fu) << (2 + han);
            if rule.round_up_mangan && points == 1920 {
                MANGAN
            } else {
                points.min(MANGAN)
            }
        }
    }
}

pub(super) fn yakuman_base(count: NonZeroU8) -> i32 {
    MANGAN * 4 * i32::from(count.get())
}

fn round_up(points: i32) -> i32 {
    (points + 99) / 100 * 100
}

pub(super) struct Defen {
    pub(super) score: i32,
    pub(super) payments: Seats<i32>,
}

pub(super) fn get_defen(
    base: i32,
    ron: Option<Relative>,
    seat_wind: Wind,
    deposits: Deposits,
) -> Defen {
    let honba = i32::from(deposits.honba);
    let dealer = seat_wind == Wind::East;
    let mut payments = Seats::default();
    let score = match ron {
        Some(from) => {
            let score = round_up(base * if dealer { 6 } else { 4 });
            payments[seat_wind.shift(from)] = -(score + honba * 300);
            score
        }
        None => {
            let from_dealer = round_up(base * 2);
            let from_other = round_up(base);
            let mut score = 0;
            for wind in Wind::ALL.into_iter().filter(|w| *w != seat_wind) {
                let share = if wind == Wind::East || dealer {
                    from_dealer
                } else {
                    from_other
                };
                score += share;
                payments[wind] = -(share + honba * 100);
            }
            score
        }
    };
    payments[seat_wind] = score + honba * 300 + i32::from(deposits.riichi_sticks) * 1000;
    Defen { score, payments }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deposits(honba: u16, riichi_sticks: u16) -> Deposits {
        Deposits {
            honba,
            riichi_sticks,
        }
    }

    #[test]
    fn base_points_follow_han_and_fu() {
        let rule = Rule::default();
        assert_eq!(base_points(1, 30, &rule), 240);
        assert_eq!(base_points(4, 30, &rule), 1920);
        assert_eq!(base_points(3, 70, &rule), 2000);
        assert_eq!(base_points(6, 20, &rule), 3000);
        assert_eq!(base_points(8, 20, &rule), 4000);
        assert_eq!(base_points(11, 20, &rule), 6000);
        assert_eq!(base_points(13, 20, &rule), 8000);
        let rule = Rule {
            counted_yakuman: false,
            round_up_mangan: true,
            ..Rule::default()
        };
        assert_eq!(base_points(4, 30, &rule), 2000);
        assert_eq!(base_points(13, 20, &rule), 6000);
    }

    #[test]
    fn ron_payment() {
        let d = get_defen(240, Some(Relative::Across), Wind::South, deposits(1, 2));
        assert_eq!(d.score, 1000);
        assert_eq!(d.payments, Seats::from([0, 3300, 0, -1300]));
    }

    #[test]
    fn tsumo_payments() {
        let d = get_defen(320, None, Wind::West, deposits(1, 0));
        assert_eq!(d.score, 1500);
        assert_eq!(d.payments, Seats::from([-800, -500, 1800, -500]));
        let d = get_defen(320, None, Wind::East, deposits(0, 1));
        assert_eq!(d.score, 2100);
        assert_eq!(d.payments, Seats::from([3100, -700, -700, -700]));
    }
}
