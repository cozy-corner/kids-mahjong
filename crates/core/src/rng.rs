//! 種から決まる乱数。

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

    /// 0以上 `n` 未満の整数。偏りが出ないように、端の値は捨てて引き直す。`n` が0なら panic する。
    pub(crate) fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "範囲が空");
        let n = u64::try_from(n).expect("usize は u64 に収まる");
        let limit = u64::MAX - u64::MAX % n;
        loop {
            let x = self.next_u64();
            if x < limit {
                return usize::try_from(x % n).expect("n は usize に収まる");
            }
        }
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

    #[test]
    fn below_stays_in_range_and_reaches_every_value() {
        let mut rng = Rng::new(Seed(1));
        let mut seen = [false; 6];
        for _ in 0..200 {
            seen[rng.below(6)] = true;
        }
        assert!(seen.iter().all(|&s| s));
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    #[should_panic(expected = "範囲が空")]
    fn below_needs_a_non_empty_range() {
        Rng::new(Seed(0)).below(0);
    }
}
