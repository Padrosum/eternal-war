//! PCG-XSH-RR (Necrom'dan). Bağımlılık yok; aynı tohum aynı zarları verir.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub fn new(seed: u64) -> Self {
        let mut rng = Self { state: 0, inc: seed.wrapping_shl(1) | 1 };
        let _ = rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        let _ = rng.next_u32();
        rng
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// `0..n`, Lemire'nin reddetmeli aralığı: önyargısız.
    pub fn below(&mut self, n: u32) -> u32 {
        let n = n.max(1);
        let mut x = self.next_u32();
        let mut m = (x as u64) * (n as u64);
        let mut low = m as u32;
        if low < n {
            let t = n.wrapping_neg() % n;
            while low < t {
                x = self.next_u32();
                m = (x as u64) * (n as u64);
                low = m as u32;
            }
        }
        (m >> 32) as u32
    }

    pub fn d6(&mut self) -> u8 {
        self.below(6) as u8 + 1
    }

    /// 0..1 olasılıkla doğru.
    pub fn chance(&mut self, p: f32) -> bool {
        (self.next_u32() as f64 / u32::MAX as f64) < p as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn d6_is_fair() {
        let mut rng = Pcg32::new(42);
        let mut counts = [0u32; 6];
        for _ in 0..60_000 {
            counts[(rng.d6() - 1) as usize] += 1;
        }
        for c in counts {
            assert!((9_400..10_600).contains(&c), "{counts:?}");
        }
    }

    #[test]
    fn same_seed_same_rolls() {
        let mut a = Pcg32::new(7);
        let mut b = Pcg32::new(7);
        for _ in 0..100 {
            assert_eq!(a.d6(), b.d6());
        }
    }
}
