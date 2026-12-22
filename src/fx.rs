//! Savaş atmosferi: darbede tüy ve kıvılcım (melek) ya da kor ve kan (iblis),
//! ölümde tüy yağmuru ya da yükselen kor ve kül, ihanette kırılan halenin altın
//! kırıkları, menzilli saldırıda uçan ışık/ateş topu, Kızıl Ay'da kan yağmuru.
//! Parçacıklar ışıksız, opak küçük örgüler (PS2 alfa testi gibi); küçülerek söner.
//!
//! Vuruşta şok halkası, kılıç/pençe izi ve kamera tepmesi; ölümde ışık sütunu
//! (melek) ya da kızıl yarık ve kül sütunu (iblis), ceset sonra küle döner;
//! adımda toz/kor; tahtada süzülen altın zerre, Gölge'de kor, Kan Gölü'nde kabarcık.
//! Tepme ve duraklama Sarsıntı ayarına bağlı (`anim::juice`).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::board::{BoardItem, CamRig, UnitView, Weather};
use crate::sim::units::Side;
use crate::{Game, Screen};

pub enum Fx {
    Breach(Vec3),
    /// Darbe alan birlik (dünya konumu `spawn` sırasında bulunur).
    Hit {
        unit: u32,
        amount: u8,
    },
    Death {
        at: Vec3,
        side: Side,
    },
    Defect {
        unit: u32,
    },
    Bolt {
        from: Vec3,
        to: Vec3,
        side: Side,
    },
    /// Yakın dövüş izi: vurucudan kurbana savrulan yay.
    Slash {
        striker: u32,
        victim: u32,
    },
    /// Zar isabeti: küçük kıvılcım (dünya konumu).
    Sparks(Vec3),
    /// Ayak basışı; `terrain` karonun cinsi (toz, kor ya da kan).
    Step {
        at: Vec3,
        terrain: crate::sim::units::Terrain,
    },
    /// Uçanın döktüğü tek tüy.
    Feather(Vec3),
    /// Küle dönen cesetten savrulan kül.
    Ash(Vec3),
    /// Tur başı komutan jesti: melekte altın halka, iblisin yere vuruşunda kor dalgası.
    Roar {
        at: Vec3,
        side: Side,
    },
}

#[derive(Resource, Default)]
pub struct FxQueue(pub Vec<Fx>);

impl FxQueue {
    pub fn push(&mut self, fx: Fx) {
        self.0.push(fx);
    }
}

#[derive(Resource)]
pub struct FxKit {
    cube: Handle<Mesh>,
    quad: Handle<Mesh>,
    streak: Handle<Mesh>,
    orb: Handle<Mesh>,
    gold: Handle<StandardMaterial>,
    feather: Handle<StandardMaterial>,
    ember: Handle<StandardMaterial>,
    ash: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    shard: Handle<StandardMaterial>,
    rain: Handle<StandardMaterial>,
    ring: Handle<Mesh>,
    pillar: Handle<Mesh>,
    dust: Handle<StandardMaterial>,
    rift: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    cloth: [Handle<StandardMaterial>; 2],
}

#[derive(Component)]
pub struct Particle {
    vel: Vec3,
    life: f32,
    max: f32,
    grav: f32,
    drag: f32,
    spin: Vec3,
    size: f32,
    /// Tüy gibi salınarak düşer.
    flutter: f32,
    /// Belirme süresi (ortam zerreleri birden çıkmasın).
    grow: f32,
    /// İz parçası: boyuna uzun kalır, incelerek söner.
    trail: bool,
}

/// Yerde genişleyen şok halkası ya da yarık.
#[derive(Component)]
pub struct Wave {
    life: f32,
    max: f32,
    from: f32,
    to: f32,
    /// Başlamadan önce bekleme (iç içe dalgalar için).
    delay: f32,
}

/// Şüphe halesinin bir parçası.
#[derive(Component)]
pub struct HaloSeg {
    unit: u32,
    i: u8,
}

/// Tehdit oku çizgisi.
#[derive(Component)]
pub struct Dash {
    from: Vec3,
    to: Vec3,
    i: u8,
    n: u8,
}

/// Hedef karoda yükselen sancak.
#[derive(Component)]
pub struct Flag {
    hex: crate::sim::hex::Hex,
    t: f32,
    leaving: bool,
}

/// Sancağın dalgalanan bezi.
#[derive(Component)]
pub struct Cloth(f32);

/// Ölümde yükselen ışık sütunu.
#[derive(Component)]
pub struct Pillar {
    life: f32,
    max: f32,
    w: f32,
    h: f32,
}

/// Devrilmiş ceset; değer ölümden beri geçen süre. Bir süre sonra küle döner.
#[derive(Component)]
pub struct Corpse(pub f32);

/// Kamera tepmesi: darbe anında kısa, sönümlü sarsıntı.
#[derive(Resource, Default)]
pub struct Kick {
    age: f32,
    amp: f32,
}

#[derive(Component)]
pub struct Bolt {
    from: Vec3,
    to: Vec3,
    t: f32,
}

#[derive(Component)]
pub struct Rain;

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let mut flat = |c: Color| {
        mats.add(StandardMaterial {
            base_color: c,
            unlit: true,
            cull_mode: None,
            double_sided: true,
            fog_enabled: false,
            ..default()
        })
    };
    let kit = FxKit {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        quad: meshes.add(Rectangle::new(0.4, 1.0)),
        streak: meshes.add(Cuboid::new(0.035, 0.6, 0.035)),
        orb: meshes.add(Sphere::new(0.5).mesh().ico(1).expect("küre")),
        gold: flat(Color::srgb(1.0, 0.66, 0.12)),
        feather: flat(Color::srgb(0.98, 0.96, 0.9)),
        ember: flat(Color::srgb(1.0, 0.38, 0.1)),
        ash: flat(Color::srgb(0.16, 0.11, 0.1)),
        blood: flat(Color::srgb(0.5, 0.02, 0.03)),
        shard: flat(Color::srgb(1.0, 0.95, 0.62)),
        rain: flat(Color::srgb(0.62, 0.0, 0.04)),
        dust: flat(Color::srgb(0.86, 0.76, 0.58)),
        rift: flat(Color::srgb(0.95, 0.18, 0.04)),
        leaf: flat(Color::srgb(0.36, 0.62, 0.2)),
        cloth: [flat(Color::srgb(0.98, 0.86, 0.42)), flat(Color::srgb(0.62, 0.05, 0.04))],
        ring: meshes.add(Annulus::new(0.86, 1.0)),
        pillar: meshes.add(Cylinder::new(0.5, 1.0)),
    };
    commands.init_resource::<Kick>();
    commands.insert_resource(kit);
}

