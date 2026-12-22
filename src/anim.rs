//! Birim canlandırma eğrileri (Bevy'nin kendi `EaseFunction` eğrileri; ek kütüphane yok).
//!
//! Anti-slop kuralı (antislop R-19, get-design-done gaming-patterns): her hareketin bir
//! amacı var, hiçbiri süs için döngüye sokulmaz; darbe "suyu" az ve ayardan kısılabilir;
//! hiçbir girdi animasyon bitsin diye beklemez (Boşluk yürüyüşü ve zarı geçer).
//!
//! - Saldırı: hazırlık (geri çekilme) → vuruş → tutma → dönüş. Vuruş, zarların
//!   düştüğü ana (`dice::TUMBLE`) denk gelir; hasar, ses ve tüy/kor aynı karede.
//! - Darbe: geldiği yönden geri itilip sönümlü yayla yerine oturur.
//! - Ölüm: sendeler, yerçekimiyle devrilir, küçük bir sekmeyle durur.
//! - Yürüyüş: hızlanır/yavaşlar, adım ritmi kat edilen yola bağlı.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use bevy::curve::{Curve, EaseFunction};

use crate::dice::TUMBLE;

/// Sarsıntı ayarı: 0 tam, 1 yarım, 2 kapalı.
pub static SHAKE: AtomicU8 = AtomicU8::new(0);

/// Tur başı komutan sahnesi: 0 açık, 1 kapalı.
pub static SCENE: AtomicU8 = AtomicU8::new(0);

pub fn scene_on() -> bool {
    SCENE.load(Relaxed) == 0
}

/// Komutan sahnesinin süresi (sn); her girdi sahneyi bitirir.
pub const ROAR: f32 = 1.5;

/// Sahnede kameranın komutana yaklaşma payı (0..1).
pub fn roar_cam(t: f32) -> f32 {
    if t < 0.4 {
        ease(EaseFunction::CubicInOut, t / 0.4)
    } else {
        1.0 - ease(EaseFunction::CubicInOut, span(t, ROAR - 0.4, ROAR))
    }
}

