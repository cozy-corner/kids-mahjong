use std::num::NonZeroU32;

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
pub enum GuoshiWait {
    Single,
    Thirteen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiankeWait {
    Shanpon,
    Tanki,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JiulianWait {
    Single,
    Nine,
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
    Guoshiwushuang(GuoshiWait),
    Sianke(SiankeWait),
    Dasanyuan,
    Sixihu(FourWinds),
    Ziyise,
    Lvyise,
    Qinglaotou,
    Sigangzi,
    Jiulianbaodeng(JiulianWait),
    Baopai,
    Hongpai,
    Fubaopai,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Han(NonZeroU32);

impl Han {
    pub const fn new(n: u32) -> Option<Han> {
        match NonZeroU32::new(n) {
            Some(n) => Some(Han(n)),
            None => None,
        }
    }

    pub fn get(self) -> u32 {
        self.0.get()
    }

    pub(crate) fn checked_add(self, other: Han) -> Option<Han> {
        self.0.checked_add(other.get()).map(Han)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum YakumanMultiple {
    Single,
    Double,
}

const YAKUMAN_KINDS: u8 = 10;
const MAX_YAKUMAN: u8 = YAKUMAN_KINDS * 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YakumanCount(u8);

impl YakumanCount {
    pub const fn new(n: u8) -> Option<YakumanCount> {
        if n >= 1 && n <= MAX_YAKUMAN {
            Some(YakumanCount(n))
        } else {
            None
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub(crate) fn checked_add(self, multiple: YakumanMultiple) -> Option<YakumanCount> {
        YakumanCount::new(self.0.checked_add(YakumanCount::from(multiple).0)?)
    }

    pub(crate) fn checked_sub(self, multiple: YakumanMultiple) -> Option<YakumanCount> {
        YakumanCount::new(self.0.checked_sub(YakumanCount::from(multiple).0)?)
    }
}

impl From<YakumanMultiple> for YakumanCount {
    fn from(multiple: YakumanMultiple) -> YakumanCount {
        match multiple {
            YakumanMultiple::Single => YakumanCount(1),
            YakumanMultiple::Double => YakumanCount(2),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Han(Han),
    Yakuman(YakumanMultiple),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn han_is_range_checked() {
        assert_eq!(Han::new(0), None);
        assert_eq!(Han::new(200).map(Han::get), Some(200));
        let fifty = Han::new(50).unwrap();
        assert_eq!(fifty.checked_add(fifty), Han::new(100));
        let max = Han::new(u32::MAX).unwrap();
        assert_eq!(max.checked_add(fifty), None);
    }

    #[test]
    fn yakuman_count_is_range_checked() {
        assert_eq!(YakumanCount::new(0), None);
        assert_eq!(YakumanCount::new(21), None);
        let single = YakumanCount::from(YakumanMultiple::Single);
        assert_eq!(single.get(), 1);
        let double = single.checked_add(YakumanMultiple::Single).unwrap();
        assert_eq!(YakumanCount::from(YakumanMultiple::Double), double);
        let twenty = YakumanCount::new(20).unwrap();
        assert_eq!(twenty.checked_add(YakumanMultiple::Single), None);
        assert_eq!(double.checked_sub(YakumanMultiple::Double), None);
        assert_eq!(double.checked_sub(YakumanMultiple::Single), Some(single));
    }
}
