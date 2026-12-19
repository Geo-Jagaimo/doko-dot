#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // xorshift は状態が 0 だと 0 から抜け出せないので、必ず奇数にする
        Self((seed ^ 0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, upper: usize) -> usize {
        assert!(upper > 0, "upper は 1 以上");
        (self.next_u64() % upper as u64) as usize
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            items.swap(index, self.below(index + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let (mut a, mut b) = (Rng::new(42), Rng::new(42));
        let first: Vec<usize> = (0..10).map(|_| a.below(47)).collect();
        let second: Vec<usize> = (0..10).map(|_| b.below(47)).collect();
        assert_eq!(first, second);
    }

    #[test]
    fn values_stay_below_the_upper_bound_and_cover_the_range() {
        let mut rng = Rng::new(0);
        let mut seen = [false; 4];
        for _ in 0..200 {
            let value = rng.below(4);
            assert!(value < 4);
            seen[value] = true;
        }
        assert!(seen.iter().all(|seen| *seen));
    }
}
