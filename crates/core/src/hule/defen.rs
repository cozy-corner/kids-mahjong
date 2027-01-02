use super::hudi::Fu;
use super::param::Jicun;
use crate::fulou::Relative;
use crate::hupai::{Damanguan, DamanguanMultiple, Fanshu};
use crate::rule::Rule;
use crate::seat::{Feng, Seats};

const MANGAN: i32 = 2000;

fn base_points(fanshu: Fanshu, fu: Fu, rule: &Rule) -> i32 {
    match fanshu.get() {
        13.. if rule.counted_damanguan => MANGAN * 4,
        11.. => MANGAN * 3,
        8.. => MANGAN * 2,
        6.. => MANGAN * 3 / 2,
        _ => {
            let points = i32::from(fu.get()) << (2 + fanshu.get());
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
    pub(super) defen: i32,
    pub(super) fenpei: Seats<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Baojia {
    pub(super) baojia: Feng,
    pub(super) count: DamanguanMultiple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Base {
    Fanshu {
        fanshu: Fanshu,
        fu: Fu,
    },
    Damanguan {
        total: Damanguan,
        baojia: Option<Baojia>,
    },
}

fn damanguan_base(count: Damanguan) -> i32 {
    MANGAN * 4 * i32::from(count.get())
}

pub(super) fn get_defen(
    base: Base,
    rule: &Rule,
    rong: Option<Relative>,
    menfeng: Feng,
    jicun: Jicun,
) -> Defen {
    let changbang = i32::from(jicun.changbang);
    let sticks = i32::from(jicun.lizhibang);
    let dealer = menfeng == Feng::East;
    let rate = if dealer { 6 } else { 4 };
    let mut fenpei = Seats::default();
    let mut defen = 0;
    let (rest, baojia_pays_all) = match base {
        Base::Fanshu { fanshu, fu } => (base_points(fanshu, fu, rule), None),
        Base::Damanguan {
            total,
            baojia: None,
        } => (damanguan_base(total), None),
        Base::Damanguan {
            total,
            baojia: Some(baojia),
        } => {
            let liable = Damanguan::from(baojia.count).min(total);
            let share = damanguan_base(liable) / if rong.is_some() { 2 } else { 1 };
            defen += share * rate;
            fenpei[menfeng] += share * rate;
            fenpei[baojia.baojia] -= share * rate;
            let all = rong.is_none() && liable == total;
            (damanguan_base(total) - share, all.then_some(baojia.baojia))
        }
    };
    let payer = rong.map(|from| menfeng.shift(from)).or(baojia_pays_all);
    match payer {
        Some(payer) => {
            let points = round_up(rest * rate);
            defen += points;
            fenpei[menfeng] += points + changbang * 300 + sticks * 1000;
            fenpei[payer] -= points + changbang * 300;
        }
        None => {
            let from_dealer = round_up(rest * 2);
            let from_other = round_up(rest);
            let mut points = 0;
            for feng in Feng::ALL.into_iter().filter(|w| *w != menfeng) {
                let share = if feng == Feng::East || dealer {
                    from_dealer
                } else {
                    from_other
                };
                points += share;
                fenpei[feng] -= share + changbang * 100;
            }
            defen += points;
            fenpei[menfeng] += points + changbang * 300 + sticks * 1000;
        }
    }
    Defen { defen, fenpei }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jicun(changbang: u16, lizhibang: u16) -> Jicun {
        Jicun {
            changbang,
            lizhibang,
        }
    }

    fn fanshu(n: u8) -> Fanshu {
        Fanshu::new(n.into()).unwrap()
    }

    fn fu(n: u8) -> Fu {
        Fu::new(n).unwrap()
    }

    #[test]
    fn base_points_follow_han_and_fu() {
        let rule = Rule::default();
        assert_eq!(base_points(fanshu(1), fu(30), &rule), 240);
        assert_eq!(base_points(fanshu(4), fu(30), &rule), 1920);
        assert_eq!(base_points(fanshu(3), fu(70), &rule), 2000);
        assert_eq!(base_points(fanshu(6), fu(20), &rule), 3000);
        assert_eq!(base_points(fanshu(8), fu(20), &rule), 4000);
        assert_eq!(base_points(fanshu(11), fu(20), &rule), 6000);
        assert_eq!(base_points(fanshu(13), fu(20), &rule), 8000);
        let rule = Rule {
            counted_damanguan: false,
            round_up_mangan: true,
            ..Rule::default()
        };
        assert_eq!(base_points(fanshu(4), fu(30), &rule), 2000);
        assert_eq!(base_points(fanshu(13), fu(20), &rule), 6000);
    }

    #[test]
    fn ron_payment() {
        let d = get_defen(
            Base::Fanshu {
                fanshu: fanshu(1),
                fu: fu(30),
            },
            &Rule::default(),
            Some(Relative::Across),
            Feng::South,
            jicun(1, 2),
        );
        assert_eq!(d.defen, 1000);
        assert_eq!(d.fenpei, Seats::from([0, 3300, 0, -1300]));
    }

    fn damanguan(total: u8, baojia: Option<(Feng, DamanguanMultiple)>) -> Base {
        Base::Damanguan {
            total: Damanguan::new(total).unwrap(),
            baojia: baojia.map(|(baojia, count)| Baojia { baojia, count }),
        }
    }

    #[test]
    fn pao_pays_for_its_yakuman() {
        let base = damanguan(1, Some((Feng::North, DamanguanMultiple::Single)));
        let d = get_defen(base, &Rule::default(), None, Feng::East, jicun(1, 1));
        assert_eq!(d.defen, 48000);
        assert_eq!(d.fenpei, Seats::from([49300, 0, 0, -48300]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Across),
            Feng::East,
            jicun(1, 1),
        );
        assert_eq!(d.defen, 48000);
        assert_eq!(d.fenpei, Seats::from([49300, 0, -24300, -24000]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Prev),
            Feng::East,
            jicun(1, 1),
        );
        assert_eq!(d.fenpei, Seats::from([49300, 0, 0, -48300]));
    }

    #[test]
    fn pao_pays_only_for_its_own_yakuman() {
        let base = damanguan(3, Some((Feng::West, DamanguanMultiple::Double)));
        let d = get_defen(base, &Rule::default(), None, Feng::South, jicun(1, 1));
        assert_eq!(d.defen, 96000);
        assert_eq!(d.fenpei, Seats::from([-16100, 97300, -72100, -8100]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Prev),
            Feng::South,
            jicun(1, 1),
        );
        assert_eq!(d.fenpei, Seats::from([-64300, 97300, -32000, 0]));
        let d = get_defen(
            base,
            &Rule::default(),
            Some(Relative::Next),
            Feng::South,
            jicun(1, 1),
        );
        assert_eq!(d.fenpei, Seats::from([0, 97300, -96300, 0]));
    }

    #[test]
    fn pao_never_pays_more_than_the_total() {
        let base = damanguan(1, Some((Feng::West, DamanguanMultiple::Double)));
        let d = get_defen(base, &Rule::default(), None, Feng::South, jicun(1, 1));
        assert_eq!(d.defen, 32000);
        assert_eq!(d.fenpei, Seats::from([0, 33300, -32300, 0]));
    }

    #[test]
    fn tsumo_payments() {
        let d = get_defen(
            Base::Fanshu {
                fanshu: fanshu(1),
                fu: fu(40),
            },
            &Rule::default(),
            None,
            Feng::West,
            jicun(1, 0),
        );
        assert_eq!(d.defen, 1500);
        assert_eq!(d.fenpei, Seats::from([-800, -500, 1800, -500]));
        let d = get_defen(
            Base::Fanshu {
                fanshu: fanshu(1),
                fu: fu(40),
            },
            &Rule::default(),
            None,
            Feng::East,
            jicun(0, 1),
        );
        assert_eq!(d.defen, 2100);
        assert_eq!(d.fenpei, Seats::from([3100, -700, -700, -700]));
    }
}
