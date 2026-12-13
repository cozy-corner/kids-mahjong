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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Han(NonZeroU8),
    Yakuman(NonZeroU8),
}