/// Küçük, bağımsız rastgele: görsel olduğu için kural zarlarına dokunmaz.
struct Rand(u32);

impl Rand {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    fn dir(&mut self, up: f32) -> Vec3 {
        let a = self.f() * TAU;
        let y = self.range(-0.2, 1.0) + up;
        Vec3::new(a.cos(), y, a.sin()).normalize_or_zero()
    }
}

struct Burst<'a> {
    mesh: &'a Handle<Mesh>,
    mat: &'a Handle<StandardMaterial>,
    n: usize,
    speed: (f32, f32),
    up: f32,
    life: (f32, f32),
    grav: f32,
    drag: f32,
    size: (f32, f32),
    flutter: f32,
}

fn burst(commands: &mut Commands, r: &mut Rand, at: Vec3, b: Burst) {
    for _ in 0..b.n {
        let vel = r.dir(b.up) * r.range(b.speed.0, b.speed.1);
        let life = r.range(b.life.0, b.life.1);
        // PS2 tuvali ~400 satır: küçük parçacık kaybolur, iri tut
        let size = r.range(b.size.0, b.size.1) * 2.0;
        let jitter = Vec3::new(r.range(-0.15, 0.15), r.range(-0.1, 0.2), r.range(-0.15, 0.15));
        commands.spawn((
            Mesh3d(b.mesh.clone()),
            MeshMaterial3d(b.mat.clone()),
            Transform::from_translation(at + jitter)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, r.f() * TAU, r.f() * TAU, r.f() * TAU))
                .with_scale(Vec3::splat(size)),
            Particle {
                vel,
                life,
                max: life,
                grav: b.grav,
                drag: b.drag,
                spin: Vec3::new(r.range(-6.0, 6.0), r.range(-6.0, 6.0), r.range(-6.0, 6.0)),
                size,
                flutter: b.flutter * r.range(0.6, 1.4),
                grow: 0.0,
                trail: false,
            },
            BoardItem,
        ));
    }
}

