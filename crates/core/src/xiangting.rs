use crate::hand::Hand;
use crate::tile::{KIND_COUNT, Tile, TileKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shanten(i8);

impl Shanten {
    pub const UNREACHABLE: Shanten = Shanten(i8::MAX);

    pub fn new(n: i8) -> Option<Shanten> {
        (-1..=13).contains(&n).then_some(Shanten(n))
    }

    pub fn get(self) -> i8 {
        self.0
    }
}

const SUIT_LEN: usize = 9;
const HONOR_START: usize = 27;

type Counts = [u8; KIND_COUNT];

#[derive(Clone, Copy)]
struct Split {
    a: [i32; 3],
    b: [i32; 3],
}

fn formula(mut m: i32, mut d: i32, mut g: i32, has_pair: bool) -> i32 {
    let n = if has_pair { 4 } else { 5 };
    if m > 4 {
        d += m - 4;
        m = 4;
    }
    if m + d > 4 {
        g += m + d - 4;
        d = 4 - m;
    }
    if m + d + g > n {
        g = n - m - d;
    }
    if has_pair {
        d += 1;
    }
    13 - m * 3 - d * 2 - g
}

fn partial_groups(suit: &[u8; SUIT_LEN]) -> Split {
    let mut tiles = 0;
    let mut pairs = 0;
    let mut singles = 0;
    for n in 0..SUIT_LEN {
        tiles += i32::from(suit[n]);
        if n + 2 < SUIT_LEN && suit[n + 1] == 0 && suit[n + 2] == 0 {
            pairs += tiles >> 1;
            singles += tiles % 2;
            tiles = 0;
        }
    }
    pairs += tiles >> 1;
    singles += tiles % 2;
    let x = [0, pairs, singles];
    Split { a: x, b: x }
}

fn merge(max: &mut Split, r: Split) {
    if r.a[2] < max.a[2] || r.a[2] == max.a[2] && r.a[1] < max.a[1] {
        max.a = r.a;
    }
    if r.b[0] > max.b[0] || r.b[0] == max.b[0] && r.b[1] > max.b[1] {
        max.b = r.b;
    }
}

fn split_suit(suit: &mut [u8; SUIT_LEN], n: usize) -> Split {
    if n >= SUIT_LEN {
        return partial_groups(suit);
    }
    let mut max = split_suit(suit, n + 1);

    if n + 2 < SUIT_LEN && suit[n] > 0 && suit[n + 1] > 0 && suit[n + 2] > 0 {
        suit[n] -= 1;
        suit[n + 1] -= 1;
        suit[n + 2] -= 1;
        let mut r = split_suit(suit, n);
        suit[n] += 1;
        suit[n + 1] += 1;
        suit[n + 2] += 1;
        r.a[0] += 1;
        r.b[0] += 1;
        merge(&mut max, r);
    }

    if suit[n] >= 3 {
        suit[n] -= 3;
        let mut r = split_suit(suit, n + 1);
        suit[n] += 3;
        r.a[0] += 1;
        r.b[0] += 1;
        merge(&mut max, r);
    }

    max
}

fn all_groups(counts: &Counts, melds: usize, has_pair: bool) -> i32 {
    let mut splits = [Split {
        a: [0; 3],
        b: [0; 3],
    }; 3];
    for (i, split) in splits.iter_mut().enumerate() {
        let mut suit = [0u8; SUIT_LEN];
        suit.copy_from_slice(&counts[i * SUIT_LEN..(i + 1) * SUIT_LEN]);
        *split = split_suit(&mut suit, 0);
    }

    let mut z = [0i32; 3];
    for &c in &counts[HONOR_START..] {
        match c {
            3.. => z[0] += 1,
            2 => z[1] += 1,
            1 => z[2] += 1,
            0 => {}
        }
    }

    let mut min = 13;
    for m in [splits[0].a, splits[0].b] {
        for p in [splits[1].a, splits[1].b] {
            for s in [splits[2].a, splits[2].b] {
                let mut x = [melds as i32, 0, 0];
                for i in 0..3 {
                    x[i] += m[i] + p[i] + s[i] + z[i];
                }
                min = min.min(formula(x[0], x[1], x[2], has_pair));
            }
        }
    }
    min
}

fn regular(counts: &Counts, melds: usize, drawn_from_meld: bool) -> i32 {
    let mut min = all_groups(counts, melds, false);
    let mut work = *counts;
    for i in 0..KIND_COUNT {
        if work[i] >= 2 {
            work[i] -= 2;
            min = min.min(all_groups(&work, melds, true));
            work[i] += 2;
        }
    }
    if min == -1 && drawn_from_meld {
        return 0;
    }
    min
}

fn is_terminal_or_honor(i: usize) -> bool {
    i >= HONOR_START || i.is_multiple_of(SUIT_LEN) || i % SUIT_LEN == SUIT_LEN - 1
}

fn kokushi(counts: &Counts) -> i32 {
    let mut kinds = 0;
    let mut has_pair = false;
    for (i, &c) in counts.iter().enumerate() {
        if is_terminal_or_honor(i) {
            if c >= 1 {
                kinds += 1;
            }
            if c >= 2 {
                has_pair = true;
            }
        }
    }
    if has_pair { 12 - kinds } else { 13 - kinds }
}

fn chiitoi(counts: &Counts) -> i32 {
    let mut pairs = 0;
    let mut singles = 0;
    for &c in counts {
        if c >= 2 {
            pairs += 1;
        } else if c == 1 {
            singles += 1;
        }
    }
    pairs = pairs.min(7);
    if pairs + singles > 7 {
        singles = 7 - pairs;
    }
    13 - pairs * 2 - singles
}

fn wrap(n: i32) -> Shanten {
    i8::try_from(n)
        .ok()
        .and_then(Shanten::new)
        .unwrap_or(Shanten::UNREACHABLE)
}

fn regular_of(hand: &Hand) -> i32 {
    regular(
        hand.kind_counts(),
        hand.melds().len(),
        hand.drawn_from_meld(),
    )
}

fn kokushi_of(hand: &Hand) -> Option<i32> {
    hand.melds().is_empty().then(|| kokushi(hand.kind_counts()))
}

fn chiitoi_of(hand: &Hand) -> Option<i32> {
    hand.melds().is_empty().then(|| chiitoi(hand.kind_counts()))
}

pub fn xiangting_regular(hand: &Hand) -> Shanten {
    wrap(regular_of(hand))
}

pub fn xiangting_kokushi(hand: &Hand) -> Shanten {
    kokushi_of(hand).map_or(Shanten::UNREACHABLE, wrap)
}

pub fn xiangting_chiitoi(hand: &Hand) -> Shanten {
    chiitoi_of(hand).map_or(Shanten::UNREACHABLE, wrap)
}

pub fn xiangting(hand: &Hand) -> Shanten {
    xiangting_regular(hand)
        .min(xiangting_kokushi(hand))
        .min(xiangting_chiitoi(hand))
}

fn best(counts: &Counts, melds: usize) -> i32 {
    let mut min = regular(counts, melds, false);
    if melds == 0 {
        min = min.min(kokushi(counts)).min(chiitoi(counts));
    }
    min
}

pub fn tingpai(hand: &Hand) -> Option<Vec<Tile>> {
    if hand.has_drawn() {
        return None;
    }
    let melds = hand.melds().len();
    let mut counts = *hand.kind_counts();
    let current = best(&counts, melds);
    let mut waits = Vec::new();
    for i in 0..KIND_COUNT {
        if counts[i] >= 4 {
            continue;
        }
        counts[i] += 1;
        if best(&counts, melds) < current
            && let Some(kind) = TileKind::from_index(i)
        {
            waits.push(Tile::plain(kind));
        }
        counts[i] -= 1;
    }
    Some(waits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand(s: &str) -> Hand {
        Hand::from_notation(s).unwrap()
    }

    fn sh(n: i8) -> Shanten {
        Shanten::new(n).unwrap()
    }

    fn waits(s: &str) -> Vec<String> {
        tingpai(&hand(s))
            .unwrap()
            .iter()
            .map(Tile::to_string)
            .collect()
    }

    #[test]
    fn shanten_range_is_checked() {
        assert!(Shanten::new(-2).is_none());
        assert!(Shanten::new(14).is_none());
        assert_eq!(Shanten::new(-1).unwrap().get(), -1);
        assert!(sh(13) < Shanten::UNREACHABLE);
    }

    #[test]
    fn regular_cases() {
        let cases = [
            ("", 13),
            ("m123p406s789z1122", 0),
            ("m123p456s789z11222", -1),
            ("m123p456s789z2,z111=", 0),
            ("m12389p456s12789z1", 1),
            ("m12389p456s1289z11", 1),
            ("m133345568z23677", 2),
            ("p234s567,m222=,p0-67", 1),
            ("p222345z1234567", 4),
            ("p2344456z123456", 4),
            ("p11222345z12345", 3),
            ("p2234556788z123", 2),
            ("m11122,p123-,s12-3,z111=,", 0),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_regular(&hand(s)), sh(n), "{s}");
        }
    }

    #[test]
    fn kokushi_cases() {
        let cases = [
            ("", 13),
            ("m23455p345s45678", 13),
            ("m189p12s249z12345", 4),
            ("m119p12s299z12345", 3),
            ("m11p19s19z1234567", 0),
            ("m19p19s19z1234567", 0),
            ("m119p19s19z1234567", -1),
            ("m119p19s19z12345", 1),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_kokushi(&hand(s)), sh(n), "{s}");
        }
        assert_eq!(
            xiangting_kokushi(&hand("m19p19s19z1234,z777=")),
            Shanten::UNREACHABLE
        );
    }

    #[test]
    fn chiitoi_cases() {
        let cases = [
            ("", 13),
            ("m19p19s19z1234567", 6),
            ("m1188p288s05z1111", 2),
            ("m1188p2388s05z111", 1),
            ("m1188p288s055z111", 2),
            ("m1188p288s05z1177", 0),
            ("m1188p288s05z1177p2", -1),
            ("m1188s05z1122", 3),
        ];
        for (s, n) in cases {
            assert_eq!(xiangting_chiitoi(&hand(s)), sh(n), "{s}");
        }
        assert_eq!(
            xiangting_chiitoi(&hand("m1188p288s05z2,z111=")),
            Shanten::UNREACHABLE
        );
    }

    #[test]
    fn minimum_of_all_forms() {
        assert_eq!(xiangting(&hand("m123p406s789z1122")), sh(0));
        assert_eq!(xiangting(&hand("m19p19s19z1234567")), sh(0));
        assert_eq!(xiangting(&hand("m1188p288s05z1177")), sh(0));
        assert_eq!(xiangting(&hand("m123p456s789z2,z111=")), sh(0));
    }

    #[test]
    fn tingpai_is_none_when_a_tile_is_drawn() {
        assert_eq!(tingpai(&hand("m123p456s789z12345")), None);
        assert_eq!(tingpai(&hand("m123p456z12345,s789-,")), None);
    }

    #[test]
    fn tingpai_cases() {
        assert_eq!(waits("m123p456s789z1234"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(waits("m123p456z1234,s789-"), ["z1", "z2", "z3", "z4"]);
        assert_eq!(
            waits("m19p19s19z1234567"),
            [
                "m1", "m9", "p1", "p9", "s1", "s9", "z1", "z2", "z3", "z4", "z5", "z6", "z7"
            ]
        );
        assert_eq!(waits("m1234444p456s789"), ["m1"]);
        assert_eq!(waits("m13p456s789z11,m2222"), ["m2"]);
        assert_eq!(
            waits("m11155p2278s66z17"),
            ["m5", "p2", "p6", "p7", "p8", "p9", "s6", "z1", "z7"]
        );
    }
}
