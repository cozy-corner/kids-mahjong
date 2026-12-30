mod common;

use mahjong_core::{HuleValue, hule};

#[test]
fn all_hule_cases() {
    let cases = common::load_hule_cases(include_str!("fixtures/hule.json"));
    assert_eq!(cases.len(), 10000);
    let mut checked = 0;
    for (i, c) in cases.iter().enumerate() {
        let n = c.hand.to_notation();
        let actual = hule(&c.hand, c.win, &c.param).unwrap();
        match (&c.expected, actual) {
            (None, actual) => assert_eq!(actual, None, "#{i} {n}"),
            (Some(e), Some(a)) => {
                assert_eq!(a.yaku, e.yaku, "yaku #{i} {n}");
                assert_eq!(a.value, e.value, "value #{i} {n}");
                assert_eq!(a.score, e.score, "score #{i} {n}");
                assert_eq!(a.fenpei, e.fenpei, "fenpei #{i} {n}");
                match a.value {
                    HuleValue::Han { fu, .. } => {
                        let hudi = a.hudi.expect("hudi");
                        let sum: u32 = hudi.rows().iter().map(|r| u32::from(r.fu())).sum();
                        assert_eq!(u32::from(hudi.total()), sum, "hudi total #{i} {n}");
                        let rounded = if fu.get() == 25 {
                            sum
                        } else {
                            sum.div_ceil(10) * 10
                        };
                        assert_eq!(rounded, u32::from(fu.get()), "hudi #{i} {n}");
                    }
                    HuleValue::Yakuman(_) => assert!(a.hudi.is_none(), "hudi #{i} {n}"),
                }
            }
            (Some(_), None) => panic!("no win #{i} {n}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 10000);
}