/// Komutanın jesti: melek süzülerek yükselir, iblis çömelip yere vurur.
/// (yükseklik, kanat açıklığı 0..1)
pub fn roar(t: f32, heaven: bool) -> (f32, f32) {
    let open = ease(EaseFunction::BackOut, span(t, 0.25, 0.6)) * (1.0 - ease(EaseFunction::SineInOut, span(t, 1.0, ROAR)));
    let h = if heaven {
        0.35 * open
    } else if t < 0.45 {
        -0.08 * ease(EaseFunction::QuadraticOut, span(t, 0.2, 0.45))
    } else if t < 0.75 {
        0.45 * (span(t, 0.45, 0.75) * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    (h, open)
}

/// İblisin yere vurduğu an.
pub const STOMP: f32 = 0.75;

/// Darbe tepkilerinin genliği (ayardan).
pub fn juice() -> f32 {
    [1.0, 0.5, 0.0][SHAKE.load(Relaxed).min(2) as usize]
}

fn ease(f: EaseFunction, t: f32) -> f32 {
    f.sample_clamped(t)
}

fn span(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

/// Saldırı zaman çizelgesi (zar saati `t`, saniye). Değer hedefe doğru uzanma
/// katsayısı: hazırlıkta eksi (geri çekilir), vuruşta 1.
pub fn strike(t: f32) -> f32 {
    const WIND: f32 = TUMBLE - 0.5;
    const HIT: f32 = TUMBLE - 0.12;
    const HOLD: f32 = TUMBLE + 0.18;
    const BACK: f32 = TUMBLE + 0.7;
    if t < WIND {
        -0.28 * ease(EaseFunction::CubicOut, span(t, 0.0, WIND))
    } else if t < HIT {
        -0.28 + 1.28 * ease(EaseFunction::QuarticIn, span(t, WIND, HIT))
    } else if t < HOLD {
        1.0
    } else {
        1.0 - ease(EaseFunction::CubicInOut, span(t, HOLD, BACK))
    }
}

/// Vuruş anında gövdenin ezilip uzaması (1 = normal); yalnız darbe karesinde.
pub fn squash(t: f32) -> f32 {
    let k = span(t, TUMBLE - 0.12, TUMBLE + 0.25);
    if k <= 0.0 || k >= 1.0 {
        return 1.0;
    }
    1.0 - 0.12 * juice() * (1.0 - ease(EaseFunction::CubicOut, k)) * (k * 12.0).min(1.0)
}

/// Lider saldırısı: hazırlıkta yükselir, vuruşta iner (0..1 yükseklik).
pub fn leap(t: f32) -> f32 {
    if t < TUMBLE - 0.12 {
        ease(EaseFunction::CubicOut, span(t, 0.0, TUMBLE - 0.3))
    } else {
        1.0 - ease(EaseFunction::QuadraticIn, span(t, TUMBLE - 0.12, TUMBLE))
    }
}

/// Darbe alan birliğin geri itilmesi; `age` darbeden beri geçen süre.
/// Sönümlü yay: önce geri savrulur, sonra hafifçe ileri taşıp oturur.
pub fn recoil(age: f32) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    juice() * 0.32 * (-age * 7.5).exp() * (age * 15.0).sin().max(-0.35) * (1.0 - span(age, 0.5, 0.6))
}

/// Ölüm: 0..1.1 sn. (geri savrulma, devrilme açısı 0..1, çökme 0..1)
pub fn death(age: f32) -> (f32, f32, f32) {
    // sendeleme: darbenin yönünde iki adım geri
    let stagger = ease(EaseFunction::QuadraticOut, span(age, 0.0, 0.3)) * 0.25 * juice().max(0.4);
    // devrilme: önce yavaş eğilir, sonra yerçekimiyle düşer, küçük sekmeyle durur
    let tip = span(age, 0.12, 0.75);
    let fall = if tip < 1.0 {
        ease(EaseFunction::QuadraticIn, tip)
    } else {
        1.0
    };
    let settle = span(age, 0.75, 1.05);
    let bounce = (settle * std::f32::consts::PI).sin() * 0.06 * (1.0 - settle);
    let sink = ease(EaseFunction::SmoothStep, span(age, 0.6, 1.05));
    (stagger, fall - bounce, sink)
}

/// Yürüyüş hızı katsayısı: ilk ve son karoda yumuşak hızlanma/yavaşlama.
pub fn gait(done: f32, left: f32) -> f32 {
    let start = 0.35 + 0.65 * ease(EaseFunction::QuadraticOut, (done / 0.55).min(1.0));
    let stop = 0.22 + 0.78 * ease(EaseFunction::QuadraticOut, (left / 0.75).min(1.0));
    start.min(stop)
}

/// Adım ritmi: kat edilen yola bağlı ayak basışı (0..1 yükseklik).
pub fn step_bob(dist: f32) -> f32 {
    let p = (dist / 0.42).fract();
    // basışta hızlı iner, havada yavaşlar
    ease(EaseFunction::SineOut, 1.0 - (2.0 * p - 1.0).abs())
}

/// Kanat çırpışı: aşağı vuruş hızlı, yukarı toplama yavaş (-1..1).
pub fn flap(x: f32) -> f32 {
    let p = x.rem_euclid(1.0);
    const DOWN: f32 = 0.38;
    if p < DOWN {
        1.0 - 2.0 * ease(EaseFunction::CubicIn, p / DOWN)
    } else {
        -1.0 + 2.0 * ease(EaseFunction::SineInOut, (p - DOWN) / (1.0 - DOWN))
    }
}

/// Menzilli atış: top elde birikir, vuruş anında hedefe varır.
/// (ölçek 0..1, uçuş 0..1)
pub fn bolt(t: f32) -> (f32, f32) {
    const FLY: f32 = 0.32;
    let launch = TUMBLE - FLY;
    let charge = ease(EaseFunction::BackOut, span(t, 0.1, launch - 0.05));
    let fly = ease(EaseFunction::QuadraticIn, span(t, launch, TUMBLE));
    (charge, fly)
}

/// Silah kolu (yakın dövüş), omuzdan açı (rad; eksi = el öne ve yukarı, artı = geriye).
/// Hazırlıkta başın üstüne kalkar, vuruşta öne doğru iner (balta gibi), tutar, döner.
pub fn arm_strike(t: f32) -> f32 {
    const WIND: f32 = TUMBLE - 0.5;
    const HIT: f32 = TUMBLE - 0.12;
    const HOLD: f32 = TUMBLE + 0.18;
    const BACK: f32 = TUMBLE + 0.7;
    const UP: f32 = -2.75;
    const DOWN: f32 = -0.8;
    if t < WIND {
        UP * ease(EaseFunction::CubicOut, span(t, 0.0, WIND))
    } else if t < HIT {
        UP + (DOWN - UP) * ease(EaseFunction::QuarticIn, span(t, WIND, HIT))
    } else if t < HOLD {
        DOWN
    } else {
        DOWN * (1.0 - ease(EaseFunction::CubicInOut, span(t, HOLD, BACK)))
    }
}

/// Menzilli atış: (öndeki kol, çeken kol) açıları. Yay gerilir, atışta bırakılır.
pub fn arm_draw(t: f32) -> (f32, f32) {
    let (charge, fly) = bolt(t);
    let back = 1.0 - ease(EaseFunction::CubicInOut, span(t, TUMBLE + 0.1, TUMBLE + 0.7));
    let front = -1.45 * charge.min(1.0) * back;
    // çeken kol gerilir, bırakınca öne savrulur
    let pull = if fly > 0.0 { -1.45 + 0.6 * (1.0 - fly) } else { -1.45 * charge.min(1.0) + 0.5 * charge.min(1.0) };
    (front, pull * back)
}

/// Çene açıklığı 0..1: vuruş anında haykırış.
pub fn shout(t: f32) -> f32 {
    let k = span(t, TUMBLE - 0.2, TUMBLE + 0.45);
    if k <= 0.0 || k >= 1.0 {
        return 0.0;
    }
    (k * std::f32::consts::PI).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strike_lands_on_dice() {
        assert!(strike(0.0).abs() < 1e-4);
        assert!(strike(TUMBLE - 0.5) < -0.2);
        assert!((strike(TUMBLE) - 1.0).abs() < 1e-4);
        assert!(strike(TUMBLE + 0.8).abs() < 1e-4);
    }

    #[test]
    fn bolt_arrives_on_dice() {
        assert!(bolt(TUMBLE).1 >= 0.999);
        assert!(bolt(TUMBLE - 0.4).1 <= 0.0);
    }

    #[test]
    fn death_ends_lying() {
        let (_, fall, sink) = death(1.2);
        assert!((fall - 1.0).abs() < 1e-4 && (sink - 1.0).abs() < 1e-4);
    }

    #[test]
    fn arm_strike_rests_at_ends() {
        assert!(arm_strike(0.0).abs() < 1e-4);
        assert!(arm_strike(TUMBLE + 0.8).abs() < 1e-4);
        assert!(arm_strike(TUMBLE) < -0.5);
    }

    #[test]
    fn flap_is_continuous() {
        for i in 0..100 {
            let a = flap(i as f32 / 100.0);
            let b = flap((i as f32 + 0.5) / 100.0);
            assert!((a - b).abs() < 0.2, "{i}");
        }
    }
}
