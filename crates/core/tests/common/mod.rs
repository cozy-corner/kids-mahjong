use mahjong_core::rule::Rule;
use mahjong_core::{
    Deposits, Dragon, FanpaiKind, FourWinds, Fu, GuoshiWait, Han, Hand, Heavenly, Honba, HuleParam,
    HuleValue, JiulianWait, LastTile, Relative, Riichi, RiichiKind, RiichiSticks, Ron, Seats,
    Shanten, SiankeWait, Tile, Value, Win, Wind, Yaku, YakumanCount, YakumanMultiple,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawCase {
    q: Vec<String>,
    x: [i8; 3],
}

#[allow(dead_code)]
pub struct Case {
    pub hand: Hand,
    pub regular: Shanten,
    pub kokushi: Option<Shanten>,
    pub chiitoi: Option<Shanten>,
}

#[allow(dead_code)]
pub fn load_cases(json: &str) -> Vec<Case> {
    let raw: Vec<RawCase> = serde_json::from_str(json).unwrap();
    raw.into_iter()
        .map(|c| {
            let [regular, kokushi, chiitoi] = c.x.map(|n| Shanten::new(n).unwrap());
            Case {
                hand: Hand::from_notation(&c.q.concat()).unwrap(),
                regular,
                kokushi: Some(kokushi),
                chiitoi: Some(chiitoi),
            }
        })
        .collect()
}

#[derive(Deserialize)]
struct RawHuleCase {
    #[serde(rename = "in")]
    input: RawHuleInput,
    out: Option<RawHuleOutput>,
}

#[derive(Deserialize)]
struct RawHuleInput {
    shoupai: String,
    rongpai: Option<String>,
    param: RawHuleParam,
}

#[derive(Deserialize)]
struct RawHuleParam {
    zhuangfeng: usize,
    menfeng: usize,
    hupai: RawHupaiFlags,
    baopai: Vec<String>,
    fubaopai: Vec<String>,
    jicun: RawJicun,
}

#[derive(Deserialize)]
struct RawHupaiFlags {
    #[serde(default)]
    lizhi: u8,
    #[serde(default)]
    yifa: bool,
    #[serde(default)]
    qianggang: bool,
    #[serde(default)]
    lingshang: bool,
    #[serde(default)]
    haidi: u8,
    #[serde(default)]
    tianhu: u8,
}

#[derive(Deserialize)]
struct RawJicun {
    changbang: u16,
    lizhibang: u16,
}

#[derive(Deserialize)]
struct RawHupai {
    name: String,
    fanshu: serde_json::Value,
}

#[derive(Deserialize)]
struct RawHuleOutput {
    hupai: Vec<RawHupai>,
    fu: Option<u8>,
    fanshu: Option<u8>,
    damanguan: Option<u8>,
    defen: i32,
    fenpei: [i32; 4],
}

#[allow(dead_code)]
pub struct HuleExpected {
    pub yaku: Vec<(Yaku, Value)>,
    pub value: HuleValue,
    pub score: i32,
    pub payments: Seats<i32>,
}

#[allow(dead_code)]
pub struct HuleCase {
    pub hand: Hand,
    pub win: Win,
    pub param: HuleParam,
    pub expected: Option<HuleExpected>,
}

fn wind(n: usize) -> Wind {
    Wind::ALL[n]
}

fn tiles(v: &[String]) -> Vec<Tile> {
    v.iter().map(|s| Tile::parse(s).unwrap()).collect()
}

fn ron(s: &str) -> Ron {
    let (tile, from) = s.split_at(2);
    let from = match from {
        "+" => Relative::Next,
        "=" => Relative::Across,
        "-" => Relative::Prev,
        _ => panic!("{s}"),
    };
    Ron {
        tile: Tile::parse(tile).unwrap(),
        from,
    }
}

fn yaku(name: &str) -> Option<Yaku> {
    let winds = [
        ("東", Wind::East),
        ("南", Wind::South),
        ("西", Wind::West),
        ("北", Wind::North),
    ];
    if let Some((kind, w)) = name.split_once(' ') {
        let dragon = |h| Some(Yaku::Fanpai(FanpaiKind::Dragon(h)));
        let wind = winds.iter().find(|(n, _)| *n == w).map(|(_, w)| *w);
        return match kind {
            "場風" => Some(Yaku::Fanpai(FanpaiKind::RoundWind(wind?))),
            "自風" => Some(Yaku::Fanpai(FanpaiKind::SeatWind(wind?))),
            "翻牌" => match w {
                "白" => dragon(Dragon::White),
                "發" => dragon(Dragon::Green),
                "中" => dragon(Dragon::Red),
                _ => None,
            },
            _ => None,
        };
    }
    Some(match name {
        "立直" => Yaku::Lizhi,
        "ダブル立直" => Yaku::DoubleLizhi,
        "一発" => Yaku::Yifa,
        "海底摸月" => Yaku::Haidi(LastTile::Haitei),
        "河底撈魚" => Yaku::Haidi(LastTile::Houtei),
        "嶺上開花" => Yaku::Lingshang,
        "槍槓" => Yaku::Qianggang,
        "門前清自摸和" => Yaku::Menqianqing,
        "平和" => Yaku::Pinghu,
        "断幺九" => Yaku::Duanyaojiu,
        "一盃口" => Yaku::Yibeikou,
        "三色同順" => Yaku::Sansetongshun,
        "一気通貫" => Yaku::Yiqitongguan,
        "混全帯幺九" => Yaku::Hunquandaiyaojiu,
        "七対子" => Yaku::Qiduizi,
        "対々和" => Yaku::Duiduihu,
        "三暗刻" => Yaku::Sananke,
        "三槓子" => Yaku::Sangangzi,
        "三色同刻" => Yaku::Sansetongke,
        "混老頭" => Yaku::Hunlaotou,
        "小三元" => Yaku::Xiaosanyuan,
        "混一色" => Yaku::Hunyise,
        "純全帯幺九" => Yaku::Chunquandaiyaojiu,
        "二盃口" => Yaku::Erbeikou,
        "清一色" => Yaku::Qingyise,
        "天和" => Yaku::Tianhu(Heavenly::Tenhou),
        "地和" => Yaku::Tianhu(Heavenly::Chiihou),
        "国士無双" => Yaku::Guoshiwushuang(GuoshiWait::Single),
        "国士無双十三面" => Yaku::Guoshiwushuang(GuoshiWait::Thirteen),
        "四暗刻" => Yaku::Sianke(SiankeWait::Shanpon),
        "四暗刻単騎" => Yaku::Sianke(SiankeWait::Tanki),
        "大三元" => Yaku::Dasanyuan,
        "小四喜" => Yaku::Sixihu(FourWinds::Little),
        "大四喜" => Yaku::Sixihu(FourWinds::Big),
        "字一色" => Yaku::Ziyise,
        "緑一色" => Yaku::Lvyise,
        "清老頭" => Yaku::Qinglaotou,
        "四槓子" => Yaku::Sigangzi,
        "九蓮宝燈" => Yaku::Jiulianbaodeng(JiulianWait::Single),
        "純正九蓮宝燈" => Yaku::Jiulianbaodeng(JiulianWait::Nine),
        "ドラ" => Yaku::Baopai,
        "赤ドラ" => Yaku::Hongpai,
        "裏ドラ" => Yaku::Fubaopai,
        _ => return None,
    })
}

fn han(n: u64) -> Han {
    Han::new(u32::try_from(n).unwrap()).unwrap()
}

fn value(fanshu: &serde_json::Value) -> Value {
    match fanshu {
        serde_json::Value::Number(n) => Value::Han(han(n.as_u64().unwrap())),
        serde_json::Value::String(s) => Value::Yakuman(match s.as_str() {
            "*" => YakumanMultiple::Single,
            "**" => YakumanMultiple::Double,
            _ => panic!("{s}"),
        }),
        other => panic!("{other}"),
    }
}

fn win(rongpai: Option<&str>, h: &RawHupaiFlags) -> Win {
    match (rongpai.map(ron), h.lingshang, h.qianggang, h.haidi) {
        (None, false, false, 0) => match h.tianhu {
            0 => Win::Tsumo,
            1 => Win::Heavenly(Heavenly::Tenhou),
            2 => Win::Heavenly(Heavenly::Chiihou),
            n => panic!("tianhu {n}"),
        },
        (None, true, false, 0) => Win::Rinshan,
        (None, false, false, 1) => Win::Haitei,
        (Some(r), false, false, 0) => Win::Ron(r),
        (Some(r), false, true, 0) => Win::Chankan(r),
        (Some(r), false, false, 2) => Win::Houtei(r),
        _ => panic!("win situation {rongpai:?}"),
    }
}

fn param(raw: &RawHuleParam) -> HuleParam {
    let h = &raw.hupai;
    let kind = match h.lizhi {
        0 => None,
        1 => Some(RiichiKind::Single),
        2 => Some(RiichiKind::Double),
        n => panic!("lizhi {n}"),
    };
    let riichi = match kind {
        Some(kind) => Some(Riichi {
            kind,
            ippatsu: h.yifa,
            ura_dora: tiles(&raw.fubaopai),
        }),
        None => {
            assert!(!h.yifa && raw.fubaopai.is_empty());
            None
        }
    };
    HuleParam::new(
        Rule::default(),
        wind(raw.zhuangfeng),
        wind(raw.menfeng),
        tiles(&raw.baopai),
        riichi,
        Deposits {
            honba: Honba::new(raw.jicun.changbang),
            riichi_sticks: RiichiSticks::new(raw.jicun.lizhibang),
        },
    )
    .unwrap()
}

fn expected(raw: RawHuleOutput) -> HuleExpected {
    HuleExpected {
        yaku: raw
            .hupai
            .iter()
            .map(|h| {
                let y = yaku(&h.name).unwrap_or_else(|| panic!("yaku {}", h.name));
                (y, value(&h.fanshu))
            })
            .collect(),
        value: match (raw.fanshu, raw.fu, raw.damanguan) {
            (None, None, Some(n)) => HuleValue::Yakuman(YakumanCount::new(n).unwrap()),
            (Some(n), Some(fu), None) => HuleValue::Han {
                han: han(n.into()),
                fu: Fu::new(fu).unwrap(),
            },
            other => panic!("value {other:?}"),
        },
        score: raw.defen,
        payments: Seats::from(raw.fenpei),
    }
}

fn hand(shoupai: &str, riichi: bool) -> Hand {
    if !riichi {
        return Hand::from_notation(shoupai).unwrap();
    }
    let (concealed, melds) = shoupai.split_at(shoupai.find(',').unwrap_or(shoupai.len()));
    Hand::from_notation(&format!("{concealed}*{melds}")).unwrap()
}

#[allow(dead_code)]
pub fn load_hule_cases(json: &str) -> Vec<HuleCase> {
    let raw: Vec<RawHuleCase> = serde_json::from_str(json).unwrap();
    raw.into_iter()
        .map(|c| HuleCase {
            hand: hand(&c.input.shoupai, c.input.param.hupai.lizhi > 0),
            win: win(c.input.rongpai.as_deref(), &c.input.param.hupai),
            param: param(&c.input.param),
            expected: c.out.map(expected),
        })
        .collect()
}
