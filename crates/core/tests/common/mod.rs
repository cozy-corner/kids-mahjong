use mahjong_core::{Hand, Shanten};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawCase {
    q: Vec<String>,
    x: [i8; 3],
}

pub struct Case {
    pub hand: Hand,
    pub regular: Shanten,
    pub kokushi: Option<Shanten>,
    pub chiitoi: Option<Shanten>,
}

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
