use super::hudi::Fu;
use super::param::Deposits;
use crate::meld::Relative;
use crate::rule::Rule;
use crate::seat::{Seats, Wind};
use crate::yaku::{Han, YakumanCount, YakumanMultiple};

const MANGAN: i32 = 2000;

fn base_points(han: Han, fu: Fu, rule: &Rule) -> i32 {
    match han.get() {
        13.. if rule.counted_yakuman => MANGAN * 4,
        11.. => MANGAN * 3,
        8.. => MANGAN * 2,
        6.. => MANGAN * 3 / 2,
        _ => {
            let points = i32::from(fu.get()) << (2 + han.get());
            if rule.round_up_mangan && points == 1920 {
                MANGAN
            } else {
                points.min(MANGAN)
            }
        }
    }
}

fn round_up(points: i32) -> i32 {
    (points + 99) / 100 * 100
}

pub(super) struct Defen {
    pub(super) score: i32,
    pub(super) payments: Seats<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pao {
    pub(super) seat: Wind,
    pub(super) count: YakumanMultiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Base {
    Han {
        han: Han,
        fu: Fu,
    },
    Yakuman {
        total: YakumanCount,
        pao: Option<Pao>,
    },
}

fn yakuman_base(count: YakumanCount) -> i32 {
    MANGAN * 4 * i32::from(count.get())
}

pub(super) fn get_defen(
    base: Base,
    rule: &Rule,
    ron: Option<Relative>,
    seat_wind: Wind,
    deposits: Deposits,
) -> Defen {
    let honba = i32::from(deposits.honba.get());
    let sticks = i32::from(deposits.riichi_sticks.get());
    let dealer = seat_wind == Wind::East;
    let rate = if dealer { 6 } else { 4 };
    let mut payments = Seats::default();
    let mut score = 0;
    let (rest, pao_pays_all) = match base {
        Base::Han { han, fu } => (base_points(han, fu, rule), None),
        Base::Yakuman { total, pao: None } => (yakuman_base(total), None),
        Base::Yakuman {
            total,
            pao: Some(pao),
        } => {
            let liable = YakumanCount::from(pao.count).min(total);
            let share = yakuman_base(liable) / if ron.is_some() { 2 } else { 1 };
            score += share * rate;
            payments[seat_wind] += share * rate;
            payments[pao.seat] -= share * rate;
            let all = ron.is_none() && liable == total;
            (yakuman_base(total) - share, all.then_some(pao.seat))
        }
    };
    let payer = ron.map(|from| seat_wind.shift(from)).or(pao_pays_all);
    match payer {
        Some(payer) => {
            let points = round_up(rest * rate);
            score += points;
            payments[seat_wind] += points + honba * 300 + sticks * 1000;
            payments[payer] -= points + honba * 300;
        }
        None => {
            let from_dealer = round_up(rest * 2);
            let from_other = round_up(rest);
            let mut points = 0;
            for wind in Wind::ALL.into_iter().filter(|w| *w != seat_wind) {
                let share = if wind == Wind::East || dealer {
                    from_dealer
                } else {
                    from_other
                };
                points += share;
                payments[wind] -= share + honba * 100;
            }
            score += points;
            payments[seat_wind] += points + honba * 300 + sticks * 1000;
        }
    }
    Defen { score, payments }
}

#[cfg(test)]
mod tests {
    use super::super::param::{Honba, RiichiSticks};
    use super::*;

    fn deposits(honba: u16, riichi_sticks: u16) -> Deposits {
        Deposits {
            honba: Honba::new(honba),
            riichi_sticks: RiichiSticks::new(riichi_sticks),
        }
    }

    fn han(n: u8) -> Han {
        Han::new(n.into()).unwrap()
    }

    fn fu(n: u8) -> Fu {
        Fu::new(n).unwrap()
    }

    #[test]
    fn base_points_follow_han_and_fu() {
        let rule = Rule::default();
        assert_eq!(base_points(han(1), fu(30), &rule), 240);
        assert_eq!(base_points(han(4), fu(30), &rule), 1920);
        assert_eq!(base_points(han(3), fu(70), &rule), 2000);
        assert_eq!(base_points(han(6), fu(20), &rule), 3000);
        assert_eq!(base_points(han(8), fu(20), &rule), 4000);
        assert_eq!(base_points(han(11), fu(20), &rule), 6000);
        assert_eq!(base_points(han(13), fu(20), &rule), 8000);
        let rule = Rule {
            counted_yakuman: false,
            round_up_mangan: true,
            ..Rule::default()
        };
        assert_eq!(base_points(han(4), fu(30), &rule), 2000);
        assert_eq!(base_points(han(13), fu(20), &rule), 6000);
    }

    #[test]
    fn ron_payment() {
        let d = get_defen(
            Base::Han {
                han: han(1),
                fu: fu(30),
            },
            &Rule::default(),
            Some(Relative::Across),
            Wind::South,
            deposits(1, 2),
        );
        assert_eq!(d.score, 1000);
        assert_eq!(d.payments, Seats::from([0, 3300, 0, -1300]));
    }

    fn yakuman(total: u8, pao: Option<(Wind, YakumanMultiple)>) -> Base {
        Base::Yakuman {
            total: YakumanCount::new(total).unwrap(),
            pao: pao.map(|(seat, count)| Pao { seat, count }),
        }
    }

    #[test]
    fn pao_pays_for_its_yakuman() {
        let base = yakuman(1, Some((Wind::North, YakumanMultiple::Single)));
        let d = get_defen(base, &Rule::default(), None, Wind::East, deposits(1, 1));
        assert_eq!(d.score, 48000);
        assert_eq!(d.payments, Seats::from([49300, 0, 0, -48300]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Across),
            Wind::East,
            deposits(1, 1),
        );
        assert_eq!(d.score, 48000);
        assert_eq!(d.payments, Seats::from([49300, 0, -24300, -24000]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Prev),
            Wind::East,
            deposits(1, 1),
        );
        assert_eq!(d.payments, Seats::from([49300, 0, 0, -48300]));
    }

    #[test]
    fn pao_pays_only_for_its_own_yakuman() {
        let base = yakuman(3, Some((Wind::West, YakumanMultiple::Double)));
        let d = get_defen(base, &Rule::default(), None, Wind::South, deposits(1, 1));
        assert_eq!(d.score, 96000);
        assert_eq!(d.payments, Seats::from([-16100, 97300, -72100, -8100]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Prev),
            Wind::South,
            deposits(1, 1),
        );
        assert_eq!(d.payments, Seats::from([-64300, 97300, -32000, 0]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Next),
            Wind::South,
            deposits(1, 1),
        );
        assert_eq!(d.payments, Seats::from([0, 97300, -96300, 0]));
    }

    #[test]
    fn pao_never_pays_more_than_the_total() {
        let base = yakuman(1, Some((Wind::West, YakumanMultiple::Double)));
        let d = get_defen(base, &Rule::default(), None, Wind::South, deposits(1, 1));
        assert_eq!(d.score, 32000);
        assert_eq!(d.payments, Seats::from([0, 33300, -32300, 0]));
    }

    #[test]
    fn tsumo_payments() {
        let d = get_defen(
            Base::Han {
                han: han(1),
                fu: fu(40),
            },
            &Rule::default(),
            None,
            Wind::West,
            deposits(1, 0),
        );
        assert_eq!(d.score, 1500);
        assert_eq!(d.payments, Seats::from([-800, -500, 1800, -500]));
        let d = get_defen(
            Base::Han {
                han: han(1),
                fu: fu(40),
            },
            &Rule::default(),
            None,
            Wind::East,
            deposits(0, 1),
        );
        assert_eq!(d.score, 2100);
        assert_eq!(d.payments, Seats::from([3100, -700, -700, -700]));
    }
}
