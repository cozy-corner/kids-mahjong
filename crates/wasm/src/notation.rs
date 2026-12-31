//! 電脳麻将の表記との変換。

use mahjong_core::rule::{
    DealerContinuation, Extension, GameLength, Kuikae, RankPoint, RankPoints,
    RedTiles as CoreRedTiles, RiichiAnkan, Rule as CoreRule, SimultaneousWins, StartingPoints,
};
use mahjong_core::tile::NPai;
use mahjong_core::{
    Call, Discard, DiscardFrom, DiscardKind, Discarded, Dragon, FanpaiKind, FourWinds, Fulou,
    GuoshiWait, Heavenly, HudiItem as CoreHudiItem, HuleDetail, HuleValue, JiulianWait, Kan,
    LastTile, Message, OpenHand, ParseError, PingjuKind, PlayerId, Relative, ShoupaiView,
    SiankeWait, Tile, Value, Wind, Yaku, YakumanCount,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use tsify::Tsify;

/// 手牌。伏せた牌は `_`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
#[tsify(missing_as_null)]
pub struct Shoupai {
    /// ツモ牌を除く手の内の牌。理牌順。
    pub bingpai: Vec<String>,
    /// ツモ牌。
    pub zimo: Option<String>,
    /// 副露の面子。
    pub fulou: Vec<String>,
    /// リーチをかけているか。
    pub lizhi: bool,
}

/// 役の名前。値を持つ役は、値ごとに1つの名前にする。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Tsify)]
pub enum YakuName {
    Lizhi,
    DoubleLizhi,
    Yifa,
    Haitei,
    Houtei,
    Lingshang,
    Qianggang,
    Menqianqing,
    ZhuangfengEast,
    ZhuangfengSouth,
    ZhuangfengWest,
    ZhuangfengNorth,
    MenfengEast,
    MenfengSouth,
    MenfengWest,
    MenfengNorth,
    FanpaiWhite,
    FanpaiGreen,
    FanpaiRed,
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
    Tenhou,
    Chiihou,
    Guoshiwushuang,
    GuoshiwushuangThirteen,
    Sianke,
    SiankeTanki,
    Dasanyuan,
    Xiaosixi,
    Dasixi,
    Ziyise,
    Lvyise,
    Qinglaotou,
    Sigangzi,
    Jiulianbaodeng,
    JiulianbaodengNine,
    Baopai,
    Hongpai,
    Fubaopai,
}

/// 符の内訳の項目。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Tsify)]
pub enum HudiItem {
    Fudi,
    MenqianRong,
    Zimo,
    Ankezi,
    FulouKezi,
    RongKezi,
    Jiangpai,
    Zhuangfeng,
    Menfeng,
    Kanzhang,
    Bianzhang,
    Danqi,
    Qiduizi,
}

/// 符の内訳の1行。`hulepai` は、和了牌が `tiles` の何番目か。`fulou` は副露の表記。`yaojiu` は刻子・槓子の牌が幺九牌か。
#[allow(missing_docs)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
pub struct HudiRow {
    item: HudiItem,
    fu: u8,
    tiles: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hulepai: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fulou: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[tsify(optional)]
    yaojiu: bool,
}

/// 流局の名前。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Tsify)]
pub enum PingjuName {
    Exhaustive,
    NagashiMangan,
    KyuushuKyuuhai,
    FourWinds,
    FourKan,
    FourRiichi,
    TripleRon,
}

/// 成立した役1つ。`fanshu` と `damanguan` はどちらか一方。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
pub struct Hupai {
    /// 役の名前。
    pub name: YakuName,
    /// 翻。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fanshu: Option<u32>,
    /// 役満の倍数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damanguan: Option<u8>,
}

/// 発声の名前。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Tsify)]
#[serde(rename_all = "lowercase")]
pub enum UtteranceName {
    Chi,
    Peng,
    Gang,
    Lizhi,
    Rong,
    Zimo,
}

/// 発声。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Tsify)]
pub struct Utterance {
    /// 名前。
    pub name: UtteranceName,
    /// 発した席の門風。
    pub l: u8,
}

/// 通知。
#[allow(missing_docs)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Tsify)]
#[tsify(missing_as_null)]
#[serde(rename_all = "lowercase")]
pub enum Msg {
    Kaiju {
        id: u8,
        qijia: u8,
    },
    Qipai {
        zhuangfeng: u8,
        jushu: u8,
        changbang: u16,
        lizhibang: u16,
        defen: [i32; 4],
        baopai: String,
        shoupai: [Option<Shoupai>; 4],
    },
    Zimo {
        l: u8,
        p: String,
    },
    Gangzimo {
        l: u8,
        p: String,
    },
    Dapai {
        l: u8,
        p: String,
    },
    Fulou {
        l: u8,
        m: String,
    },
    Gang {
        l: u8,
        m: String,
    },
    Kaigang {
        baopai: String,
    },
    Hule {
        l: u8,
        shoupai: Shoupai,
        baojia: Option<u8>,
        fubaopai: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        fu: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        fanshu: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        damanguan: Option<u8>,
        defen: i32,
        hupai: Vec<Hupai>,
        fenpei: [i32; 4],
        hudi: Vec<HudiRow>,
        #[serde(skip_serializing_if = "Option::is_none")]
        hudi_total: Option<u8>,
    },
    Pingju {
        name: PingjuName,
        shoupai: [Option<Shoupai>; 4],
        fenpei: [i32; 4],
    },
    Jieju {
        defen: [i32; 4],
        rank: [u8; 4],
        point: [String; 4],
    },
}

/// `"-"` だけを表す値。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Tsify)]
pub enum Dash {
    /// `"-"`。
    #[serde(rename = "-")]
    Dash,
}

/// 何も持たない返答の中身。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Tsify)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// 画面から受ける返答。
#[allow(missing_docs)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Tsify)]
#[serde(untagged, deny_unknown_fields)]
pub enum Reply {
    Hule { hule: Dash },
    Daopai { daopai: Dash },
    Gang { gang: String },
    Fulou { fulou: String },
    Dapai { dapai: String },
    // TypeScript の `{}` はどんな値も受けるので、型を指定する。
    None(#[tsify(type = "Record<string, never>")] Empty),
}

/// 打牌の表記。ツモ切りは `_`、リーチは `*`。
pub(crate) fn discard(discard: Discard, kind: DiscardKind) -> String {
    let mut p = discard.tile.to_string();
    if discard.from == DiscardFrom::Drawn {
        p.push('_');
    }
    if kind == DiscardKind::Riichi {
        p.push('*');
    }
    p
}

pub(crate) fn mianzi(fulou: impl Into<Fulou>) -> String {
    fulou.into().to_string()
}

pub(crate) fn tiles(tiles: &[Tile]) -> Vec<String> {
    tiles.iter().map(Tile::to_string).collect()
}

/// 見えている手牌。
pub(crate) fn shoupai(shoupai: &impl ShoupaiView) -> Shoupai {
    let mut bingpai = shoupai.concealed_tiles();
    let zimo = shoupai.drawn_tile();
    if let Some(pos) = zimo.and_then(|zimo| bingpai.iter().position(|&t| t == zimo)) {
        bingpai.remove(pos);
    }
    Shoupai {
        bingpai: tiles(&bingpai),
        zimo: zimo.map(|t| t.to_string()),
        fulou: shoupai.melds().iter().map(ToString::to_string).collect(),
        lizhi: shoupai.is_riichi(),
    }
}

/// 伏せた手牌。
pub(crate) fn hidden(shoupai: &OpenHand) -> Shoupai {
    let zimo = shoupai.has_zimo();
    let concealed = usize::from(shoupai.concealed()) - usize::from(zimo);
    Shoupai {
        bingpai: vec!["_".to_string(); concealed],
        zimo: zimo.then(|| "_".to_string()),
        fulou: shoupai.melds().iter().map(ToString::to_string).collect(),
        lizhi: shoupai.is_riichi(),
    }
}

/// 河の牌の表記。
pub(crate) fn discarded(discarded: &Discarded) -> String {
    let mut p = discard(discarded.discard, discarded.kind);
    p.extend(discarded.called_from.map(Relative::symbol));
    p
}

/// 席 `own` に届いた通知を変換する。`own` はその通知の局の門風で、配牌では卓に反映した後の値。
pub fn msg(message: &Message, own: Wind) -> Msg {
    match message {
        Message::Kaiju(kaiju) => Msg::Kaiju {
            id: kaiju.id.get(),
            qijia: kaiju.qijia.get(),
        },
        Message::Qipai(qipai) => Msg::Qipai {
            zhuangfeng: l(qipai.round.zhuangfeng),
            jushu: qipai.round.jushu.get(),
            changbang: qipai.round.deposits.honba,
            lizhibang: qipai.round.deposits.riichi_sticks,
            defen: Wind::ALL.map(|wind| qipai.defen[wind]),
            baopai: qipai.baopai.to_string(),
            shoupai: Wind::ALL.map(|wind| (wind == own).then(|| shoupai(&qipai.shoupai))),
        },
        Message::Zimo(zimo) => Msg::Zimo {
            l: l(zimo.menfeng),
            p: zimo.tile.map_or_else(String::new, |t| t.to_string()),
        },
        Message::Gangzimo(zimo) => Msg::Gangzimo {
            l: l(zimo.menfeng),
            p: zimo.tile.map_or_else(String::new, |t| t.to_string()),
        },
        Message::Dapai(dapai) => Msg::Dapai {
            l: l(dapai.menfeng),
            p: discard(dapai.discard, dapai.kind),
        },
        Message::Fulou(fulou) => Msg::Fulou {
            l: l(fulou.menfeng),
            m: mianzi(fulou.m),
        },
        Message::Gang(gang) => Msg::Gang {
            l: l(gang.menfeng),
            m: mianzi(gang.m),
        },
        Message::Kaigang(kaigang) => Msg::Kaigang {
            baopai: kaigang.baopai.to_string(),
        },
        Message::Hule(hule) => {
            let (fu, fanshu, damanguan) = match hule.result.value() {
                HuleValue::Han { han, fu } => (Some(fu.get()), Some(han.get()), None),
                HuleValue::Yakuman(count) => (None, None, Some(count.get())),
            };
            let (hudi, hudi_total) = match &hule.result.detail {
                HuleDetail::Han { hudi, .. } => (
                    hudi.rows().iter().map(hudi_row).collect(),
                    Some(hudi.total()),
                ),
                HuleDetail::Yakuman(_) => (Vec::new(), None),
            };
            Msg::Hule {
                l: l(hule.menfeng),
                shoupai: shoupai(&hule.shoupai),
                baojia: hule.baojia.map(l),
                fubaopai: hule.fubaopai.as_deref().map(tiles),
                fu,
                fanshu,
                damanguan,
                defen: hule.result.score,
                hupai: hule.result.yaku.iter().map(hupai).collect(),
                fenpei: Wind::ALL.map(|wind| hule.result.fenpei[wind]),
                hudi,
                hudi_total,
            }
        }
        Message::Pingju(pingju) => Msg::Pingju {
            name: pingju_name(pingju.kind),
            shoupai: Wind::ALL.map(|wind| pingju.shoupai[wind].as_ref().map(shoupai)),
            fenpei: Wind::ALL.map(|wind| pingju.fenpei[wind]),
        },
        Message::Jieju(jieju) => Msg::Jieju {
            defen: PlayerId::ALL.map(|id| jieju.defen[id]),
            rank: PlayerId::ALL.map(|id| jieju.rank[id].get()),
            point: PlayerId::ALL.map(|id| point(jieju.point[id])),
        },
    }
}

/// 門風の番号。
pub(crate) fn l(menfeng: Wind) -> u8 {
    menfeng as u8
}

fn point(point: RankPoint) -> String {
    match point {
        RankPoint::Whole(n) => n.to_string(),
        RankPoint::Tenths(n) => {
            let sign = if n < 0 { "-" } else { "" };
            let n = n.unsigned_abs();
            format!("{sign}{}.{}", n / 10, n % 10)
        }
    }
}

fn hupai(&(yaku, value): &(Yaku, Value)) -> Hupai {
    let (fanshu, damanguan) = match value {
        Value::Han(han) => (Some(han.get()), None),
        Value::Yakuman(multiple) => (None, Some(YakumanCount::from(multiple).get())),
    };
    Hupai {
        name: yaku_name(yaku),
        fanshu,
        damanguan,
    }
}

fn hudi_row(row: &mahjong_core::HudiRow) -> HudiRow {
    HudiRow {
        item: match row.item() {
            CoreHudiItem::Fudi => HudiItem::Fudi,
            CoreHudiItem::MenqianRong => HudiItem::MenqianRong,
            CoreHudiItem::Zimo => HudiItem::Zimo,
            CoreHudiItem::Ankezi => HudiItem::Ankezi,
            CoreHudiItem::FulouKezi => HudiItem::FulouKezi,
            CoreHudiItem::RongKezi => HudiItem::RongKezi,
            CoreHudiItem::Jiangpai => HudiItem::Jiangpai,
            CoreHudiItem::Zhuangfeng => HudiItem::Zhuangfeng,
            CoreHudiItem::Menfeng => HudiItem::Menfeng,
            CoreHudiItem::Kanzhang => HudiItem::Kanzhang,
            CoreHudiItem::Bianzhang => HudiItem::Bianzhang,
            CoreHudiItem::Danqi => HudiItem::Danqi,
            CoreHudiItem::Qiduizi => HudiItem::Qiduizi,
        },
        fu: row.fu(),
        tiles: tiles(row.tiles()),
        hulepai: row
            .hulepai()
            .map(|at| u8::try_from(at).expect("a group has at most 4 tiles")),
        fulou: row.fulou().map(mianzi),
        yaojiu: row.yaojiu(),
    }
}

fn yaku_name(yaku: Yaku) -> YakuName {
    use YakuName as Name;
    match yaku {
        Yaku::Lizhi => Name::Lizhi,
        Yaku::DoubleLizhi => Name::DoubleLizhi,
        Yaku::Yifa => Name::Yifa,
        Yaku::Haidi(LastTile::Haitei) => Name::Haitei,
        Yaku::Haidi(LastTile::Houtei) => Name::Houtei,
        Yaku::Lingshang => Name::Lingshang,
        Yaku::Qianggang => Name::Qianggang,
        Yaku::Menqianqing => Name::Menqianqing,
        Yaku::Fanpai(FanpaiKind::RoundWind(wind)) => match wind {
            Wind::East => Name::ZhuangfengEast,
            Wind::South => Name::ZhuangfengSouth,
            Wind::West => Name::ZhuangfengWest,
            Wind::North => Name::ZhuangfengNorth,
        },
        Yaku::Fanpai(FanpaiKind::SeatWind(wind)) => match wind {
            Wind::East => Name::MenfengEast,
            Wind::South => Name::MenfengSouth,
            Wind::West => Name::MenfengWest,
            Wind::North => Name::MenfengNorth,
        },
        Yaku::Fanpai(FanpaiKind::Dragon(dragon)) => match dragon {
            Dragon::White => Name::FanpaiWhite,
            Dragon::Green => Name::FanpaiGreen,
            Dragon::Red => Name::FanpaiRed,
        },
        Yaku::Pinghu => Name::Pinghu,
        Yaku::Duanyaojiu => Name::Duanyaojiu,
        Yaku::Yibeikou => Name::Yibeikou,
        Yaku::Sansetongshun => Name::Sansetongshun,
        Yaku::Yiqitongguan => Name::Yiqitongguan,
        Yaku::Hunquandaiyaojiu => Name::Hunquandaiyaojiu,
        Yaku::Qiduizi => Name::Qiduizi,
        Yaku::Duiduihu => Name::Duiduihu,
        Yaku::Sananke => Name::Sananke,
        Yaku::Sangangzi => Name::Sangangzi,
        Yaku::Sansetongke => Name::Sansetongke,
        Yaku::Hunlaotou => Name::Hunlaotou,
        Yaku::Xiaosanyuan => Name::Xiaosanyuan,
        Yaku::Hunyise => Name::Hunyise,
        Yaku::Chunquandaiyaojiu => Name::Chunquandaiyaojiu,
        Yaku::Erbeikou => Name::Erbeikou,
        Yaku::Qingyise => Name::Qingyise,
        Yaku::Tianhu(Heavenly::Tenhou) => Name::Tenhou,
        Yaku::Tianhu(Heavenly::Chiihou) => Name::Chiihou,
        Yaku::Guoshiwushuang(GuoshiWait::Single) => Name::Guoshiwushuang,
        Yaku::Guoshiwushuang(GuoshiWait::Thirteen) => Name::GuoshiwushuangThirteen,
        Yaku::Sianke(SiankeWait::Shanpon) => Name::Sianke,
        Yaku::Sianke(SiankeWait::Tanki) => Name::SiankeTanki,
        Yaku::Dasanyuan => Name::Dasanyuan,
        Yaku::Sixihu(FourWinds::Little) => Name::Xiaosixi,
        Yaku::Sixihu(FourWinds::Big) => Name::Dasixi,
        Yaku::Ziyise => Name::Ziyise,
        Yaku::Lvyise => Name::Lvyise,
        Yaku::Qinglaotou => Name::Qinglaotou,
        Yaku::Sigangzi => Name::Sigangzi,
        Yaku::Jiulianbaodeng(JiulianWait::Single) => Name::Jiulianbaodeng,
        Yaku::Jiulianbaodeng(JiulianWait::Nine) => Name::JiulianbaodengNine,
        Yaku::Baopai => Name::Baopai,
        Yaku::Hongpai => Name::Hongpai,
        Yaku::Fubaopai => Name::Fubaopai,
    }
}

fn pingju_name(kind: PingjuKind) -> PingjuName {
    match kind {
        PingjuKind::Exhaustive => PingjuName::Exhaustive,
        PingjuKind::NagashiMangan => PingjuName::NagashiMangan,
        PingjuKind::KyuushuKyuuhai => PingjuName::KyuushuKyuuhai,
        PingjuKind::FourWinds => PingjuName::FourWinds,
        PingjuKind::FourKan => PingjuName::FourKan,
        PingjuKind::FourRiichi => PingjuName::FourRiichi,
        PingjuKind::TripleRon => PingjuName::TripleRon,
    }
}

/// 発声を変換する。
pub(crate) fn utterance(menfeng: Wind, utterance: mahjong_core::Utterance) -> Utterance {
    use mahjong_core::Utterance as Core;
    let name = match utterance {
        Core::Chi => UtteranceName::Chi,
        Core::Peng => UtteranceName::Peng,
        Core::Gang => UtteranceName::Gang,
        Core::Lizhi => UtteranceName::Lizhi,
        Core::Rong => UtteranceName::Rong,
        Core::Zimo => UtteranceName::Zimo,
    };
    Utterance {
        name,
        l: l(menfeng),
    }
}

/// 画面の返答を、コアの返答にする。
pub fn reply(reply: &Reply) -> Result<mahjong_core::Reply, ParseError> {
    use mahjong_core::Reply as Core;
    Ok(match reply {
        Reply::Hule { .. } => Core::Hule,
        Reply::Daopai { .. } => Core::Daopai,
        Reply::Gang { gang } => Core::Gang(match Fulou::parse(gang)? {
            Fulou::Kakan(m) => Kan::Kakan(m),
            Fulou::Ankan(m) => Kan::Ankan(m),
            _ => return Err(ParseError::InvalidFulou),
        }),
        Reply::Fulou { fulou } => Core::Fulou(match Fulou::parse(fulou)? {
            Fulou::Chi(m) => Call::Chi(m),
            Fulou::Peng(m) => Call::Peng(m),
            Fulou::Daiminkan(m) => Call::Daiminkan(m),
            _ => return Err(ParseError::InvalidFulou),
        }),
        Reply::Dapai { dapai } => {
            let (p, kind) = match dapai.strip_suffix('*') {
                Some(rest) => (rest, DiscardKind::Riichi),
                None => (dapai.as_str(), DiscardKind::Normal),
            };
            let (p, from) = match p.strip_suffix('_') {
                Some(rest) => (rest, DiscardFrom::Drawn),
                None => (p, DiscardFrom::Hand),
            };
            let tile = Tile::parse(p)?;
            Core::Dapai(Discard { tile, from }, kind)
        }
        Reply::None(Empty {}) => Core::None,
    })
}

/// 赤牌の枚数（色ごと）。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Tsify)]
pub struct RedTiles {
    pub m: u8,
    pub p: u8,
    pub s: u8,
}

/// CPU の版。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Tsify)]
pub enum Cpu {
    /// 思考ルーチン 0102。
    #[serde(rename = "0102")]
    Player0102,
    /// 思考ルーチン 0201。
    #[default]
    #[serde(rename = "0201")]
    Player0201,
}

/// 画面から受ける、CPU の席ごとの版。
#[allow(missing_docs)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Tsify)]
pub struct Cpus {
    pub xiajia: Cpu,
    pub duimian: Cpu,
    pub shangjia: Cpu,
}

/// 画面から受けるルール設定。省いた項目は初期値にする。
#[allow(missing_docs)]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Tsify)]
#[serde(default)]
pub struct Rule {
    #[serde(rename = "配給原点", skip_serializing_if = "Option::is_none")]
    pub starting_points: Option<u32>,
    #[serde(rename = "順位点", skip_serializing_if = "Option::is_none")]
    pub rank_points: Option<[String; 4]>,
    #[serde(rename = "連風牌は2符", skip_serializing_if = "Option::is_none")]
    pub double_wind_pair_two_fu: Option<bool>,
    #[serde(rename = "赤牌", skip_serializing_if = "Option::is_none")]
    pub red_tiles: Option<RedTiles>,
    #[serde(rename = "クイタンあり", skip_serializing_if = "Option::is_none")]
    pub open_tanyao: Option<bool>,
    #[serde(rename = "喰い替え許可レベル", skip_serializing_if = "Option::is_none")]
    pub kuikae: Option<u8>,
    #[serde(rename = "場数", skip_serializing_if = "Option::is_none")]
    pub game_length: Option<u8>,
    #[serde(rename = "途中流局あり", skip_serializing_if = "Option::is_none")]
    pub abortive_draws: Option<bool>,
    #[serde(rename = "流し満貫あり", skip_serializing_if = "Option::is_none")]
    pub nagashi_mangan: Option<bool>,
    #[serde(rename = "ノーテン宣言あり", skip_serializing_if = "Option::is_none")]
    pub noten_declaration: Option<bool>,
    #[serde(rename = "ノーテン罰あり", skip_serializing_if = "Option::is_none")]
    pub noten_penalty: Option<bool>,
    #[serde(rename = "最大同時和了数", skip_serializing_if = "Option::is_none")]
    pub simultaneous_wins: Option<u8>,
    #[serde(rename = "連荘方式", skip_serializing_if = "Option::is_none")]
    pub dealer_continuation: Option<u8>,
    #[serde(rename = "トビ終了あり", skip_serializing_if = "Option::is_none")]
    pub end_on_bust: Option<bool>,
    #[serde(rename = "オーラス止めあり", skip_serializing_if = "Option::is_none")]
    pub stop_at_last_round: Option<bool>,
    #[serde(rename = "延長戦方式", skip_serializing_if = "Option::is_none")]
    pub extension: Option<u8>,
    #[serde(rename = "一発あり", skip_serializing_if = "Option::is_none")]
    pub ippatsu: Option<bool>,
    #[serde(rename = "裏ドラあり", skip_serializing_if = "Option::is_none")]
    pub ura_dora: Option<bool>,
    #[serde(rename = "カンドラあり", skip_serializing_if = "Option::is_none")]
    pub kan_dora: Option<bool>,
    #[serde(rename = "カン裏あり", skip_serializing_if = "Option::is_none")]
    pub kan_ura_dora: Option<bool>,
    #[serde(rename = "カンドラ後乗せ", skip_serializing_if = "Option::is_none")]
    pub kan_dora_delayed: Option<bool>,
    #[serde(
        rename = "ツモ番なしリーチあり",
        skip_serializing_if = "Option::is_none"
    )]
    pub riichi_without_draw: Option<bool>,
    #[serde(
        rename = "リーチ後暗槓許可レベル",
        skip_serializing_if = "Option::is_none"
    )]
    pub riichi_ankan: Option<u8>,
    #[serde(rename = "役満の複合あり", skip_serializing_if = "Option::is_none")]
    pub yakuman_compound: Option<bool>,
    #[serde(rename = "ダブル役満あり", skip_serializing_if = "Option::is_none")]
    pub double_yakuman: Option<bool>,
    #[serde(rename = "数え役満あり", skip_serializing_if = "Option::is_none")]
    pub counted_yakuman: Option<bool>,
    #[serde(rename = "役満パオあり", skip_serializing_if = "Option::is_none")]
    pub yakuman_pao: Option<bool>,
    #[serde(rename = "切り上げ満貫あり", skip_serializing_if = "Option::is_none")]
    pub round_up_mangan: Option<bool>,
}

