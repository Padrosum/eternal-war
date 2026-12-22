//! Kan Gölü yüzeyi: yavaş dalgalanan, ışığı kıran örgü ve seyrek halka dalgacıklar.
use crate::board::{hex_pos, BoardItem};
use crate::sim::units::Terrain;
use crate::Game;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Izgara yarıçapı (kafes adımı sayısı) ve dış köşe uzaklığı (modelin kan yüzeyi ~0.757).
const N: i32 = 6;
const R: f32 = 0.74;
/// Yüzey yüksekliği: kan 0.01'de, işaretler 0.04'te.
const Y: f32 = 0.022;
const AMP: f32 = 0.009;

#[derive(Component)]
pub struct Lake {
    mesh: Handle<Mesh>,
    phase: f32,
}

#[derive(Resource)]
pub struct LakeKit {
    /// Kafes noktalarının (x, z) konumu.
    base: Vec<[f32; 2]>,
    tris: Vec<u32>,
    mat: Handle<StandardMaterial>,
}

pub fn setup(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    // 60° aralıklı iki taban vektörlü üçgen kafes, altıgen sınırlı
    let s = R / N as f32;
    let d0 = Vec2::new(30f32.to_radians().cos(), 30f32.to_radians().sin()) * s;
    let d1 = Vec2::new(0.0, 1.0) * s;
    let inside = |i: i32, j: i32| i.abs().max(j.abs()).max((i + j).abs()) <= N;
    let mut id = std::collections::HashMap::new();
    let mut base = Vec::new();
    for i in -N..=N {
        for j in -N..=N {
            if inside(i, j) {
                id.insert((i, j), base.len() as u32);
                let p = d0 * i as f32 + d1 * j as f32;
                base.push([p.x, p.y]);
            }
        }
    }
    let mut tris = Vec::new();
    let mut tri = |a: (i32, i32), b: (i32, i32), c: (i32, i32)| {
        if let (Some(&a), Some(&b), Some(&c)) = (id.get(&a), id.get(&b), id.get(&c)) {
            // yukarı bakan sargı
            let (pa, pb, pc) = (Vec2::from(base[a as usize]), Vec2::from(base[b as usize]), Vec2::from(base[c as usize]));
            let cross = (pb - pa).perp_dot(pc - pa);
            if cross < 0.0 {
                tris.extend([a, b, c]);
            } else {
                tris.extend([a, c, b]);
            }
        }
    };
    for i in -N..N {
        for j in -N..N {
            tri((i, j), (i + 1, j), (i, j + 1));
            tri((i + 1, j), (i + 1, j + 1), (i, j + 1));
        }
    }
    let mat = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, ..default() });
    commands.insert_resource(LakeKit { base, tris, mat });
}

/// Tahta kurulunca (veya yeniden kurulunca) her Kan Gölü karosuna yüzey koyar.
pub fn spawn(
    mut commands: Commands,
    game: Res<Game>,
    kit: Res<LakeKit>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut built: Local<u32>,
) {
    if *built == game.generation {
        return;
    }
    *built = game.generation;
    for (h, t) in &game.battle.map {
        if *t != Terrain::Blood {
            continue;
        }
        let n = kit.base.len();
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, kit.base.iter().map(|p| [p[0], 0.0, p[1]]).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.5f32, 0.02, 0.03, 1.0]; n]);
        m.insert_indices(Indices::U32(kit.tris.clone()));
        let mesh = meshes.add(m);
        let phase = (h.q * 31 + h.r * 17).rem_euclid(97) as f32 * 0.37;
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(kit.mat.clone()),
            Transform::from_translation(hex_pos(*h) + Vec3::Y * Y),
            Lake { mesh, phase },
            BoardItem,
        ));
    }
}

/// Yükseklik ve kıvılcım: iki yavaş dalga + seyrek halka dalgacık.
fn surface(x: f32, z: f32, t: f32, ph: f32) -> (f32, f32) {
    let t = t + ph;
    let a = (x * 4.1 + z * 2.3 + t * 0.9).sin();
    let b = (z * 4.7 - x * 1.9 - t * 0.7).sin();
    let mut h = (a + b) * 0.5;
    let mut glint = a * b;
    // her ~11 sn'de bir merkezden yayılan halka (3.5 sn sürer)
    let cyc = t.rem_euclid(11.0);
    if cyc < 3.5 {
        let front = cyc * 0.24;
        let d = (x * x + z * z).sqrt() - front;
        let env = (1.0 - cyc / 3.5).powi(2) * (-(d * d) * 40.0).exp();
        h += env * (d * 22.0).cos() * 1.4;
        glint += env * 1.2;
    }
    (h, glint)
}

pub fn animate(time: Res<Time>, kit: Res<LakeKit>, lakes: Query<&Lake>, mut meshes: ResMut<Assets<Mesh>>) {
    let t = time.elapsed_secs();
    let dark = Vec3::new(0.52, 0.018, 0.026);
    let lit = Vec3::new(1.0, 0.34, 0.38);
    for lake in &lakes {
        let Some(mut m) = meshes.get_mut(&lake.mesh) else { continue };
        let mut pos = Vec::with_capacity(kit.base.len());
        let mut col = Vec::with_capacity(kit.base.len());
        for p in &kit.base {
            let (h, g) = surface(p[0], p[1], t, lake.phase);
            pos.push([p[0], h * AMP, p[1]]);
            // parıltı yalnız dalga tepelerinde, yumuşak eşikle
            let k = ((g - 0.4) * 2.5).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let shade = 0.85 + 0.15 * h;
            let c = dark * shade + (lit - dark * shade) * k * 0.6;
            col.push([c.x, c.y, c.z, 1.0]);
        }
        // normaller (yüzler üzerinden)
        let mut nor = vec![Vec3::ZERO; pos.len()];
        let v = |i: u32| Vec3::from(pos[i as usize]);
        for t in kit.tris.chunks(3) {
            let n = (v(t[1]) - v(t[0])).cross(v(t[2]) - v(t[0]));
            for &i in t {
                nor[i as usize] += n;
            }
        }
        let nor: Vec<[f32; 3]> = nor.into_iter().map(|n| n.normalize_or(Vec3::Y).into()).collect();
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nor);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
}
