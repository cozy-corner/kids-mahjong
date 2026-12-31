mod common;

use mahjong_core::ShoupaiView;
use mahjong_core::{xiangting, xiangting_chiitoi, xiangting_kokushi, xiangting_regular};

fn check(json: &str) -> usize {
    let cases = common::load_cases(json);
    assert_eq!(cases.len(), 10000);
    for (i, c) in cases.iter().enumerate() {
        let n = c.shoupai.to_notation();
        assert_eq!(xiangting_regular(&c.shoupai), c.regular, "regular #{i} {n}");
        assert_eq!(xiangting_kokushi(&c.shoupai), c.kokushi, "kokushi #{i} {n}");
        assert_eq!(xiangting_chiitoi(&c.shoupai), c.chiitoi, "chiitoi #{i} {n}");
        let min = [Some(c.regular), c.kokushi, c.chiitoi]
            .into_iter()
            .flatten()
            .min()
            .unwrap();
        assert_eq!(xiangting(&c.shoupai), min, "xiangting #{i} {n}");
    }
    cases.len()
}

#[test]
fn ordinary_shoupai() {
    check(include_str!("fixtures/xiangting_1.json"));
}

#[test]
fn honor_heavy_shoupai() {
    check(include_str!("fixtures/xiangting_2.json"));
}

#[test]
fn single_suit_shoupai() {
    check(include_str!("fixtures/xiangting_3.json"));
}

#[test]
fn kokushi_like_shoupai() {
    check(include_str!("fixtures/xiangting_4.json"));
}
