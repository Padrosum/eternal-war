//! Fragman kaydı: `EW_REC=klasör` ile oyun kendi kendine oynar, zaman her
//! karede sabit 1/30 sn ilerler (kayıt yavaşlasa da hareket akıcı kalır) ve her
//! kare `klasör/f00000.png` olarak yazılır. Kamera `EW_REC_CAM` yolunu izler,
//! arayüz gizlenir (`EW_REC_UI=1` gösterir). Süre `EW_REC_SECS` (varsayılan 10),
//! kayıt `EW_REC_FROM` saniyesinde başlar (varsayılan 3, modeller yüklensin).
//!
//! `EW_REC_CAM`: `t,x,z,yaw,dist,pitch;…` anahtarları; aralar yumuşak geçişli.

use std::time::Duration;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::camera::visibility::VisibilitySystems;
use bevy::time::TimeUpdateStrategy;

pub const FPS: f64 = 30.0;

#[derive(Clone, Copy)]
pub struct Key {
    t: f32,
    target: Vec2,
    yaw: f32,
    dist: f32,
    pitch: f32,
}

#[derive(Resource)]
pub struct Rec {
    dir: String,
    from: f32,
    secs: f32,
    frame: u32,
    ui: bool,
    keys: Vec<Key>,
}

impl Rec {
    pub fn from_env() -> Option<Rec> {
        let dir = std::env::var("EW_REC").ok().filter(|s| !s.is_empty())?;
        std::fs::create_dir_all(&dir).ok()?;
        let keys = std::env::var("EW_REC_CAM")
            .unwrap_or_default()
            .split(';')
            .filter_map(|k| {
                let v: Vec<f32> = k.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (v.len() >= 5).then(|| Key {
                    t: v[0],
                    target: Vec2::new(v[1], v[2]),
                    yaw: v[3].to_radians(),
                    dist: v[4],
                    pitch: v.get(5).copied().unwrap_or(52.0).to_radians(),
                })
            })
            .collect();
        Some(Rec {
            dir,
            from: crate::env("EW_REC_FROM").unwrap_or(3.0),
            secs: crate::env("EW_REC_SECS").unwrap_or(10.0),
            frame: 0,
            ui: std::env::var("EW_REC_UI").ok().as_deref() == Some("1"),
            keys,
        })
    }

    /// Kayıt saatindeki kamera (hedef, yaw, uzaklık, eğim); yol yoksa None.
    pub fn camera(&self, elapsed: f32) -> Option<(Vec3, f32, f32, f32)> {
        let first = self.keys.first()?;
        let t = elapsed - self.from;
        let (a, b) = match self.keys.iter().position(|k| k.t > t) {
            None => (*self.keys.last()?, *self.keys.last()?),
            Some(0) => (*first, *first),
            Some(i) => (self.keys[i - 1], self.keys[i]),
        };
        let s = if b.t > a.t { ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0) } else { 0.0 };
        let s = s * s * (3.0 - 2.0 * s);
        let target = a.target.lerp(b.target, s);
        Some((
            Vec3::new(target.x, 0.0, target.y),
            a.yaw + (b.yaw - a.yaw) * s,
            a.dist + (b.dist - a.dist) * s,
            a.pitch + (b.pitch - a.pitch) * s,
        ))
    }
}

pub fn install(app: &mut App, rec: Rec) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / FPS)))
        .insert_resource(rec)
        .add_systems(PostUpdate, hide_ui.before(VisibilitySystems::VisibilityPropagate))
        .add_systems(Last, capture);
}

fn hide_ui(rec: Res<Rec>, mut roots: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>) {
    if rec.ui {
        return;
    }
    for mut v in &mut roots {
        *v = Visibility::Hidden;
    }
}

fn capture(mut commands: Commands, time: Res<Time>, mut rec: ResMut<Rec>) {
    let t = time.elapsed_secs();
    let total = (rec.secs * FPS as f32).round() as u32;
    if t < rec.from {
        return;
    }
    if rec.frame < total {
        let path = format!("{}/f{:05}.png", rec.dir, rec.frame);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    } else if rec.frame > total + 45 {
        // bekleyen ekran görüntüleri yazılsın diye birkaç kare daha
        commands.write_message(AppExit::Success);
    }
    rec.frame += 1;
}
