mod common;

use mahjong_core::ShoupaiView;
use mahjong_core::{xiangting, xiangting_guoshi, xiangting_qidui, xiangting_yiban};

fn check(json: &str) -> usize {
    let cases = common::load_cases(json);
    assert_eq!(cases.len(), 10000);
    for (i, c) in cases.iter().enumerate() {
        let n = c.shoupai.to_notation();
        assert_eq!(xiangting_yiban(&c.shoupai), c.yiban, "yiban #{i} {n}");
        assert_eq!(xiangting_guoshi(&c.shoupai), c.guoshi, "guoshi #{i} {n}");
        assert_eq!(xiangting_qidui(&c.shoupai), c.qidui, "qidui #{i} {n}");
        let min = [Some(c.yiban), c.guoshi, c.qidui]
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
fn guoshi_like_shoupai() {
    check(include_str!("fixtures/xiangting_4.json"));
}
