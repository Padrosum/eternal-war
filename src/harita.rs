//! Sefer haritasının resmi: eski bir gök haritası gibi parşömen. Bölgeler
//! sahibinin rengiyle yıkanır (altın Göksel Ordu, kan İsyan), sınırlar
//! mürekkep, kıyılar kalın mürekkep ve dışında tarama; her bölgede arazisinin
//! küçük işaretleri (ağaç, kan dalgası, sütun, kara diken). Saldırılabilir
//! bölgeler saldıranın rengiyle çizgili, seçili hedef daha koyu.
//! Çıktı `W × H` RGBA, PS2 gibi 5 bit + Bayer.

use crate::sim::battle::Front;
use crate::sim::campaign::{Campaign, GRID_H, GRID_W, SKY};
use crate::sim::units::Side;

pub const SCALE: usize = 2;
pub const W: usize = GRID_W * SCALE;
pub const H: usize = GRID_H * SCALE;

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn hash(x: usize, y: usize, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ s.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// Arazi işaretleri, 7×7.
fn glyph(front: Front) -> ([&'static str; 7], Rgb) {
    match front {
        Front::Garden => (
            ["...#...", "..###..", ".#####.", "..###..", ".#####.", "...#...", "...#..."],
            [58.0, 104.0, 40.0],
        ),
        Front::BloodLakes => (
            [".......", ".##..##", "#..##..", ".......", ".##..##", "#..##..", "......."],
            [138.0, 22.0, 20.0],
        ),
        Front::Council => (
            ["#######", ".#.#.#.", ".#.#.#.", ".#.#.#.", ".#.#.#.", ".#.#.#.", "#######"],
            [118.0, 92.0, 56.0],
        ),
        Front::ShadowShore => (
            ["...#...", "...#...", "..###..", "..###..", ".#####.", ".#####.", "#######"],
            [36.0, 26.0, 30.0],
        ),
    }
}

pub fn paint(c: &Campaign, targets: &[usize], hover: Option<usize>) -> Vec<u8> {
    let m = &c.map;
    let cell = |x: usize, y: usize| m.cells[(y / SCALE).min(GRID_H - 1) * GRID_W + (x / SCALE).min(GRID_W - 1)];
    // karaya uzaklık (kıyı taraması için), çok kaynaklı BFS
    let mut dist = vec![u16::MAX; W * H];
    let mut q = std::collections::VecDeque::new();
    for y in 0..H {
        for x in 0..W {
            if cell(x, y) != SKY {
                dist[y * W + x] = 0;
                q.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = q.pop_front() {
        let d = dist[y * W + x];
        if d > 14 {
            continue;
        }
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                continue;
            }
            let i = ny as usize * W + nx as usize;
            if dist[i] == u16::MAX {
                dist[i] = d + 1;
                q.push_back((nx as usize, ny as usize));
            }
        }
    }
    let attacker = c.turn;
    let side_rgb = |s: Side| -> Rgb {
        match s {
            Side::Heaven => [236.0, 192.0, 84.0],
            Side::Rebel => [170.0, 44.0, 30.0],
        }
    };
    let ink: Rgb = [66.0, 40.0, 24.0];
    let coast: Rgb = [38.0, 22.0, 14.0];
    let mut out = vec![0u8; W * H * 4];
    for y in 0..H {
        for x in 0..W {
            let grain = hash(x / 2, y / 2, c.seed as u32) * 0.08 + hash(x / 9, y / 5, 7) * 0.06;
            let r = cell(x, y);
            let mut col: Rgb;
            if r == SKY {
                col = mix([232.0, 220.0, 192.0], [210.0, 196.0, 160.0], grain * 2.0);
                let d = dist[y * W + x];
                // kıyı dışında eski harita taraması
                if d <= 12 && (x + y) % 5 == 0 && d >= 3 {
                    col = mix(col, [150.0, 124.0, 88.0], 0.55 * (1.0 - d as f32 / 13.0));
                }
                // bulut kıvrımları
                let swirl = ((x as f32 * 0.05 + (y as f32 * 0.03).sin() * 3.0).sin() * (y as f32 * 0.07).cos()).abs();
                if d > 14 && swirl > 0.985 {
                    col = mix(col, [170.0, 150.0, 116.0], 0.5);
                }
            } else {
                let reg = &m.regions[r as usize];
                col = mix([220.0, 198.0, 152.0], [196.0, 170.0, 124.0], grain * 2.0);
                col = mix(col, side_rgb(reg.owner), 0.34);
                let target = targets.contains(&(r as usize));
                let chosen = c.pending == Some(r as usize);
                if target && (x + H - y) % 9 < 2 {
                    col = mix(col, side_rgb(attacker), if chosen { 0.85 } else { 0.5 });
                }
                if chosen {
                    col = mix(col, side_rgb(attacker), 0.22);
                }
                if hover == Some(r as usize) {
                    col = mix(col, [255.0, 250.0, 230.0], 0.18);
                }
                // sınır ve kıyı
                let mut border = false;
                let mut shore = false;
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= W as i32 || ny >= H as i32 {
                        shore = true;
                        continue;
                    }
                    let o = cell(nx as usize, ny as usize);
                    if o == SKY {
                        shore = true;
                    } else if o != r {
                        border = true;
                    }
                }
                if shore {
                    col = coast;
                } else if border {
                    col = if chosen || (hover == Some(r as usize)) { side_rgb(attacker) } else { ink };
                }
            }
            let i = (y * W + x) * 4;
            for k in 0..3 {
                let d = BAYER[y % 4][x % 4] as f32 / 16.0 - 0.5;
                let q = ((col[k] / 255.0 * 31.0 + d).round().clamp(0.0, 31.0) * 255.0 / 31.0) as u8;
                out[i + k] = q;
            }
            out[i + 3] = 255;
        }
    }
    // arazi işaretleri: bölge merkezinin çevresinde birkaç tane
    for (ri, reg) in m.regions.iter().enumerate() {
        let (g, gc) = glyph(reg.front);
        let cx = reg.pos.0 * W as f32;
        let cy = reg.pos.1 * H as f32;
        for k in 0..7 {
            let a = k as f32 * 2.4 + c.seed as f32 * 0.1;
            let rad = 22.0 + (k % 3) as f32 * 14.0;
            let (gx, gy) = ((cx + a.cos() * rad * 1.3) as i32 - 3, (cy + a.sin() * rad) as i32 - 3);
            // ad etiketinin altına düşmesin
            if (gy - cy as i32).abs() < 20 && (gx - cx as i32).abs() < 60 && gy > cy as i32 {
                continue;
            }
            let fits = (0..7).all(|yy| (0..7).all(|xx| {
                let (px, py) = (gx + xx, gy + yy);
                px >= 0 && py >= 0 && (px as usize) < W && (py as usize) < H && cell(px as usize, py as usize) == ri as u8
            }));
            if !fits {
                continue;
            }
            for (yy, row) in g.iter().enumerate() {
                for (xx, ch) in row.chars().enumerate() {
                    if ch == '#' {
                        let i = ((gy as usize + yy) * W + gx as usize + xx) * 4;
                        out[i] = gc[0] as u8;
                        out[i + 1] = gc[1] as u8;
                        out[i + 2] = gc[2] as u8;
                    }
                }
            }
        }
    }
    // çerçeve: koyu demir, içinde altın çizgi
    for y in 0..H {
        for x in 0..W {
            let e = x.min(y).min(W - 1 - x).min(H - 1 - y);
            let c = match e {
                0..=3 => Some([30u8, 20, 14]),
                4 => Some([190, 150, 70]),
                5 => Some([30, 20, 14]),
                _ => None,
            };
            if let Some(c) = c {
                let i = (y * W + x) * 4;
                out[i..i + 3].copy_from_slice(&c);
            }
        }
    }
    out
}