pub fn spawn(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    mut queue: ResMut<FxQueue>,
    mut kick: ResMut<Kick>,
    views: Query<(&UnitView, &GlobalTransform)>,
) {
    if queue.0.is_empty() {
        return;
    }
    let mut r = Rand((time.elapsed_secs() * 1000.0) as u32 | 1);
    let find = |id: u32| views.iter().find(|(v, _)| v.id == id).map(|(v, t)| (v.side, t.translation()));
    for fx in std::mem::take(&mut queue.0) {
        match fx {
            Fx::Breach(at) => {
                for mat in [&kit.ash, &kit.shard] {
                    burst(
                        &mut commands,
                        &mut r,
                        at + Vec3::Y * 0.6,
                        Burst {
                            mesh: &kit.cube,
                            mat,
                            n: 18,
                            speed: (1.4, 4.2),
                            up: 1.3,
                            life: (0.6, 1.5),
                            grav: 7.5,
                            drag: 0.9,
                            size: (0.08, 0.28),
                            flutter: 0.,
                        },
                    );
                }
            }
            Fx::Hit { unit, amount } => {
                let Some((side, p)) = find(unit) else { continue };
                let at = p + Vec3::Y * 0.7;
                let n = 6 + amount as usize * 5;
                let j = crate::anim::juice();
                kick.amp = kick.amp.max((0.05 + 0.035 * amount as f32) * j);
                kick.age = 0.0;
                let ring = if side == Side::Heaven { &kit.shard } else { &kit.ember };
                wave(&mut commands, &kit, ring, p.with_y(0.08), 0.25, 1.1 + 0.12 * amount as f32, 0.32);
                match side {
                    Side::Heaven => {
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.quad,
                                mat: &kit.feather,
                                n,
                                speed: (1.0, 2.6),
                                up: 0.6,
                                life: (1.2, 2.0),
                                grav: 1.2,
                                drag: 2.2,
                                size: (0.09, 0.14),
                                flutter: 2.0,
                            },
                        );
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.gold,
                                n: n / 2 + 3,
                                speed: (2.5, 5.0),
                                up: 0.3,
                                life: (0.3, 0.6),
                                grav: 6.0,
                                drag: 1.0,
                                size: (0.035, 0.06),
                                flutter: 0.0,
                            },
                        );
                    }
                    Side::Rebel => {
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.ember,
                                n,
                                speed: (1.5, 4.0),
                                up: 0.5,
                                life: (0.4, 0.9),
                                grav: 2.0,
                                drag: 1.2,
                                size: (0.04, 0.07),
                                flutter: 0.0,
                            },
                        );
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.blood,
                                n: n / 2 + 2,
                                speed: (1.5, 3.2),
                                up: 0.4,
                                life: (0.5, 0.8),
                                grav: 9.0,
                                drag: 0.4,
                                size: (0.05, 0.08),
                                flutter: 0.0,
                            },
                        );
                    }
                }
            }
            Fx::Death { at, side } => {
                let ground = at.with_y(0.06);
                let at = at + Vec3::Y * 0.6;
                match side {
                    Side::Heaven => {
                        // göğe yükselen ışık sütunu ve onu izleyen ruh zerreleri
                        commands.spawn((
                            Mesh3d(kit.pillar.clone()),
                            MeshMaterial3d(kit.shard.clone()),
                            Transform::from_translation(ground).with_scale(Vec3::ZERO),
                            Pillar {
                                life: 1.3,
                                max: 1.3,
                                w: 0.55,
                                h: 9.0,
                            },
                            BoardItem,
                        ));
                        wave(&mut commands, &kit, &kit.shard, ground, 0.2, 1.6, 0.5);
                        for i in 0..10 {
                            let life = r.range(1.4, 2.4);
                            mote(
                                &mut commands,
                                &kit.cube,
                                &kit.shard,
                                ground + Vec3::new(r.range(-0.25, 0.25), 0.2 + i as f32 * 0.12, r.range(-0.25, 0.25)),
                                Vec3::new(0.0, r.range(1.6, 3.2), 0.0),
                                life,
                                -1.0,
                                r.range(0.06, 0.1),
                                0.08,
                            );
                        }
                        // kanatlar dağılır: yavaş, salınan tüy yağmuru
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.quad,
                                mat: &kit.feather,
                                n: 34,
                                speed: (0.8, 2.4),
                                up: 1.0,
                                life: (2.0, 3.2),
                                grav: 0.9,
                                drag: 2.0,
                                size: (0.1, 0.16),
                                flutter: 2.4,
                            },
                        );
                        burst(
                            &mut commands,
                            &mut r,
                            at + Vec3::Y * 0.6,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.gold,
                                n: 16,
                                speed: (1.0, 2.5),
                                up: 1.5,
                                life: (0.8, 1.4),
                                grav: -0.6,
                                drag: 1.2,
                                size: (0.03, 0.05),
                                flutter: 0.0,
                            },
                        );
                    }
                    Side::Rebel => {
                        // yer yarılır: kızıl yarık açılıp kapanır, içinden kül sütunu
                        wave(&mut commands, &kit, &kit.rift, ground, 0.1, 0.95, 1.2);
                        wave(&mut commands, &kit, &kit.ember, ground, 0.3, 1.5, 0.45);
                        for _ in 0..26 {
                            let life = r.range(1.2, 2.2);
                            mote(
                                &mut commands,
                                &kit.cube,
                                &kit.ash,
                                ground + Vec3::new(r.range(-0.3, 0.3), r.range(0.0, 0.4), r.range(-0.3, 0.3)),
                                Vec3::new(r.range(-0.3, 0.3), r.range(1.8, 3.6), r.range(-0.3, 0.3)),
                                life,
                                -0.4,
                                r.range(0.07, 0.13),
                                0.0,
                            );
                        }
                        // kor yükselir, kül çöker
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.ember,
                                n: 30,
                                speed: (0.6, 2.0),
                                up: 1.4,
                                life: (1.0, 1.8),
                                grav: -1.6,
                                drag: 1.0,
                                size: (0.04, 0.07),
                                flutter: 0.6,
                            },
                        );
                        burst(
                            &mut commands,
                            &mut r,
                            at,
                            Burst {
                                mesh: &kit.cube,
                                mat: &kit.ash,
                                n: 18,
                                speed: (0.6, 1.8),
                                up: 0.6,
                                life: (1.0, 1.6),
                                grav: 2.5,
                                drag: 1.5,
                                size: (0.05, 0.09),
                                flutter: 0.0,
                            },
                        );
                    }
                }
            }
            Fx::Defect { unit } => {
                let Some((_, p)) = find(unit) else { continue };
                // hale kırılır: altın kırıklar halka gibi dağılır, altında kor
                let halo = p + Vec3::Y * 1.25;
                for i in 0..22 {
                    let a = i as f32 / 22.0 * TAU;
                    let vel = Vec3::new(a.cos(), r.range(0.2, 0.8), a.sin()) * r.range(1.6, 2.6);
                    let life = r.range(0.9, 1.5);
                    commands.spawn((
                        Mesh3d(kit.cube.clone()),
                        MeshMaterial3d(kit.shard.clone()),
                        Transform::from_translation(halo + Vec3::new(a.cos(), 0.0, a.sin()) * 0.2).with_scale(Vec3::splat(0.11)),
                        Particle {
                            vel,
                            life,
                            max: life,
                            grav: 5.0,
                            drag: 0.6,
                            spin: Vec3::splat(8.0),
                            size: 0.11,
                            flutter: 0.0,
                            grow: 0.0,
                            trail: false,
                        },
                        BoardItem,
                    ));
                }
                burst(
                    &mut commands,
                    &mut r,
                    p + Vec3::Y * 0.5,
                    Burst {
                        mesh: &kit.cube,
                        mat: &kit.ember,
                        n: 24,
                        speed: (0.8, 2.2),
                        up: 1.2,
                        life: (1.0, 1.6),
                        grav: -1.2,
                        drag: 1.0,
                        size: (0.04, 0.07),
                        flutter: 0.5,
                    },
                );
            }
            Fx::Slash { striker, victim } => {
                let (Some((side, a)), Some((_, b))) = (find(striker), find(victim)) else { continue };
                // kurbanın önünde, saldırı yönüne dik yatık bir yay
                let dir = (b - a).with_y(0.0).normalize_or(Vec3::X);
                let side_v = Vec3::Y.cross(dir);
                let centre = b - dir * 0.35 + Vec3::Y * 0.75;
                let mat = if side == Side::Heaven { &kit.shard } else { &kit.ember };
                let n = 16;
                for i in 0..n {
                    let f = i as f32 / (n - 1) as f32;
                    let ang = (f - 0.5) * 2.4;
                    let p = centre + side_v * ang.sin() * 0.62 + Vec3::Y * (ang.cos() - 0.7) * 0.5 + dir * ang.cos() * 0.15;
                    let tangent = (side_v * ang.cos() - Vec3::Y * ang.sin() * 0.8).normalize_or_zero();
                    // uç önce söner: savrulma yönünde iz
                    let life = 0.12 + 0.2 * f;
                    commands.spawn((
                        Mesh3d(kit.cube.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(p).with_rotation(Quat::from_rotation_arc(Vec3::Y, tangent)).with_scale(Vec3::new(0.05, 0.2, 0.05)),
                        Particle {
                            vel: tangent * 1.5 + dir * 0.8,
                            life,
                            max: life,
                            grav: 0.0,
                            drag: 4.0,
                            spin: Vec3::ZERO,
                            size: 0.1 + 0.06 * (f * PI).sin(),
                            flutter: 0.0,
                            grow: 0.0,
                            trail: true,
                        },
                        BoardItem,
                    ));
                }
            }
            Fx::Sparks(at) => {
                burst(
                    &mut commands,
                    &mut r,
                    at,
                    Burst {
                        mesh: &kit.cube,
                        mat: &kit.gold,
                        n: 6,
                        speed: (0.4, 1.0),
                        up: 0.4,
                        life: (0.2, 0.4),
                        grav: 2.0,
                        drag: 2.0,
                        size: (0.008, 0.014),
                        flutter: 0.0,
                    },
                );
            }
            Fx::Step { at, terrain } => {
                use crate::sim::units::Terrain;
                let (mat, n, up, grav) = match terrain {
                    Terrain::Shadow => (&kit.ember, 4, 1.4, 1.5),
                    Terrain::Blood => (&kit.blood, 4, 1.0, 7.0),
                    Terrain::Cloud => (&kit.feather, 3, 0.2, -0.2),
                    Terrain::Garden => continue,
                    _ => (&kit.dust, 4, 0.1, 0.6),
                };
                burst(
                    &mut commands,
                    &mut r,
                    at + Vec3::Y * 0.05,
                    Burst {
                        mesh: &kit.cube,
                        mat,
                        n,
                        speed: (0.3, 0.9),
                        up,
                        life: (0.35, 0.7),
                        grav,
                        drag: 3.0,
                        size: (0.025, 0.045),
                        flutter: 0.0,
                    },
                );
            }
            Fx::Feather(at) => {
                burst(
                    &mut commands,
                    &mut r,
                    at,
                    Burst {
                        mesh: &kit.quad,
                        mat: &kit.feather,
                        n: 1,
                        speed: (0.1, 0.4),
                        up: 0.0,
                        life: (1.6, 2.4),
                        grav: 0.6,
                        drag: 2.0,
                        size: (0.07, 0.1),
                        flutter: 2.2,
                    },
                );
            }
            Fx::Ash(at) => {
                burst(
                    &mut commands,
                    &mut r,
                    at,
                    Burst {
                        mesh: &kit.cube,
                        mat: &kit.ash,
                        n: 3,
                        speed: (0.2, 0.6),
                        up: 1.6,
                        life: (0.8, 1.4),
                        grav: -0.5,
                        drag: 1.0,
                        size: (0.03, 0.06),
                        flutter: 0.6,
                    },
                );
            }
            Fx::Roar { at, side } => {
                let ground = at.with_y(0.07);
                if side == Side::Heaven {
                    wave(&mut commands, &kit, &kit.shard, ground, 0.3, 2.2, 0.7);
                    for _ in 0..16 {
                        let off = Vec3::new(r.range(-0.6, 0.6), r.range(0.2, 1.2), r.range(-0.6, 0.6));
                        mote(&mut commands, &kit.cube, &kit.gold, at + off, Vec3::new(0.0, r.range(0.8, 1.8), 0.0), r.range(0.9, 1.5), -0.5, r.range(0.04, 0.07), 0.1);
                    }
                } else {
                    wave(&mut commands, &kit, &kit.rift, ground, 0.2, 1.4, 0.5);
                    wave(&mut commands, &kit, &kit.ember, ground, 0.3, 2.0, 0.6);
                    kick.amp = kick.amp.max(0.06 * crate::anim::juice());
                    kick.age = 0.0;
                    for mat in [&kit.ash, &kit.ember] {
                        burst(
                            &mut commands,
                            &mut r,
                            ground,
                            Burst {
                                mesh: &kit.cube,
                                mat,
                                n: 14,
                                speed: (1.0, 2.6),
                                up: 0.3,
                                life: (0.4, 0.9),
                                grav: 6.0,
                                drag: 1.5,
                                size: (0.04, 0.07),
                                flutter: 0.0,
                            },
                        );
                    }
                }
            }
            Fx::Bolt { from, to, side } => {
                let mat = if side == Side::Heaven { kit.shard.clone() } else { kit.ember.clone() };
                commands.spawn((
                    Mesh3d(kit.orb.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(from).with_scale(Vec3::splat(0.0)),
                    Bolt { from, to, t: 0.0 },
                    BoardItem,
                ));
            }
        }
    }
}

