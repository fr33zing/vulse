use std::f32::consts::PI;

use bevy::prelude::*;

pub const SCALE: Vec3 = Vec3::splat(1.0 / 39.37008);
pub const ROTATION_AXIS: Vec3 = Vec3::X;
pub const ROTATION: f32 = PI / -2.0;

pub fn tb_to_bevy(p: Vec3) -> Vec3 {
    (p * SCALE).rotate_axis(ROTATION_AXIS, ROTATION)
}

pub fn tb_position_to_bevy(length: Vec3) -> Vec3 {
    length * SCALE
}

pub fn tb_angle_to_bevy(angle: Vec3) -> Vec3 {
    angle.rotate_axis(ROTATION_AXIS, ROTATION)
}

pub fn tb_light_to_bevy(light: f32) -> f32 {
    light * 1000.0
}
