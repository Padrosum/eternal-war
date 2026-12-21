//! Savaş atmosferi: darbede tüy ve kıvılcım (melek) ya da kor ve kan (iblis),
//! ölümde tüy yağmuru ya da yükselen kor ve kül, ihanette kırılan halenin altın
//! kırıkları, menzilli saldırıda uçan ışık/ateş topu, Kızıl Ay'da kan yağmuru.
//! Parçacıklar ışıksız, opak küçük örgüler (PS2 alfa testi gibi); küçülerek söner.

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
    };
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
            },
            BoardItem,
        ));
    }
}

pub fn spawn(mut commands: Commands, time: Res<Time>, kit: Res<FxKit>, mut queue: ResMut<FxQueue>, views: Query<(&UnitView, &GlobalTransform)>) {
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
                let at = at + Vec3::Y * 0.6;
                match side {
                    Side::Heaven => {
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
            Fx::Bolt { from, to, side } => {
                let mat = if side == Side::Heaven { kit.shard.clone() } else { kit.ember.clone() };
                commands.spawn((
                    Mesh3d(kit.orb.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(from).with_scale(Vec3::splat(0.18)),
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
        t.scale = Vec3::splat(p.size * k.sqrt());
        if t.translation.y < -0.3 && p.grav > 0.0 {
            commands.entity(e).despawn();
        }
    }
    // menzilli saldırı: kavisle uçan top, varınca küçük kıvılcım
    let mut r = Rand((now * 977.0) as u32 | 1);
    for (e, mut b, mut t, mat) in &mut bolts {
        b.t += dt / 0.38;
        let k = b.t.min(1.0);
        let arc = (k * PI).sin() * 0.9;
        t.translation = b.from.lerp(b.to, k) + Vec3::Y * arc;
        if b.t >= 1.0 {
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