/// ルール設定の誤り。値が不正な項目の名前を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleError(pub &'static str);

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid rule item: {}", self.0)
    }
}

impl std::error::Error for RuleError {}

/// 省かれていれば `default`、あれば `convert` した値。変換できなければ `Err`。
fn item<T, U>(
    name: &'static str,
    value: Option<T>,
    default: U,
    convert: impl FnOnce(T) -> Option<U>,
) -> Result<U, RuleError> {
    match value {
        Some(value) => convert(value).ok_or(RuleError(name)),
        None => Ok(default),
    }
}

fn rank_point(text: &str) -> Option<RankPoint> {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let sign = if text.starts_with('-') { -1 } else { 1 };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, tenth) = match unsigned.split_once('.') {
        Some((whole, tenth)) => (whole, Some(tenth)),
        None => (unsigned, None),
    };
    if !digits(whole) {
        return None;
    }
    let whole: i32 = whole.parse().ok()?;
    match tenth {
        None => Some(RankPoint::Whole(sign * whole)),
        Some(tenth) if tenth.len() == 1 && digits(tenth) => {
            let tenths = whole.checked_mul(10)?.checked_add(tenth.parse().ok()?)?;
            Some(RankPoint::Tenths(sign * tenths))
        }
        Some(_) => None,
    }
}

