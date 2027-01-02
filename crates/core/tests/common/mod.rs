use mahjong_core::rule::Rule;
use mahjong_core::{
    Damanguan, DamanguanMultiple, FanpaiKind, Fanshu, Feng, Fu, GuoshiWait, Haidi, Hule, HuleParam,
    HuleValue, HupaiName, Jicun, JiulianWait, Lizhi, LizhiKind, Pai, Relative, Rong, Sanyuanpai,
    Seats, Shoupai, SiankeWait, Sixihu, Tianhu, Value, Xiangting,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawCase {
    q: Vec<String>,
    x: [i8; 3],
}

#[allow(dead_code)]
pub struct Case {
    pub shoupai: Shoupai,
    pub yiban: Xiangting,
    pub guoshi: Option<Xiangting>,
    pub qidui: Option<Xiangting>,
}

#[allow(dead_code)]
pub fn load_cases(json: &str) -> Vec<Case> {
    let raw: Vec<RawCase> = serde_json::from_str(json).unwrap();
    raw.into_iter()
        .map(|c| {
            let [yiban, guoshi, qidui] = c.x.map(|n| Xiangting::new(n).unwrap());
            Case {
                shoupai: Shoupai::from_notation(&c.q.concat()).unwrap(),
                yiban,
                guoshi: Some(guoshi),
                qidui: Some(qidui),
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
    pub hupai: Vec<(HupaiName, Value)>,
    pub value: HuleValue,
    pub defen: i32,
    pub fenpei: Seats<i32>,
}

#[allow(dead_code)]
pub struct HuleCase {
    pub shoupai: Shoupai,
    pub hule_kind: Hule,
    pub param: HuleParam,
    pub expected: Option<HuleExpected>,
}

fn feng(n: usize) -> Feng {
    Feng::ALL[n]
}

fn pai(v: &[String]) -> Vec<Pai> {
    v.iter().map(|s| Pai::parse(s).unwrap()).collect()
}

fn rong(s: &str) -> Rong {
    let (pai, from) = s.split_at(2);
    let from = match from {
        "+" => Relative::Next,
        "=" => Relative::Across,
        "-" => Relative::Prev,
        _ => panic!("{s}"),
    };
    Rong {
        pai: Pai::parse(pai).unwrap(),
        from,
    }
}

fn hupai(name: &str) -> Option<HupaiName> {
    let feng_list = [
        ("東", Feng::East),
        ("南", Feng::South),
        ("西", Feng::West),
        ("北", Feng::North),
    ];
    if let Some((kind, w)) = name.split_once(' ') {
        let sanyuanpai = |h| Some(HupaiName::Fanpai(FanpaiKind::Sanyuanpai(h)));
        let feng = feng_list.iter().find(|(n, _)| *n == w).map(|(_, w)| *w);
        return match kind {
            "場風" => Some(HupaiName::Fanpai(FanpaiKind::Zhuangfeng(feng?))),
            "自風" => Some(HupaiName::Fanpai(FanpaiKind::Menfeng(feng?))),
            "翻牌" => match w {
                "白" => sanyuanpai(Sanyuanpai::White),
                "發" => sanyuanpai(Sanyuanpai::Green),
                "中" => sanyuanpai(Sanyuanpai::Red),
                _ => None,
            },
            _ => None,
        };
    }
    Some(match name {
        "立直" => HupaiName::Lizhi,
        "ダブル立直" => HupaiName::DoubleLizhi,
        "一発" => HupaiName::Yifa,
        "海底摸月" => HupaiName::Haidi(Haidi::Haidimoyue),
        "河底撈魚" => HupaiName::Haidi(Haidi::Hedilaoyu),
        "嶺上開花" => HupaiName::Lingshang,
        "槍槓" => HupaiName::Qianggang,
        "門前清自摸和" => HupaiName::Menqianqing,
        "平和" => HupaiName::Pinghu,
        "断幺九" => HupaiName::Duanyaojiu,
        "一盃口" => HupaiName::Yibeikou,
        "三色同順" => HupaiName::Sansetongshun,
        "一気通貫" => HupaiName::Yiqitongguan,
        "混全帯幺九" => HupaiName::Hunquandaiyaojiu,
        "七対子" => HupaiName::Qiduizi,
        "対々和" => HupaiName::Duiduihu,
        "三暗刻" => HupaiName::Sananke,
        "三槓子" => HupaiName::Sangangzi,
        "三色同刻" => HupaiName::Sansetongke,
        "混老頭" => HupaiName::Hunlaotou,
        "小三元" => HupaiName::Xiaosanyuan,
        "混一色" => HupaiName::Hunyise,
        "純全帯幺九" => HupaiName::Chunquandaiyaojiu,
        "二盃口" => HupaiName::Erbeikou,
        "清一色" => HupaiName::Qingyise,
        "天和" => HupaiName::Tianhu(Tianhu::Tianhu),
        "地和" => HupaiName::Tianhu(Tianhu::Dihu),
        "国士無双" => HupaiName::Guoshiwushuang(GuoshiWait::Single),
        "国士無双十三面" => HupaiName::Guoshiwushuang(GuoshiWait::Thirteen),
        "四暗刻" => HupaiName::Sianke(SiankeWait::Shanpon),
        "四暗刻単騎" => HupaiName::Sianke(SiankeWait::Danqi),
        "大三元" => HupaiName::Dasanyuan,
        "小四喜" => HupaiName::Sixihu(Sixihu::Little),
        "大四喜" => HupaiName::Sixihu(Sixihu::Big),
        "字一色" => HupaiName::Ziyise,
        "緑一色" => HupaiName::Lvyise,
        "清老頭" => HupaiName::Qinglaotou,
        "四槓子" => HupaiName::Sigangzi,
        "九蓮宝燈" => HupaiName::Jiulianbaodeng(JiulianWait::Single),
        "純正九蓮宝燈" => HupaiName::Jiulianbaodeng(JiulianWait::Nine),
        "ドラ" => HupaiName::Baopai,
        "赤ドラ" => HupaiName::Hongpai,
        "裏ドラ" => HupaiName::Fubaopai,
        _ => return None,
    })
}

fn fanshu(n: u64) -> Fanshu {
    Fanshu::new(u32::try_from(n).unwrap()).unwrap()
}

fn value(json: &serde_json::Value) -> Value {
    match json {
        serde_json::Value::Number(n) => Value::Fanshu(fanshu(n.as_u64().unwrap())),
        serde_json::Value::String(s) => Value::Damanguan(match s.as_str() {
            "*" => DamanguanMultiple::Single,
            "**" => DamanguanMultiple::Double,
            _ => panic!("{s}"),
        }),
        other => panic!("{other}"),
    }
}

fn hule_kind(rongpai: Option<&str>, h: &RawHupaiFlags) -> Hule {
    match (rongpai.map(rong), h.lingshang, h.qianggang, h.haidi) {
        (None, false, false, 0) => match h.tianhu {
            0 => Hule::Zimo,
            1 => Hule::Tianhu(Tianhu::Tianhu),
            2 => Hule::Tianhu(Tianhu::Dihu),
            n => panic!("tianhu {n}"),
        },
        (None, true, false, 0) => Hule::Lingshang,
        (None, false, false, 1) => Hule::Haidimoyue,
        (Some(r), false, false, 0) => Hule::Rong(r),
        (Some(r), false, true, 0) => Hule::Qianggang(r),
        (Some(r), false, false, 2) => Hule::Hedilaoyu(r),
        _ => panic!("hule_kind situation {rongpai:?}"),
    }
}

fn param(raw: &RawHuleParam) -> HuleParam {
    let h = &raw.hupai;
    let kind = match h.lizhi {
        0 => None,
        1 => Some(LizhiKind::Single),
        2 => Some(LizhiKind::Double),
        n => panic!("lizhi {n}"),
    };
    let lizhi = match kind {
        Some(kind) => Some(Lizhi {
            kind,
            yifa: h.yifa,
            fubaopai: pai(&raw.fubaopai),
        }),
        None => {
            assert!(!h.yifa && raw.fubaopai.is_empty());
            None
        }
    };
    HuleParam::new(
        Rule::default(),
        feng(raw.zhuangfeng),
        feng(raw.menfeng),
        pai(&raw.baopai),
        lizhi,
        Jicun {
            changbang: raw.jicun.changbang,
            lizhibang: raw.jicun.lizhibang,
        },
    )
    .unwrap()
}

fn expected(raw: RawHuleOutput) -> HuleExpected {
    HuleExpected {
        hupai: raw
            .hupai
            .iter()
            .map(|h| {
                let y = hupai(&h.name).unwrap_or_else(|| panic!("hupai {}", h.name));
                (y, value(&h.fanshu))
            })
            .collect(),
        value: match (raw.fanshu, raw.fu, raw.damanguan) {
            (None, None, Some(n)) => HuleValue::Damanguan(Damanguan::new(n).unwrap()),
            (Some(n), Some(fu), None) => HuleValue::Fanshu {
                fanshu: fanshu(n.into()),
                fu: Fu::new(fu).unwrap(),
            },
            other => panic!("value {other:?}"),
        },
        defen: raw.defen,
        fenpei: Seats::from(raw.fenpei),
    }
}

fn shoupai(shoupai: &str, lizhi: bool) -> Shoupai {
    if !lizhi {
        return Shoupai::from_notation(shoupai).unwrap();
    }
    let (bingpai, fulou) = shoupai.split_at(shoupai.find(',').unwrap_or(shoupai.len()));
    Shoupai::from_notation(&format!("{bingpai}*{fulou}")).unwrap()
}

#[allow(dead_code)]
pub fn load_hule_cases(json: &str) -> Vec<HuleCase> {
    let raw: Vec<RawHuleCase> = serde_json::from_str(json).unwrap();
    raw.into_iter()
        .map(|c| HuleCase {
            shoupai: shoupai(&c.input.shoupai, c.input.param.hupai.lizhi > 0),
            hule_kind: hule_kind(c.input.rongpai.as_deref(), &c.input.param.hupai),
            param: param(&c.input.param),
            expected: c.out.map(expected),
        })
        .collect()
}
