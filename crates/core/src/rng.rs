//! 種から決まる乱数。

use std::num::NonZeroUsize;

/// 乱数の種。同じ種は、同じ乱数の列を作る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(pub u64);

/// SplitMix64 の乱数。OS の乱数に頼らず、同じ `Seed` から同じ列を作る。
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// `seed` から乱数を作る。
    pub fn new(seed: Seed) -> Rng {
        Rng { state: seed.0 }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0以上 `n` 未満の整数。偏りが出ないように、端の値は捨てて引き直す。
    pub(crate) fn below(&mut self, n: NonZeroUsize) -> usize {
        let n = n.get() as u64;
        let limit = u64::MAX - u64::MAX % n;
        loop {
            let x = self.next_u64();
            if x < limit {
                return (x % n) as usize;
            }
        }
    }

    /// 配列の要素を等しい確率で1つ選ぶ。空の配列はコンパイルできない。
    pub(crate) fn choose<T: Copy, const N: usize>(&mut self, items: [T; N]) -> T {
        let n = const { NonZeroUsize::new(N).expect("選ぶ配列は空でない") };
        items[self.below(n)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_starts_with_the_reference_outputs() {
        let mut rng = Rng::new(Seed(0));
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        let mut a = Rng::new(Seed(7));
        let mut b = Rng::new(Seed(7));
        let mut c = Rng::new(Seed(8));
        let from_a: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
        assert_eq!(from_a, (0..8).map(|_| b.next_u64()).collect::<Vec<_>>());
        assert_ne!(from_a, (0..8).map(|_| c.next_u64()).collect::<Vec<_>>());
    }

    fn len(n: usize) -> NonZeroUsize {
        NonZeroUsize::new(n).unwrap()
    }

    #[test]
    fn below_stays_in_range_and_reaches_every_value() {
        let mut rng = Rng::new(Seed(1));
        let mut seen = [false; 6];
        for _ in 0..200 {
            seen[rng.below(len(6))] = true;
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(rng.below(len(1)), 0);
    }

    #[test]
    fn choose_reaches_every_element() {
        let mut rng = Rng::new(Seed(1));
        let mut seen = [false; 4];
        for _ in 0..100 {
            seen[rng.choose([0, 1, 2, 3])] = true;
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(rng.choose(["only"]), "only");
    }
}
