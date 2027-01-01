//! 役の識別子と、翻・役満の型。

use std::num::NonZeroU32;

use crate::seat::Wind;
use crate::tile::Zipai;

/// 最後の牌での和了の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Haidi {
    /// 海底摸月。最後の牌のツモでの和了。
    Haitei,
    /// 河底撈魚。最後の打牌でのロン。
    Houtei,
}

/// 役牌の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FanpaiKind {
    /// 場風牌。
    Zhuangfeng(Wind),
    /// 自風牌。
    Menfeng(Wind),
    /// 三元牌。
    Sanyuanpai(Sanyuanpai),
}

/// 三元牌。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sanyuanpai {
    /// 白。
    White,
    /// 發。
    Green,
    /// 中。
    Red,
}

impl Sanyuanpai {
    pub(crate) fn zipai(self) -> Zipai {
        match self {
            Sanyuanpai::White => Zipai::White,
            Sanyuanpai::Green => Zipai::Green,
            Sanyuanpai::Red => Zipai::Red,
        }
    }
}

/// 親の最初のツモと、子の最初のツモでの和了の区別。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tianhu {
    /// 天和。親の最初のツモでの和了。
    Tenhou,
    /// 地和。子の最初のツモでの和了。
    Chiihou,
}

/// 国士無双の待ちの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GuoshiWait {
    /// 国士無双。13種のうち1つが対子になる待ち。
    Single,
    /// 国士無双十三面。13種すべてを1枚ずつ持つ待ち。
    Thirteen,
}

/// 四暗刻の待ちの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiankeWait {
    /// 四暗刻。双碰（2組の対子）待ちでのツモ和了。
    Shanpon,
    /// 四暗刻単騎。雀頭の単騎待ち。
    Danqi,
}

/// 九蓮宝燈の待ちの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JiulianWait {
    /// 九蓮宝燈。
    Single,
    /// 純正九蓮宝燈。九面待ち。
    Nine,
}

/// 四喜和の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sixihu {
    /// 小四喜。風牌の3つが刻子で、残る1つが雀頭。
    Little,
    /// 大四喜。風牌の4つがすべて刻子。
    Big,
}

/// 役。役満の種類や、役の細かい成立の違いは、バリアントの値で区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Yaku {
    /// 立直。
    Lizhi,
    /// ダブル立直。
    DoubleLizhi,
    /// 一発。
    Yifa,
    /// 海底摸月・河底撈魚。
    Haidi(Haidi),
    /// 嶺上開花。
    Lingshang,
    /// 搶槓。
    Qianggang,
    /// 門前清自摸和。
    Menqianqing,
    /// 役牌。
    Fanpai(FanpaiKind),
    /// 平和。
    Pinghu,
    /// 断幺九。
    Duanyaojiu,
    /// 一盃口。
    Yibeikou,
    /// 三色同順。
    Sansetongshun,
    /// 一気通貫。
    Yiqitongguan,
    /// 混全帯幺九。
    Hunquandaiyaojiu,
    /// 七対子。
    Qiduizi,
    /// 対々和。
    Duiduihu,
    /// 三暗刻。
    Sananke,
    /// 三槓子。
    Sangangzi,
    /// 三色同刻。
    Sansetongke,
    /// 混老頭。
    Hunlaotou,
    /// 小三元。
    Xiaosanyuan,
    /// 混一色。
    Hunyise,
    /// 純全帯幺九。
    Chunquandaiyaojiu,
    /// 二盃口。
    Erbeikou,
    /// 清一色。
    Qingyise,
    /// 天和・地和。役満。
    Tianhu(Tianhu),
    /// 国士無双・国士無双十三面。役満。
    Guoshiwushuang(GuoshiWait),
    /// 四暗刻・四暗刻単騎。役満。
    Sianke(SiankeWait),
    /// 大三元。役満。
    Dasanyuan,
    /// 小四喜・大四喜。役満。
    Sixihu(Sixihu),
    /// 字一色。役満。
    Ziyise,
    /// 緑一色。役満。
    Lvyise,
    /// 清老頭。役満。
    Qinglaotou,
    /// 四槓子。役満。
    Sigangzi,
    /// 九蓮宝燈・純正九蓮宝燈。役満。
    Jiulianbaodeng(JiulianWait),
    /// ドラ。
    Baopai,
    /// 赤ドラ。
    Hongpai,
    /// 裏ドラ。
    Fubaopai,
}

/// 翻。1以上の整数で、`u32` の範囲に収まる。満貫などの段階で打ち止めにはしない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fanshu(NonZeroU32);

impl Fanshu {
    /// `n` から翻を作る。0なら `None`。
    pub const fn new(n: u32) -> Option<Fanshu> {
        match NonZeroU32::new(n) {
            Some(n) => Some(Fanshu(n)),
            None => None,
        }
    }

    /// 翻を数値で返す。
    pub fn get(self) -> u32 {
        self.0.get()
    }

    pub(crate) fn checked_add(self, other: Fanshu) -> Option<Fanshu> {
        self.0.checked_add(other.get()).map(Fanshu)
    }
}

/// 1つの役満の倍数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DamanguanMultiple {
    /// 役満（1倍）。
    Single,
    /// ダブル役満（2倍）。
    Double,
}

const DAMANGUAN_KINDS: u8 = 10;
const MAX_DAMANGUAN: u8 = DAMANGUAN_KINDS * 2;

/// 役満の倍数の合計。1〜20。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DamanguanCount(u8);

impl DamanguanCount {
    /// `n` から役満の倍数の合計を作る。1〜20の範囲外なら `None`。
    pub const fn new(n: u8) -> Option<DamanguanCount> {
        if n >= 1 && n <= MAX_DAMANGUAN {
            Some(DamanguanCount(n))
        } else {
            None
        }
    }

    /// 役満の倍数の合計を数値で返す。
    pub fn get(self) -> u8 {
        self.0
    }

    pub(crate) fn checked_add(self, multiple: DamanguanMultiple) -> Option<DamanguanCount> {
        DamanguanCount::new(self.0.checked_add(DamanguanCount::from(multiple).0)?)
    }
}

impl From<DamanguanMultiple> for DamanguanCount {
    fn from(multiple: DamanguanMultiple) -> DamanguanCount {
        match multiple {
            DamanguanMultiple::Single => DamanguanCount(1),
            DamanguanMultiple::Double => DamanguanCount(2),
        }
    }
}

/// 役1つの価値。翻か、役満の倍数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    /// 翻で数える役。
    Fanshu(Fanshu),
    /// 役満。
    Damanguan(DamanguanMultiple),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn han_is_range_checked() {
        assert_eq!(Fanshu::new(0), None);
        assert_eq!(Fanshu::new(200).map(Fanshu::get), Some(200));
        let fifty = Fanshu::new(50).unwrap();
        assert_eq!(fifty.checked_add(fifty), Fanshu::new(100));
        let max = Fanshu::new(u32::MAX).unwrap();
        assert_eq!(max.checked_add(fifty), None);
    }

    #[test]
    fn yakuman_count_is_range_checked() {
        assert_eq!(DamanguanCount::new(0), None);
        assert_eq!(DamanguanCount::new(21), None);
        let single = DamanguanCount::from(DamanguanMultiple::Single);
        assert_eq!(single.get(), 1);
        let double = single.checked_add(DamanguanMultiple::Single).unwrap();
        assert_eq!(DamanguanCount::from(DamanguanMultiple::Double), double);
        let twenty = DamanguanCount::new(20).unwrap();
        assert_eq!(twenty.checked_add(DamanguanMultiple::Single), None);
    }
}