pub fn particles(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    mut q: Query<(Entity, &mut Particle, &mut Transform), Without<Bolt>>,
    mut bolts: Query<(Entity, &mut Bolt, &mut Transform, &MeshMaterial3d<StandardMaterial>), Without<Particle>>,
    dice: Res<crate::dice::DiceShow>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    for (e, mut p, mut t) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let drag = (1.0 - p.drag * dt).max(0.0);
        p.vel *= drag;
        p.vel.y -= p.grav * dt;
        let sway = if p.flutter > 0.0 {
            Vec3::new((now * 5.0 + p.size * 90.0).sin(), 0.0, (now * 4.0 + p.size * 70.0).cos()) * p.flutter * 0.4
        } else {
            Vec3::ZERO
        };
        t.translation += (p.vel + sway) * dt;
        let spin = p.spin * dt;
        t.rotate(Quat::from_euler(EulerRot::XYZ, spin.x, spin.y, spin.z));
        let k = (p.life / p.max).clamp(0.0, 1.0);
        let born = if p.grow > 0.0 { ((p.max - p.life) / p.grow).min(1.0) } else { 1.0 };
        if p.trail {
            t.scale = Vec3::new(p.size * 0.45 * k, p.size * 2.2 * k.sqrt(), p.size * 0.45 * k);
        } else {
            t.scale = Vec3::splat(p.size * k.sqrt() * born);
        }
        if t.translation.y < -0.3 && p.grav > 0.0 {
            commands.entity(e).despawn();
        }
    }
    // menzilli saldırı: top atıcının önünde birikir, zarlar düşerken kavisle
    // uçar ve sonuç açıldığı anda varır; varınca küçük kıvılcım
    let mut r = Rand((now * 977.0) as u32 | 1);
    for (e, mut b, mut t, mat) in &mut bolts {
        b.t += dt;
        let (charge, k) = if dice.active() && dice.stage == 0 {
            crate::anim::bolt(dice.t)
        } else {
            (1.0, (b.t / 0.38).min(1.0))
        };
        let arc = (k * PI).sin() * 0.9;
        let pulse = 1.0 + 0.12 * (1.0 - k) * (now * 18.0).sin() * charge;
        t.translation = b.from.lerp(b.to, k) + Vec3::Y * arc;
        t.scale = Vec3::splat(0.18 * charge * pulse);
        let ember = mat.0 != kit.shard;
        let m = if ember { &kit.ember } else { &kit.gold };
        if k > 0.0 && k < 1.0 {
            // uçarken kuyruk: geride kalan, sönen zerreler
            for _ in 0..3 {
                let life = r.range(0.15, 0.35);
                mote(&mut commands, &kit.cube, m, t.translation + r.dir(0.0) * 0.06, r.dir(0.3) * 0.3, life, if ember { -1.5 } else { 0.5 }, r.range(0.03, 0.05), 0.0);
            }
        } else if k <= 0.0 && charge > 0.05 && r.f() < 0.6 {
            // birikirken çevreden topa akan kıvılcım
            let off = r.dir(0.2) * 0.45;
            mote(&mut commands, &kit.cube, m, t.translation + off, -off * 3.0, 0.15, 0.0, 0.03, 0.0);
        }
        if k >= 1.0 {
            let m = if mat.0 == kit.shard { &kit.gold } else { &kit.ember };
            burst(
                &mut commands,
                &mut r,
                b.to,
                Burst {
                    mesh: &kit.cube,
                    mat: m,
                    n: 10,
                    speed: (1.5, 3.5),
                    up: 0.4,
                    life: (0.25, 0.5),
                    grav: 5.0,
                    drag: 1.0,
                    size: (0.03, 0.06),
                    flutter: 0.0,
                },
            );
            commands.entity(e).despawn();
        }
    }
}

