//! blender/dice.py üretir; elle düzenleme. i. öğe, (i+1) yüzünü yukarı getiren dönme.

use bevy::math::Quat;

pub const LIGHT: [Quat; 6] = [
    Quat::from_xyzw(-0.000000, -0.000000, -0.707107, 0.707107),
    Quat::from_xyzw(0.500000, 0.500000, -0.500000, 0.500000),
    Quat::from_xyzw(0.000000, 0.000000, 1.000000, 0.000000),
    Quat::from_xyzw(0.000000, 0.000000, 0.000000, 1.000000),
    Quat::from_xyzw(-0.500000, 0.500000, 0.500000, 0.500000),
    Quat::from_xyzw(0.000000, 0.000000, 0.707107, 0.707107),
];

pub const BLOOD: [Quat; 6] = [
    Quat::from_xyzw(-0.000000, -0.000000, -0.707107, 0.707107),
    Quat::from_xyzw(0.500000, 0.500000, -0.500000, 0.500000),
    Quat::from_xyzw(0.000000, 0.000000, 1.000000, 0.000000),
    Quat::from_xyzw(0.000000, 0.000000, 0.000000, 1.000000),
    Quat::from_xyzw(-0.500000, 0.500000, 0.500000, 0.500000),
    Quat::from_xyzw(0.000000, 0.000000, 0.707107, 0.707107),
];