fn rank_points([first, second, third, fourth]: [String; 4]) -> Option<RankPoints> {
    RankPoints::new(
        rank_point(&first)?,
        rank_point(&second)?,
        rank_point(&third)?,
        rank_point(&fourth)?,
    )
}

fn red_tiles(red: RedTiles) -> Option<CoreRedTiles> {
    Some(CoreRedTiles::new(
        NPai::new(red.m)?,
        NPai::new(red.p)?,
        NPai::new(red.s)?,
    ))
}

/// 画面から受けたルール設定を変換する。
pub fn rule(rule: &Rule) -> Result<CoreRule, RuleError> {
    let default = CoreRule::default();
    Ok(CoreRule {
        starting_points: item(
            "配給原点",
            rule.starting_points,
            default.starting_points,
            StartingPoints::new,
        )?,
        rank_points: item(
            "順位点",
            rule.rank_points.clone(),
            default.rank_points,
            rank_points,
        )?,
        red_tiles: item("赤牌", rule.red_tiles, default.red_tiles, red_tiles)?,
        kuikae: item(
            "喰い替え許可レベル",
            rule.kuikae,
            default.kuikae,
            |n| match n {
                0 => Some(Kuikae::Forbidden),
                1 => Some(Kuikae::Suji),
                2 => Some(Kuikae::SujiAndGenbutsu),
                _ => None,
            },
        )?,
        game_length: item("場数", rule.game_length, default.game_length, |n| match n {
            0 => Some(GameLength::OneRound),
            1 => Some(GameLength::East),
            2 => Some(GameLength::EastSouth),
            4 => Some(GameLength::Full),
            _ => None,
        })?,
        simultaneous_wins: item(
            "最大同時和了数",
            rule.simultaneous_wins,
            default.simultaneous_wins,
            |n| match n {
                1 => Some(SimultaneousWins::HeadBump),
                2 => Some(SimultaneousWins::Double),
                3 => Some(SimultaneousWins::Triple),
                _ => None,
            },
        )?,
        dealer_continuation: item(
            "連荘方式",
            rule.dealer_continuation,
            default.dealer_continuation,
            |n| match n {
                0 => Some(DealerContinuation::None),
                1 => Some(DealerContinuation::Win),
                2 => Some(DealerContinuation::Tenpai),
                3 => Some(DealerContinuation::Noten),
                _ => None,
            },
        )?,
        extension: item(
            "延長戦方式",
            rule.extension,
            default.extension,
            |n| match n {
                0 => Some(Extension::None),
                1 => Some(Extension::SuddenDeath),
                2 => Some(Extension::DealerPrioritySuddenDeath),
                3 => Some(Extension::FixedFourRounds),
                _ => None,
            },
        )?,
        riichi_ankan: item(
            "リーチ後暗槓許可レベル",
            rule.riichi_ankan,
            default.riichi_ankan,
            |n| match n {
                0 => Some(RiichiAnkan::Forbidden),
                1 => Some(RiichiAnkan::KeepShape),
                2 => Some(RiichiAnkan::KeepWaits),
                _ => None,
            },
        )?,
        double_wind_pair_two_fu: rule
            .double_wind_pair_two_fu
            .unwrap_or(default.double_wind_pair_two_fu),
        open_tanyao: rule.open_tanyao.unwrap_or(default.open_tanyao),
        abortive_draws: rule.abortive_draws.unwrap_or(default.abortive_draws),
        nagashi_mangan: rule.nagashi_mangan.unwrap_or(default.nagashi_mangan),
        noten_declaration: rule.noten_declaration.unwrap_or(default.noten_declaration),
        noten_penalty: rule.noten_penalty.unwrap_or(default.noten_penalty),
        end_on_bust: rule.end_on_bust.unwrap_or(default.end_on_bust),
        stop_at_last_round: rule
            .stop_at_last_round
            .unwrap_or(default.stop_at_last_round),
        ippatsu: rule.ippatsu.unwrap_or(default.ippatsu),
        ura_dora: rule.ura_dora.unwrap_or(default.ura_dora),
        kan_dora: rule.kan_dora.unwrap_or(default.kan_dora),
        kan_ura_dora: rule.kan_ura_dora.unwrap_or(default.kan_ura_dora),
        kan_dora_delayed: rule.kan_dora_delayed.unwrap_or(default.kan_dora_delayed),
        riichi_without_draw: rule
            .riichi_without_draw
            .unwrap_or(default.riichi_without_draw),
        yakuman_compound: rule.yakuman_compound.unwrap_or(default.yakuman_compound),
        double_yakuman: rule.double_yakuman.unwrap_or(default.double_yakuman),
        counted_yakuman: rule.counted_yakuman.unwrap_or(default.counted_yakuman),
        yakuman_pao: rule.yakuman_pao.unwrap_or(default.yakuman_pao),
        round_up_mangan: rule.round_up_mangan.unwrap_or(default.round_up_mangan),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{ankan, chi, peng};
    use mahjong_core::rule::{
        DealerContinuation, Extension, GameLength, Kuikae, RankPoints, RedTiles, RiichiAnkan, Rule,
        SimultaneousWins, StartingPoints,
    };
    use mahjong_core::tile::NPai;
    use mahjong_core::{
        Deposits, Gang, Hule, HuleParam, HuleResult, Jieju, Jushu, Kaigang, Kaiju, Pingju, Placing,
        PlayerId, Players, QipaiAll, Relative, Ron, Round, Seats, Shoupai as CoreShoupai,
        WaitingZimo, Win, ZimoAll, hule,
    };
    use serde_json::{Value as Json, json};

    fn tile(s: &str) -> Tile {
        Tile::parse(s).unwrap()
    }

    fn waiting(s: &str) -> WaitingZimo {
        match CoreShoupai::from_notation(s).unwrap() {
            CoreShoupai::WaitingZimo(shoupai) => shoupai,
            shoupai => panic!("ツモ待ちでない: {shoupai:?}"),
        }
    }

    fn json_of(message: Message) -> Json {
        serde_json::to_value(msg(&message, Wind::South)).unwrap()
    }

    fn core_reply(json: Json) -> Option<Result<mahjong_core::Reply, ParseError>> {
        serde_json::from_value::<Reply>(json)
            .ok()
            .map(|r| reply(&r))
    }

    #[test]
    fn reply_type_does_not_accept_any_value() {
        assert!(
            Reply::DECL.ends_with("| Record<string, never>;"),
            "{}",
            Reply::DECL
        );
    }

    #[test]
    fn reply_reads_each_notation() {
        let ankan = ankan("m5550");
        let peng = peng("z111=");
        assert_eq!(
            core_reply(json!({"dapai": "m0_*"})),
            Some(Ok(mahjong_core::Reply::Dapai(
                Discard {
                    tile: tile("m0"),
                    from: DiscardFrom::Drawn
                },
                DiscardKind::Riichi
            )))
        );
        assert_eq!(
            core_reply(json!({"dapai": "p3"})),
            Some(Ok(mahjong_core::Reply::Dapai(
                Discard {
                    tile: tile("p3"),
                    from: DiscardFrom::Hand
                },
                DiscardKind::Normal
            )))
        );
        assert_eq!(
            core_reply(json!({"gang": "m5550"})),
            Some(Ok(mahjong_core::Reply::Gang(ankan.into())))
        );
        assert_eq!(
            core_reply(json!({"fulou": "z111="})),
            Some(Ok(mahjong_core::Reply::Fulou(peng.into())))
        );
        assert_eq!(
            core_reply(json!({"hule": "-"})),
            Some(Ok(mahjong_core::Reply::Hule))
        );
        assert_eq!(
            core_reply(json!({"daopai": "-"})),
            Some(Ok(mahjong_core::Reply::Daopai))
        );
        assert_eq!(core_reply(json!({})), Some(Ok(mahjong_core::Reply::None)));
    }

    #[test]
    fn reply_rejects_invalid_values() {
        for json in [
            json!({"dapai": "z8"}),
            json!({"dapai": "m1*_"}),
            json!({"fulou": "m124-"}),
            json!({"fulou": "m1111"}),
            json!({"gang": "m123-"}),
        ] {
            assert!(matches!(core_reply(json.clone()), Some(Err(_))), "{json}");
        }
        for json in [
            json!({"hule": "x"}),
            json!({"foo": 1}),
            json!({"dapai": "m1", "hule": "-"}),
        ] {
            assert_eq!(core_reply(json.clone()), None, "{json}");
        }
    }

    #[test]
    fn other_seats_tiles_are_hidden() {
        let zimo = ZimoAll {
            menfeng: Wind::East,
            tile: tile("p5"),
        };
        assert_eq!(
            json_of(Message::Zimo(zimo.view_for(Wind::South))),
            json!({"zimo": {"l": 0, "p": ""}})
        );
        assert_eq!(
            json_of(Message::Gangzimo(zimo.view_for(Wind::East))),
            json!({"gangzimo": {"l": 0, "p": "p5"}})
        );

        let all = QipaiAll {
            round: Round {
                zhuangfeng: Wind::South,
                jushu: Jushu::new(2).unwrap(),
                deposits: Deposits {
                    honba: 1,
                    riichi_sticks: 2,
                },
            },
            defen: Seats::from([25000, 24000, 26000, 25000]),
            baopai: tile("m1"),
            shoupai: Seats::from([
                waiting("m123p456s789z1234"),
                waiting("m40p567s789z2233"),
                waiting("m345p678s123z4455"),
                waiting("m456p789s123z5566"),
            ]),
        };
        assert_eq!(
            json_of(Message::Qipai(all.view_for(Wind::South))),
            json!({"qipai": {
                "zhuangfeng": 1, "jushu": 2, "changbang": 1, "lizhibang": 2,
                "defen": [25000, 24000, 26000, 25000], "baopai": "m1",
                "shoupai": [null, {
                    "bingpai": ["m4", "m0", "p5", "p6", "p7", "s7", "s8", "s9",
                                "z2", "z2", "z3", "z3"],
                    "zimo": null, "fulou": [], "lizhi": false
                }, null, null]
            }})
        );
    }

    #[test]
    fn calls_are_written_with_their_notation() {
        let kaiju = Message::Kaiju(Kaiju {
            id: PlayerId::ALL[1],
            rule: Rule::default(),
            qijia: PlayerId::ALL[2],
        });
        assert_eq!(json_of(kaiju), json!({"kaiju": {"id": 1, "qijia": 2}}));
        let dapai = Message::Dapai(mahjong_core::Dapai {
            menfeng: Wind::West,
            discard: Discard {
                tile: tile("s1"),
                from: DiscardFrom::Drawn,
            },
            kind: DiscardKind::Riichi,
        });
        assert_eq!(json_of(dapai), json!({"dapai": {"l": 2, "p": "s1_*"}}));
        let chi = chi("m1-23");
        let fulou = Message::Fulou(mahjong_core::FulouMessage {
            menfeng: Wind::North,
            m: chi.into(),
        });
        assert_eq!(json_of(fulou), json!({"fulou": {"l": 3, "m": "m1-23"}}));
        let ankan = ankan("z1111");
        let gang = Message::Gang(Gang {
            menfeng: Wind::East,
            m: ankan.into(),
        });
        assert_eq!(json_of(gang), json!({"gang": {"l": 0, "m": "z1111"}}));
        let kaigang = Message::Kaigang(Kaigang { baopai: tile("z7") });
        assert_eq!(json_of(kaigang), json!({"kaigang": {"baopai": "z7"}}));
    }

    fn ron_result(shoupai: &str, win: &str) -> HuleResult {
        let param = HuleParam::new(
            Rule::default(),
            Wind::East,
            Wind::West,
            vec![tile("z1")],
            None,
            Deposits::default(),
        )
        .unwrap();
        let win = Win::Ron(Ron {
            tile: tile(win),
            from: Relative::Across,
        });
        hule(&CoreShoupai::from_notation(shoupai).unwrap(), win, &param)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn the_end_of_a_hand_is_written() {
        let hule = Message::Hule(Hule {
            menfeng: Wind::West,
            shoupai: waiting("m123p456s789z1112").zimo(tile("z2")),
            baojia: Some(Wind::East),
            fubaopai: Some(vec![tile("p0")]),
            result: ron_result("m46p234s789z66777", "m0"),
        });
        assert_eq!(
            json_of(hule),
            json!({"hule": {
                "l": 2,
                "shoupai": {
                    "bingpai": ["m1", "m2", "m3", "p4", "p5", "p6", "s7", "s8", "s9",
                                "z1", "z1", "z1", "z2"],
                    "zimo": "z2", "fulou": [], "lizhi": false
                },
                "baojia": 0, "fubaopai": ["p0"], "fu": 50, "fanshu": 2, "defen": 3200,
                "hupai": [{"name": "FanpaiRed", "fanshu": 1}, {"name": "Hongpai", "fanshu": 1}],
                "fenpei": [-3200, 0, 3200, 0],
                "hudi": [
                    {"item": "Fudi", "fu": 20, "tiles": []},
                    {"item": "MenqianRong", "fu": 10, "tiles": []},
                    {"item": "Ankezi", "fu": 8, "tiles": ["z7", "z7", "z7"], "yaojiu": true},
                    {"item": "Jiangpai", "fu": 2, "tiles": ["z6", "z6"]},
                    {"item": "Kanzhang", "fu": 2, "tiles": ["m4", "m0", "m6"], "hulepai": 1}
                ],
                "hudi_total": 42
            }})
        );
        let pingju = Message::Pingju(Pingju {
            kind: PingjuKind::Exhaustive,
            shoupai: Seats::from([None, Some(waiting("m123p456s789z1112").into()), None, None]),
            fenpei: Seats::from([-1000, 3000, -1000, -1000]),
        });
        let json = json_of(pingju);
        assert_eq!(json["pingju"]["name"], "Exhaustive");
        assert_eq!(json["pingju"]["shoupai"][0], Json::Null);
        assert_eq!(json["pingju"]["shoupai"][1]["bingpai"][12], "z2");
        let jieju = Message::Jieju(Jieju {
            defen: Players::from([40000, 30000, 20000, 10000]),
            rank: Players::from(Placing::ALL),
            point: Players::from([
                RankPoint::Whole(30),
                RankPoint::Tenths(105),
                RankPoint::Tenths(-5),
                RankPoint::Whole(-40),
            ]),
        });
        assert_eq!(
            json_of(jieju),
            json!({"jieju": {
                "defen": [40000, 30000, 20000, 10000], "rank": [1, 2, 3, 4],
                "point": ["30", "10.5", "-0.5", "-40"]
            }})
        );
    }

    fn read_rule(json: Json) -> Result<mahjong_core::rule::Rule, RuleError> {
        rule(&serde_json::from_value(json).unwrap())
    }

    #[test]
    fn an_empty_rule_is_the_default() {
        assert_eq!(read_rule(json!({})), Ok(Rule::default()));
    }

    #[test]
    fn a_rule_reads_every_item() {
        let got = read_rule(json!({
            "配給原点": 30000,
            "順位点": ["12", "4", "-4", "-12"],
            "連風牌は2符": true,
            "赤牌": { "m": 0, "p": 2, "s": 3 },
            "クイタンあり": false,
            "喰い替え許可レベル": 2,
            "場数": 4,
            "途中流局あり": false,
            "流し満貫あり": false,
            "ノーテン宣言あり": true,
            "ノーテン罰あり": false,
            "最大同時和了数": 1,
            "連荘方式": 3,
            "トビ終了あり": false,
            "オーラス止めあり": false,
            "延長戦方式": 3,
            "一発あり": false,
            "裏ドラあり": false,
            "カンドラあり": false,
            "カン裏あり": false,
            "カンドラ後乗せ": false,
            "ツモ番なしリーチあり": true,
            "リーチ後暗槓許可レベル": 0,
            "役満の複合あり": false,
            "ダブル役満あり": false,
            "数え役満あり": false,
            "役満パオあり": false,
            "切り上げ満貫あり": true,
        }));
        let count = |n| NPai::new(n).unwrap();
        let want = Rule {
            starting_points: StartingPoints::new(30000).unwrap(),
            rank_points: RankPoints::new(
                RankPoint::Whole(12),
                RankPoint::Whole(4),
                RankPoint::Whole(-4),
                RankPoint::Whole(-12),
            )
            .unwrap(),
            double_wind_pair_two_fu: true,
            red_tiles: RedTiles::new(count(0), count(2), count(3)),
            open_tanyao: false,
            kuikae: Kuikae::SujiAndGenbutsu,
            game_length: GameLength::Full,
            abortive_draws: false,
            nagashi_mangan: false,
            noten_declaration: true,
            noten_penalty: false,
            simultaneous_wins: SimultaneousWins::HeadBump,
            dealer_continuation: DealerContinuation::Noten,
            end_on_bust: false,
            stop_at_last_round: false,
            extension: Extension::FixedFourRounds,
            ippatsu: false,
            ura_dora: false,
            kan_dora: false,
            kan_ura_dora: false,
            kan_dora_delayed: false,
            riichi_without_draw: true,
            riichi_ankan: RiichiAnkan::Forbidden,
            yakuman_compound: false,
            double_yakuman: false,
            counted_yakuman: false,
            yakuman_pao: false,
            round_up_mangan: true,
        };
        assert_eq!(got, Ok(want));
    }

    #[test]
    fn rank_points_accept_a_plus_sign() {
        let points =
            |values: [&str; 4]| read_rule(json!({ "順位点": values })).unwrap().rank_points;
        assert_eq!(
            points(["+30", "+10", "-10", "-30"]).first(),
            RankPoint::Whole(30)
        );
        let decimal = points(["+30.0", "+10.0", "-10.0", "-30.5"]);
        assert_eq!(decimal.first(), RankPoint::Tenths(300));
        assert_eq!(decimal.fourth(), RankPoint::Tenths(-305));
    }

    #[test]
    fn a_missing_seat_is_an_error() {
        let json = json!({ "xiajia": "0102", "duimian": "0201" });
        assert!(serde_json::from_value::<Cpus>(json).is_err());
    }

    #[test]
    fn a_bad_value_is_an_error() {
        let points = |first: &str| json!({ "順位点": [first, "10", "-10", "-20"] });
        for (json, item) in [
            (json!({ "場数": 3 }), "場数"),
            (json!({ "喰い替え許可レベル": 3 }), "喰い替え許可レベル"),
            (json!({ "最大同時和了数": 0 }), "最大同時和了数"),
            (json!({ "連荘方式": 4 }), "連荘方式"),
            (json!({ "延長戦方式": 4 }), "延長戦方式"),
            (
                json!({ "リーチ後暗槓許可レベル": 3 }),
                "リーチ後暗槓許可レベル",
            ),
            (json!({ "赤牌": { "m": 5, "p": 1, "s": 1 } }), "赤牌"),
            (json!({ "配給原点": 100_000 }), "配給原点"),
            (points("12.25"), "順位点"),
            (points(""), "順位点"),
            (points("+-3"), "順位点"),
            (points("1."), "順位点"),
            (points("3000.1"), "順位点"),
            (points("-3001"), "順位点"),
            (points("99999999999"), "順位点"),
        ] {
            assert_eq!(read_rule(json.clone()), Err(RuleError(item)), "{json}");
        }
    }
}
