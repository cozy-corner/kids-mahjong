use std::num::NonZeroU8;

use crate::seat::Wind;
use crate::tile::Honor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LastTile {
    Haitei,
    Houtei,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FanpaiKind {
    RoundWind(Wind),
    SeatWind(Wind),
    Dragon(Dragon),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dragon {
    White,
    Green,
    Red,
}

impl Dragon {
    pub(crate) fn honor(self) -> Honor {
        match self {
            Dragon::White => Honor::White,
            Dragon::Green => Honor::Green,
            Dragon::Red => Honor::Red,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Heavenly {
    Tenhou,
    Chiihou,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FourWinds {
    Little,
    Big,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Yaku {
    Lizhi,
    DoubleLizhi,
    Yifa,
    Haidi(LastTile),
    Lingshang,
    Qianggang,
    Menqianqing,
    Fanpai(FanpaiKind),
    Pinghu,
    Duanyaojiu,
    Yibeikou,
    Sansetongshun,
    Yiqitongguan,
    Hunquandaiyaojiu,
    Qiduizi,
    Duiduihu,
    Sananke,
    Sangangzi,
    Sansetongke,
    Hunlaotou,
    Xiaosanyuan,
    Hunyise,
    Chunquandaiyaojiu,
    Erbeikou,
    Qingyise,
    Tianhu(Heavenly),
    Guoshiwushuang { thirteen_wait: bool },
    Sianke { tanki: bool },
    Dasanyuan,
    Sixihu(FourWinds),
    Ziyise,
    Lvyise,
    Qinglaotou,
    Sigangzi,
    Jiulianbaodeng { pure: bool },
    Baopai,
    Hongpai,
    Fubaopai,
}

const MAX_HAN: u8 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Han(u8);

impl Han {
    pub const fn new(n: u8) -> Option<Han> {
        if n >= 1 && n <= MAX_HAN {
            Some(Han(n))
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub(crate) fn checked_add(self, other: Han) -> Option<Han> {
        Han::new(self.0.checked_add(other.0)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Han(Han),
    Yakuman(NonZeroU8),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn han_is_range_checked() {
        assert_eq!(Han::new(0), None);
        assert_eq!(Han::new(101), None);
        assert_eq!(Han::new(100).map(Han::get), Some(100));
        let fifty = Han::new(50).unwrap();
        assert_eq!(fifty.checked_add(fifty), Han::new(100));
        assert_eq!(fifty.checked_add(Han::new(51).unwrap()), None);
    }
}
