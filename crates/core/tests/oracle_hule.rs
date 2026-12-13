mod common;

use mahjong_core::{Value, hule};

#[test]
fn simple_yaku_hands() {
    let cases = common::load_hule_cases(include_str!("fixtures/hule.json"));
    assert_eq!(cases.len(), 10000);
    let mut checked = 0;
    for (i, c) in cases.iter().enumerate() {
        let n = c.hand.to_notation();
        let actual = hule(&c.hand, c.win, &c.param).unwrap();
        let Some(e) = &c.expected else {
            assert_eq!(actual, None, "#{i} {n}");
            checked += 1;
            continue;
        };
        let (Value::Han(_), Some(yaku)) = (e.value, &e.yaku) else {
            continue;
        };
        let a = actual.unwrap_or_else(|| panic!("#{i} {n}"));
        assert_eq!(&a.yaku, yaku, "yaku #{i} {n}");
        assert_eq!(Some(a.fu), e.fu, "fu #{i} {n}");
        assert_eq!(a.value, e.value, "value #{i} {n}");
        assert_eq!(a.score, e.score, "score #{i} {n}");
        assert_eq!(a.payments, e.payments, "payments #{i} {n}");
        checked += 1;
    }
    assert_eq!(checked, 9992);
}
