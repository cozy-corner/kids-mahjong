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
    Dragon(Honor),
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
    Baopai,
    Hongpai,
    Fubaopai,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Han(u8),
    Yakuman(u8),
}
