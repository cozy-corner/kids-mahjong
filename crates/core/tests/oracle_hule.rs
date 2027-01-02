mod common;

use mahjong_core::ShoupaiView;
use mahjong_core::{HuleDetail, hule};

#[test]
fn all_hule_cases() {
    let cases = common::load_hule_cases(include_str!("fixtures/hule.json"));
    assert_eq!(cases.len(), 10000);
    let mut checked = 0;
    for (i, c) in cases.iter().enumerate() {
        let n = c.shoupai.to_notation();
        let actual = hule(&c.shoupai, c.hule_kind, &c.param).unwrap();
        match (&c.expected, actual) {
            (None, actual) => assert_eq!(actual, None, "#{i} {n}"),
            (Some(e), Some(a)) => {
                assert_eq!(a.hupai, e.hupai, "hupai #{i} {n}");
                assert_eq!(a.value(), e.value, "value #{i} {n}");
                assert_eq!(a.defen, e.defen, "defen #{i} {n}");
                assert_eq!(a.fenpei, e.fenpei, "fenpei #{i} {n}");
                if let HuleDetail::Fanshu { hudi, .. } = a.detail {
                    let sum: u32 = hudi.rows().iter().map(|r| u32::from(r.fu())).sum();
                    assert_eq!(u32::from(hudi.total()), sum, "hudi total #{i} {n}");
                    // 七対子の25は切り上げず、鳴いて符がないロンは20を30にする。
                    let rounded = match hudi.fu().get() {
                        25 => sum,
                        30 if sum == 20 => 30,
                        _ => sum.div_ceil(10) * 10,
                    };
                    assert_eq!(rounded, u32::from(hudi.fu().get()), "hudi #{i} {n}");
                }
            }
            (Some(_), None) => panic!("no hule_kind #{i} {n}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 10000);
}
