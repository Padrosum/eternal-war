//! Eksenel (q, r) altıgen koordinatları, sivri tepeli yerleşim.
//! Dünya: x = √3·(q + r/2), z = 1.5·r (karo çevrel yarıçapı 1).

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

pub const DIRS: [Hex; 6] = [
    Hex { q: 1, r: 0 },
    Hex { q: 1, r: -1 },
    Hex { q: 0, r: -1 },
    Hex { q: -1, r: 0 },
    Hex { q: -1, r: 1 },
    Hex { q: 0, r: 1 },
];

pub const SQRT3: f32 = 1.732_050_8;

impl Hex {
    pub const fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }

    /// Tek satırları yarım kaydıran dikdörtgen ızgaradan (sütun, satır).
    pub fn from_offset(col: i32, row: i32) -> Self {
        Self::new(col - (row - (row & 1)) / 2, row)
    }

    pub fn to_offset(self) -> (i32, i32) {
        (self.q + (self.r - (self.r & 1)) / 2, self.r)
    }

    pub fn s(self) -> i32 {
        -self.q - self.r
    }

    pub fn add(self, o: Hex) -> Hex {
        Hex::new(self.q + o.q, self.r + o.r)
    }

    pub fn neighbors(self) -> [Hex; 6] {
        DIRS.map(|d| self.add(d))
    }

    pub fn distance(self, o: Hex) -> i32 {
        ((self.q - o.q).abs() + (self.r - o.r).abs() + (self.s() - o.s()).abs()) / 2
    }

    pub fn world(self) -> (f32, f32) {
        (SQRT3 * (self.q as f32 + self.r as f32 / 2.0), 1.5 * self.r as f32)
    }

    /// Dünya noktasının düştüğü karo (küp yuvarlama).
    pub fn from_world(x: f32, z: f32) -> Hex {
        let q = (SQRT3 / 3.0 * x - z / 3.0) as f64;
        let r = (2.0 / 3.0 * z) as f64;
        let s = -q - r;
        let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
        let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
        if dq > dr && dq > ds {
            rq = -rr - rs;
        } else if dr > ds {
            rr = -rq - rs;
        }
        Hex::new(rq as i32, rr as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_and_neighbors() {
        let a = Hex::new(0, 0);
        for n in a.neighbors() {
            assert_eq!(a.distance(n), 1);
        }
        assert_eq!(a.distance(Hex::new(3, -1)), 3);
        assert_eq!(Hex::new(-2, 3).distance(Hex::new(2, -1)), 4);
    }

    #[test]
    fn world_round_trip() {
        for q in -6..6 {
            for r in -6..6 {
                let h = Hex::new(q, r);
                let (x, z) = h.world();
                assert_eq!(Hex::from_world(x, z), h);
                assert_eq!(Hex::from_world(x + 0.4, z - 0.3), h);
            }
        }
    }

    #[test]
    fn offset_round_trip() {
        for c in 0..10 {
            for r in 0..8 {
                assert_eq!(Hex::from_offset(c, r).to_offset(), (c, r));
            }
        }
    }
}
