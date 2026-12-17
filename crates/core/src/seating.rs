//! 局ごとの席順。

use crate::hule::Deposits;
use crate::seat::{PlayerId, Wind};

/// 局数（東一局なら0）。0〜3。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Jushu(u8);

impl Jushu {
    /// 全4局。
    pub const ALL: [Jushu; 4] = [Jushu(0), Jushu(1), Jushu(2), Jushu(3)];

    /// `n` から局数を作る。3を超えれば `None`。
    pub fn new(n: u8) -> Option<Jushu> {
        (n < 4).then_some(Jushu(n))
    }

    /// 局数を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }
}

/// 局。場風、局数、積まれた点棒。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Round {
    /// 場風。
    pub zhuangfeng: Wind,
    /// 局数。
    pub jushu: Jushu,
    /// 積み棒と供託。
    pub deposits: Deposits,
}

/// 起家と局数から決まる、固定の席（`PlayerId`）とその局の門風（`Wind`）の対応。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seating {
    qijia: PlayerId,
    jushu: Jushu,
}

impl Seating {
    /// 起家 `qijia` の対局の、`jushu` 局目の席順。
    pub fn new(qijia: PlayerId, jushu: Jushu) -> Seating {
        Seating { qijia, jushu }
    }

    /// 席 `id` のその局の門風。
    pub fn menfeng(self, id: PlayerId) -> Wind {
        Wind::ALL[(usize::from(id.get()) + 8
            - usize::from(self.qijia.get())
            - usize::from(self.jushu.get()))
            % 4]
    }

    /// 門風 `menfeng` に座る席。
    pub fn player_id(self, menfeng: Wind) -> PlayerId {
        let n =
            (usize::from(self.qijia.get()) + usize::from(self.jushu.get()) + menfeng as usize) % 4;
        PlayerId::ALL[n]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> PlayerId {
        PlayerId::new(n).unwrap()
    }

    fn jushu(n: u8) -> Jushu {
        Jushu::new(n).unwrap()
    }

    #[test]
    fn jushu_is_range_checked() {
        assert_eq!(Jushu::new(3).map(Jushu::get), Some(3));
        assert_eq!(Jushu::new(4), None);
    }

    fn menfeng(qijia: u8, jushu_n: u8) -> [Wind; 4] {
        let s = Seating::new(id(qijia), jushu(jushu_n));
        PlayerId::ALL.map(|i| s.menfeng(i))
    }

    /// 起家: 仮東、東一局
    #[test]
    fn menfeng_first_round_of_first_dealer_zero() {
        use Wind::*;
        assert_eq!(menfeng(0, 0), [East, South, West, North]);
    }

    /// 起家: 仮東、東二局
    #[test]
    fn menfeng_second_round_of_first_dealer_zero() {
        use Wind::*;
        assert_eq!(menfeng(0, 1), [North, East, South, West]);
    }

    /// 起家: 仮南、東一局
    #[test]
    fn menfeng_first_round_of_first_dealer_one() {
        use Wind::*;
        assert_eq!(menfeng(1, 0), [North, East, South, West]);
    }

    #[test]
    fn menfeng_and_player_id_are_inverse_for_every_combination() {
        for qijia in PlayerId::ALL {
            for j in Jushu::ALL {
                let s = Seating::new(qijia, j);
                for i in PlayerId::ALL {
                    assert_eq!(s.player_id(s.menfeng(i)), i);
                }
                for w in Wind::ALL {
                    assert_eq!(s.menfeng(s.player_id(w)), w);
                }
            }
        }
    }
}