/// Kızıl Ay'da tahtanın üstüne yağan kan: ışıksız ince çizgiler.
pub fn blood_rain(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    weather: Res<Weather>,
    rig: Res<CamRig>,
    game: Res<Game>,
    screen: Res<Screen>,
    mut drops: Query<(Entity, &mut Transform), With<Rain>>,
    mut acc: Local<f32>,
) {
    let dt = time.delta_secs();
    let storm = game.battle.setup.mission == crate::sim::orders::Mission::Flood;
    let ash = game.battle.setup.mission == crate::sim::orders::Mission::LastStand;
    let fall = if ash { Vec3::new(1.3, -2.3, 0.6) } else { Vec3::new(0.9, -15., 0.4) };
    for (e, mut t) in &mut drops {
        t.translation += fall * dt;
        if t.translation.y < 0.0 {
            commands.entity(e).despawn();
        }
    }
    let on = *screen == Screen::Battle && (storm || ash || game.battle.blood_moon);
    if !on || (!storm && !ash && weather.moon < 0.05) {
        *acc = 0.0;
        return;
    }
    *acc += dt
        * if storm {
            240.
        } else if ash {
            46.
        } else {
            260. * weather.moon
        };
    let mut r = Rand((time.elapsed_secs() * 7919.0) as u32 | 1);
    let tilt = Quat::from_rotation_arc(Vec3::Y, -fall.normalize());
    while *acc >= 1.0 {
        *acc -= 1.0;
        let p = Vec3::new(
            rig.target.x + r.range(-14.0, 14.0),
            r.range(1.0, 7.5),
            rig.target.y + r.range(-11.0, 11.0),
        );
        let mat = if storm {
            &kit.feather
        } else if ash {
            &kit.ash
        } else {
            &kit.rain
        };
        commands.spawn((
            Mesh3d(kit.streak.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(p)
                .with_rotation(tilt)
                .with_scale(if ash { Vec3::new(1., 0.09, 1.) } else { Vec3::ONE }),
            Rain,
            BoardItem,
        ));
    }
}

/// Tek parçacık (zerre, iz, kuyruk).
#[allow(clippy::too_many_arguments)]
fn mote(commands: &mut Commands, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, at: Vec3, vel: Vec3, life: f32, grav: f32, size: f32, grow: f32) {
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(at).with_scale(Vec3::splat(if grow > 0.0 { 0.0 } else { size })),
        Particle {
            vel,
            life,
            max: life,
            grav,
            drag: 0.4,
            spin: Vec3::splat(2.0),
            size,
            flutter: 0.0,
            grow,
            trail: false,
        },
        BoardItem,
    ));
}

/// Yerde genişleyen halka (`from` → `to` yarıçap, `life` sn).
fn wave(commands: &mut Commands, kit: &FxKit, mat: &Handle<StandardMaterial>, at: Vec3, from: f32, to: f32, life: f32) {
    commands.spawn((
        Mesh3d(kit.ring.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(at).with_rotation(Quat::from_rotation_x(-PI / 2.)).with_scale(Vec3::splat(from)),
        Wave {
            life,
            max: life,
            from,
            to,
            delay: 0.0,
        },
        BoardItem,
    ));
}

/// Halka, sütun ve ceset canlandırması; kamera tepmesinin sönümü.
pub fn shapes(
    mut commands: Commands,
    time: Res<Time>,
    mut kick: ResMut<Kick>,
    mut queue: ResMut<FxQueue>,
    mut waves: Query<(Entity, &mut Wave, &mut Transform), (Without<Pillar>, Without<Corpse>)>,
    mut pillars: Query<(Entity, &mut Pillar, &mut Transform), (Without<Wave>, Without<Corpse>)>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Transform), (Without<Wave>, Without<Pillar>)>,
) {
    use bevy::curve::{Curve, EaseFunction};
    let dt = time.delta_secs();
    kick.age += dt;
    for (e, mut w, mut t) in &mut waves {
        if w.delay > 0.0 {
            w.delay -= dt;
            t.scale = Vec3::ZERO;
            continue;
        }
        w.life -= dt;
        if w.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - w.life / w.max;
        let r = w.from + (w.to - w.from) * EaseFunction::CubicOut.sample_clamped(k);
        // halka yerde düz genişler (örgü XY düzleminde, yere yatırılmış)
        t.scale = Vec3::new(r, r, 1.0);
    }
    for (e, mut p, mut t) in &mut pillars {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let k = 1.0 - p.life / p.max;
        // birden uzar, sonra incelerek söner
        let h = p.h * EaseFunction::ExponentialOut.sample_clamped(k / 0.25);
        let w = p.w * (1.0 - EaseFunction::QuadraticIn.sample_clamped(k));
        t.scale = Vec3::new(w, h, w);
        t.translation.y = h * 0.5;
    }
    for (e, mut c, mut t) in &mut corpses {
        c.0 += dt;
        // 3 sn yatar, sonra 2,5 sn içinde küle dönüp toprağa karışır
        let k = ((c.0 - 3.0) / 2.5).clamp(0.0, 1.0);
        if k > 0.0 {
            t.translation.y = 0.05 - k * k * 0.6;
            let s = 0.52 * (1.0 - 0.6 * k);
            t.scale = Vec3::new(s, s * (1.0 - 0.7 * k), s);
            if (c.0 * 12.0) as u32 != ((c.0 - dt) * 12.0) as u32 {
                queue.push(Fx::Ash(t.translation.with_y(0.15)));
            }
        }
        if k >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

/// Darbe anında kamerayı kısa ve sönümlü sarsar (Sarsıntı ayarına bağlı).
pub fn kick_camera(kick: Res<Kick>, mut cam: Query<&mut Transform, With<crate::board::MainCamera>>) {
    let a = kick.amp * (-kick.age * 14.0).exp();
    if a < 1e-3 {
        return;
    }
    let Ok(mut t) = cam.single_mut() else { return };
    let off = Vec3::new((kick.age * 61.0).sin(), (kick.age * 47.0).cos() * 0.7, 0.0) * a;
    let rot = t.rotation;
    t.translation += rot * off;
}

/// Ortam: tahtanın üstünde süzülen altın zerre, Gölge karolarında yükselen kor,
/// Kan Gölü'nde patlayan kabarcık, Kızıl Ay'da savrulan kül.
pub fn ambient(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    game: Res<Game>,
    screen: Res<Screen>,
    rig: Res<CamRig>,
    weather: Res<Weather>,
    mut acc: Local<[f32; 8]>,
) {
    use crate::sim::units::Terrain;
    if *screen != Screen::Battle {
        return;
    }
    let dt = time.delta_secs();
    let mut r = Rand((time.elapsed_secs() * 4421.0) as u32 | 1);
    let centre = Vec3::new(rig.target.x, 0.0, rig.target.y);
    // altın zerre: göğün ışığı; Kızıl Ay'da azalır
    acc[0] += dt * 7.0 * (1.0 - 0.7 * weather.moon);
    while acc[0] >= 1.0 {
        acc[0] -= 1.0;
        let at = centre + Vec3::new(r.range(-11.0, 11.0), r.range(0.2, 2.5), r.range(-8.0, 8.0));
        let mat = if r.f() < 0.6 { &kit.gold } else { &kit.shard };
        let life = r.range(3.5, 6.0);
        commands.spawn((
            Mesh3d(kit.cube.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(at).with_scale(Vec3::ZERO),
            Particle {
                vel: Vec3::new(r.range(-0.15, 0.15), r.range(0.05, 0.25), r.range(-0.15, 0.15)),
                life,
                max: life,
                grav: 0.0,
                drag: 0.0,
                spin: Vec3::new(r.range(-2.0, 2.0), r.range(-2.0, 2.0), 0.0),
                size: r.range(0.025, 0.045),
                flutter: 0.15,
                grow: 1.2,
                trail: false,
            },
            BoardItem,
        ));
    }
    // karolar: Gölge kor savurur, Kan Gölü kabarır
    let shadow: Vec<Vec3> = game.battle.map.iter().filter(|(_, t)| **t == Terrain::Shadow).map(|(h, _)| crate::board::hex_pos(*h)).collect();
    let blood: Vec<Vec3> = game.battle.map.iter().filter(|(_, t)| **t == Terrain::Blood).map(|(h, _)| crate::board::hex_pos(*h)).collect();
    acc[1] += dt * 2.2 * shadow.len() as f32;
    while acc[1] >= 1.0 {
        acc[1] -= 1.0;
        let Some(p) = shadow.get((r.f() * shadow.len() as f32) as usize) else { break };
        let at = *p + Vec3::new(r.range(-0.7, 0.7), 0.1, r.range(-0.7, 0.7));
        let life = r.range(1.0, 2.0);
        mote(&mut commands, &kit.cube, &kit.ember, at, Vec3::new(r.range(-0.2, 0.2), r.range(0.6, 1.4), r.range(-0.2, 0.2)), life, -0.3, r.range(0.03, 0.05), 0.2);
    }
    acc[2] += dt * 1.2 * blood.len() as f32;
    while acc[2] >= 1.0 {
        acc[2] -= 1.0;
        let Some(p) = blood.get((r.f() * blood.len() as f32) as usize) else { break };
        let at = *p + Vec3::new(r.range(-0.6, 0.6), 0.12, r.range(-0.6, 0.6));
        burst(
            &mut commands,
            &mut r,
            at,
            Burst {
                mesh: &kit.cube,
                mat: &kit.blood,
                n: 3,
                speed: (0.4, 0.9),
                up: 2.0,
                life: (0.3, 0.5),
                grav: 6.0,
                drag: 0.5,
                size: (0.02, 0.035),
                flutter: 0.0,
            },
        );
    }
    // yaşayan karolar: bulut buğusu, bahçede yaprak, tahtta ışık sütunu, sütunlarda parıltı
    let of = |t: Terrain| -> Vec<Vec3> { game.battle.map.iter().filter(|(_, x)| **x == t).map(|(h, _)| crate::board::hex_pos(*h)).collect() };
    let (cloud, garden, pillars) = (of(Terrain::Cloud), of(Terrain::Garden), of(Terrain::Pillars));
    let pick = |r: &mut Rand, v: &Vec<Vec3>| v.get((r.f() * v.len() as f32) as usize).copied();
    acc[4] += dt * 0.5 * cloud.len() as f32;
    while acc[4] >= 1.0 {
        acc[4] -= 1.0;
        let Some(p) = pick(&mut r, &cloud) else { break };
        let at = p + Vec3::new(r.range(-0.6, 0.6), r.range(0.05, 0.3), r.range(-0.6, 0.6));
        let life = r.range(3.0, 5.0);
        // alçak, yuvarlak buğu topçuğu (düz dörtgen kâğıt gibi duruyordu)
        commands.spawn((
            Mesh3d(kit.orb.clone()),
            MeshMaterial3d(kit.feather.clone()),
            Transform::from_translation(at).with_scale(Vec3::ZERO),
            Particle {
                vel: Vec3::new(r.range(0.1, 0.25), 0.02, r.range(-0.05, 0.05)),
                life,
                max: life,
                grav: 0.0,
                drag: 0.0,
                spin: Vec3::new(0.0, 0.0, 0.0001),
                size: r.range(0.12, 0.22),
                flutter: 0.0,
                grow: 1.2,
                trail: false,
            },
            BoardItem,
        ));
    }
    acc[5] += dt * 0.7 * garden.len() as f32;
    while acc[5] >= 1.0 {
        acc[5] -= 1.0;
        let Some(p) = pick(&mut r, &garden) else { break };
        let at = p + Vec3::new(r.range(-0.5, 0.5), r.range(1.2, 1.8), r.range(-0.5, 0.5));
        let life = r.range(2.2, 3.2);
        commands.spawn((
            Mesh3d(kit.quad.clone()),
            MeshMaterial3d(kit.leaf.clone()),
            Transform::from_translation(at).with_scale(Vec3::ZERO),
            Particle {
                vel: Vec3::new(r.range(-0.1, 0.1), -0.1, r.range(-0.1, 0.1)),
                life,
                max: life,
                grav: 0.25,
                drag: 1.5,
                spin: Vec3::new(r.range(-3.0, 3.0), r.range(-3.0, 3.0), r.range(-3.0, 3.0)),
                size: r.range(0.06, 0.09),
                flutter: 1.6,
                grow: 0.4,
                trail: false,
            },
            BoardItem,
        ));
    }
    if let Some(h) = game.battle.throne() {
        acc[6] += dt * 9.0;
        let p = crate::board::hex_pos(h);
        while acc[6] >= 1.0 {
            acc[6] -= 1.0;
            let a = r.f() * TAU;
            let rad = r.range(0.05, 0.3);
            let at = p + Vec3::new(a.cos() * rad, r.range(0.3, 0.8), a.sin() * rad);
            mote(&mut commands, &kit.cube, if r.f() < 0.5 { &kit.gold } else { &kit.shard }, at, Vec3::new(0.0, r.range(0.9, 1.6), 0.0), r.range(1.6, 2.4), -0.1, r.range(0.025, 0.04), 0.3);
        }
    }
    acc[7] += dt * 0.8 * pillars.len() as f32;
    while acc[7] >= 1.0 {
        acc[7] -= 1.0;
        let Some(p) = pick(&mut r, &pillars) else { break };
        let at = p + Vec3::new(r.range(-0.6, 0.6), r.range(0.4, 1.8), r.range(-0.6, 0.6));
        mote(&mut commands, &kit.cube, &kit.shard, at, Vec3::new(0.0, 0.15, 0.0), r.range(0.5, 0.9), 0.0, r.range(0.03, 0.05), 0.25);
    }
    // Kızıl Ay: rüzgârla savrulan kül
    acc[3] += dt * 18.0 * weather.moon;
    while acc[3] >= 1.0 {
        acc[3] -= 1.0;
        let at = centre + Vec3::new(r.range(-13.0, 9.0), r.range(0.5, 4.0), r.range(-8.0, 8.0));
        let life = r.range(2.5, 4.0);
        mote(&mut commands, &kit.quad, &kit.ash, at, Vec3::new(r.range(1.2, 2.0), r.range(-0.3, 0.1), r.range(-0.3, 0.3)), life, 0.05, r.range(0.04, 0.07), 0.6);
    }
}

/// Şüphe halesi: şüphesi olan meleğin başında parçalı halka. Seviye arttıkça
/// parçalar kopar, açılır, titrer ve kızıla döner (4'te ihanet).
#[allow(clippy::type_complexity)]
pub fn halos(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    game: Res<Game>,
    views: Query<(&UnitView, &GlobalTransform)>,
    mut segs: Query<(Entity, &HaloSeg, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    const N: u8 = 12;
    let now = time.elapsed_secs();
    let b = &game.battle;
    let level = |id: u32| b.unit(id).filter(|u| u.alive() && u.side == Side::Heaven && game.sees(u)).map_or(0, |u| u.doubt);
    let mut have: Vec<u32> = Vec::new();
    for (e, seg, mut t, mut vis, mut mat) in &mut segs {
        let lv = level(seg.unit);
        let Some((_, gt)) = views.iter().find(|(v, _)| v.id == seg.unit).filter(|_| lv > 0) else {
            commands.entity(e).despawn();
            continue;
        };
        if seg.i == 0 {
            have.push(seg.unit);
        }
        // kopan parçalar: seviyeyle artan, sabit bir desen
        let gone: &[u8] = match lv {
            1 => &[4, 9],
            2 => &[1, 4, 6, 9],
            _ => &[0, 1, 4, 6, 7, 9, 11],
        };
        let want = if gone.contains(&seg.i) { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want {
            *vis = want;
        }
        let kind = b.unit(seg.unit).map(|u| u.kind);
        let ms = kind.map_or(0.5, crate::board::model_scale);
        let centre = gt.transform_point(Vec3::Y * 2.42 * ms);
        let a = seg.i as f32 / N as f32 * TAU + now * 0.4;
        let lvf = lv as f32;
        // açılma: kopuk uçlar dışa savrulur; titreme seviyeyle artar
        let drift = 1.0 + 0.08 * lvf * (seg.i as f32 * 2.3).sin().abs();
        let shake = Vec3::new((now * 31.0 + seg.i as f32).sin(), (now * 23.0 + seg.i as f32 * 1.7).sin(), 0.0) * 0.008 * lvf;
        t.translation = centre + Vec3::new(a.cos(), 0.0, a.sin()) * 0.44 * ms * drift + shake;
        t.rotation = Quat::from_rotation_y(-(a + std::f32::consts::FRAC_PI_2)) * Quat::from_rotation_z(0.12 * lvf * (seg.i as f32).sin());
        t.scale = Vec3::new(0.11 * ms / 0.5, 0.035, 0.035);
        let m = match lv {
            1 => &kit.gold,
            2 => &kit.ember,
            _ if (now * 6.0).sin() > 0.0 => &kit.rain,
            _ => &kit.ember,
        };
        if mat.0 != *m {
            mat.0 = m.clone();
        }
    }
    for (v, _) in &views {
        if level(v.id) > 0 && !have.contains(&v.id) {
            for i in 0..N {
                commands.spawn((
                    Mesh3d(kit.cube.clone()),
                    MeshMaterial3d(kit.gold.clone()),
                    Transform::from_scale(Vec3::ZERO),
                    Visibility::Hidden,
                    HaloSeg { unit: v.id, i },
                    BoardItem,
                ));
            }
        }
    }
}

/// Tehdit okları: seçili birliği bir sonraki turda vurabilecek görünür
/// düşmanlardan ona akan kızıl kesik çizgiler.
#[allow(clippy::too_many_arguments)]
pub fn threats(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    game: Res<Game>,
    dice: Res<crate::dice::DiceShow>,
    walkers: Query<(), With<crate::board::Walk>>,
    mut dashes: Query<(Entity, &Dash, &mut Transform)>,
    mut key: Local<Option<(u32, Vec<(u32, crate::sim::hex::Hex)>)>>,
) {
    use crate::board::hex_pos;
    let b = &game.battle;
    let sel = game
        .selected
        .and_then(|id| b.unit(id))
        .filter(|u| u.side == b.active && game.human_turn() && !dice.active() && walkers.is_empty());
    let now_key = sel.map(|s| (s.id, b.units.iter().filter(|u| u.alive()).map(|u| (u.id, u.hex)).collect::<Vec<_>>()));
    if now_key != *key {
        *key = now_key;
        for (e, ..) in &dashes {
            commands.entity(e).despawn();
        }
        let Some(s) = sel else { return };
        // düşmanın tur başındaki hâli: hareket ve saldırı hakları yenilenmiş
        let mut next = b.clone();
        for u in next.units.iter_mut().filter(|u| u.side != s.side) {
            u.moved = false;
            u.attacked = false;
        }
        for e in b.alive(s.side.other()).filter(|e| game.sees(e)) {
            let reach = next.in_range(e, e.hex, s.hex) || next.reachable(e.id).keys().any(|h| next.in_range(e, *h, s.hex));
            if !reach {
                continue;
            }
            let (a, z) = (hex_pos(e.hex), hex_pos(s.hex));
            let dir = (z - a).normalize_or_zero();
            let from = a + dir * 0.45 + Vec3::Y * 0.09;
            let to = z - dir * 0.55 + Vec3::Y * 0.09;
            let n = ((to - from).length() / 0.32).ceil().max(2.0) as u8;
            for i in 0..=n {
                commands.spawn((
                    Mesh3d(kit.cube.clone()),
                    MeshMaterial3d(kit.rift.clone()),
                    Transform::from_translation(from).with_scale(Vec3::ZERO),
                    Dash { from, to, i, n },
                    BoardItem,
                ));
            }
        }
        return;
    }
    // çizgiler hedefe doğru akar; son parça ok ucudur
    let now = time.elapsed_secs();
    for (_, d, mut t) in &mut dashes {
        let dir = (d.to - d.from).normalize_or_zero();
        let yaw = Quat::from_rotation_arc(Vec3::Z, dir);
        if d.i == d.n {
            let pulse = 1.0 + 0.15 * (now * 5.0).sin();
            t.translation = d.to;
            t.rotation = yaw * Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
            t.scale = Vec3::new(0.2, 0.03, 0.2) * pulse;
            continue;
        }
        let f = ((d.i as f32 + now * 1.6) / d.n as f32).fract();
        t.translation = d.from.lerp(d.to - dir * 0.12, f);
        t.rotation = yaw;
        // uçlarda incelir
        let k = (f * std::f32::consts::PI).sin().sqrt();
        t.scale = Vec3::new(0.07 * k, 0.025, 0.16 * k);
    }
}

/// Hedef karo el değiştirince renk dalgası ve yükselen sancak; karo boşalınca
/// sancak iner. Savaş yüklenince mevcut tutuşlar sessizce dikilir.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn captures(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<FxKit>,
    game: Res<Game>,
    screen: Res<Screen>,
    dice: Res<crate::dice::DiceShow>,
    mut kick: ResMut<Kick>,
    walkers: Query<(), With<crate::board::Walk>>,
    mut flags: Query<(Entity, &mut Flag, &mut Transform), Without<Cloth>>,
    mut cloths: Query<(&Cloth, &mut Transform), Without<Flag>>,
    mut held: Local<(u32, std::collections::BTreeMap<crate::sim::hex::Hex, Side>, bool)>,
) {
    use bevy::curve::{Curve, EaseFunction};
    use crate::board::hex_pos;
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    for (e, mut f, mut t) in &mut flags {
        if f.leaving {
            f.t -= dt * 1.6;
            if f.t <= 0.0 {
                commands.entity(e).despawn();
                continue;
            }
        } else {
            f.t = (f.t + dt * 1.1).min(1.0);
        }
        let k = if f.leaving { EaseFunction::QuadraticIn.sample_clamped(f.t) } else { EaseFunction::BackOut.sample_clamped(f.t) };
        t.translation.y = -1.3 * (1.0 - k);
    }
    for (c, mut t) in &mut cloths {
        t.rotation = Quat::from_rotation_y((now * 3.1 + c.0).sin() * 0.35) * Quat::from_rotation_x((now * 4.3 + c.0).sin() * 0.06);
    }
    // kurallar birliği hamlenin başında yerleştirir; efekt yürüyüş bitince
    if *screen != Screen::Battle || !game.started || dice.active() || !walkers.is_empty() {
        return;
    }
    let b = &game.battle;
    let fresh = held.0 != game.generation || !held.2;
    if fresh {
        *held = (game.generation, Default::default(), true);
    }
    let keys: Vec<crate::sim::hex::Hex> = b.map.keys().copied().filter(|h| b.objective(*h) || b.throne() == Some(*h)).collect();
    for h in keys {
        let occ = b.unit_at(h).filter(|u| u.alive()).map(|u| u.side);
        let old = held.1.get(&h).copied();
        if occ == old {
            continue;
        }
        // eski sancak iner
        for (_, mut f, _) in &mut flags {
            if f.hex == h {
                f.leaving = true;
            }
        }
        match occ {
            None => {
                held.1.remove(&h);
            }
            Some(side) => {
                held.1.insert(h, side);
                let at = hex_pos(h);
                if !fresh {
                    // renk merkezden dışa üç dalga hâlinde yayılır
                    let mat = if side == Side::Heaven { &kit.shard } else { &kit.rift };
                    for i in 0..3 {
                        commands.spawn((
                            Mesh3d(kit.ring.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_translation(at + Vec3::Y * 0.07).with_rotation(Quat::from_rotation_x(-PI / 2.)).with_scale(Vec3::ZERO),
                            Wave {
                                life: 0.6,
                                max: 0.6,
                                from: 0.15,
                                to: 0.95 + 0.25 * i as f32,
                                delay: i as f32 * 0.14,
                            },
                            BoardItem,
                        ));
                    }
                    kick.amp = kick.amp.max(0.04 * crate::anim::juice());
                    kick.age = 0.0;
                }
                let side_i = side.index();
                let base = at + Vec3::new(0.55, 0.0, -0.35);
                commands
                    .spawn((
                        Transform::from_translation(base.with_y(-1.3)),
                        Visibility::default(),
                        Flag {
                            hex: h,
                            t: if fresh { 1.0 } else { 0.0 },
                            leaving: false,
                        },
                        BoardItem,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(kit.cube.clone()),
                            MeshMaterial3d(kit.ash.clone()),
                            Transform::from_xyz(0.0, 0.75, 0.0).with_scale(Vec3::new(0.04, 1.5, 0.04)),
                        ));
                        p.spawn((Transform::from_xyz(0.0, 1.32, 0.0), Visibility::default(), Cloth(h.q as f32 * 1.3 + h.r as f32)))
                            .with_children(|c| {
                                c.spawn((
                                    Mesh3d(kit.cube.clone()),
                                    MeshMaterial3d(kit.cloth[side_i].clone()),
                                    Transform::from_xyz(0.24, 0.0, 0.0).with_scale(Vec3::new(0.46, 0.3, 0.02)),
                                ));
                            });
                    });
            }
        }
    }
}
