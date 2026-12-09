// References
// - https://github.com/id-Software/Quake/blob/master/QW/client/pmove.c
// - https://adrianb.io/2015/02/14/bunnyhop.html

use bevy::prelude::{Vec3, *};

use super::config::PlayerMotionConfig;

const MAX_AIR_SPEED_HACK: f32 = 30.0;
const MAX_GROUND_SPEED_HACK: f32 = 320.0 / 39.0;
const MAX_ACCEL_HACK: f32 = (10.0) * MAX_GROUND_SPEED_HACK;

pub fn update_vel_ground(wishdir: Vec3, vel: Vec3, frame_time: f32) -> Vec3 {
    // let vel = friction(vel, frame_time);
    let current_speed = vel.dot(wishdir);
    let add_speed = (MAX_GROUND_SPEED_HACK - current_speed).clamp(0.0, MAX_ACCEL_HACK * frame_time);

    vel + add_speed * wishdir
}

pub fn update_vel_air(wishdir: Vec3, vel: Vec3, frame_time: f32) -> Vec3 {
    let current_speed = vel.dot(wishdir);
    let add_speed = (MAX_AIR_SPEED_HACK - current_speed).clamp(0.0, MAX_ACCEL_HACK * frame_time);

    vel + add_speed * wishdir
}

//////////////////

pub fn accelerate(
    direction: Vec3,
    curr_velocity: Vec3,
    max_acceleration: f32,
    max_velocity: f32,
    time: &Res<Time>,
) -> Vec3 {
    let projected = curr_velocity.dot(direction);
    let acceleration = (max_velocity - projected).clamp(0.0, max_acceleration * time.delta_secs());

    curr_velocity + direction * acceleration

    // let curr_speed = curr_velocity.dot(direction);
    // let add_speed = max_velocity - curr_speed;
    // if add_speed <= 0.0 {
    //     return curr_velocity;
    // }
    // let mut accel_speed = (x) * time.delta_secs() * max_velocity;
    // if accel_speed > add_speed {
    //     accel_speed = add_speed;
    // }

    // curr_velocity + direction * accel_speed
}

pub fn ground_move(
    direction: Vec3,
    landed_time: f64,
    curr_velocity: &mut Vec3,
    time: &Res<Time>,
    speed_mod: f32,
    motion_config: &Res<PlayerMotionConfig>,
) {
    // Friction
    let speed = curr_velocity.length();
    if time.elapsed_secs_f64() - landed_time >= motion_config.friction_delay && speed != 0.0 {
        let drop = speed * motion_config.friction * time.delta_secs();
        *curr_velocity *= (speed - drop).max(0.0) / speed;
    }

    *curr_velocity = accelerate(
        direction,
        *curr_velocity,
        motion_config.max_acceleration() * speed_mod,
        motion_config.max_velocity_ground * speed_mod,
        time,
    );
}

pub fn air_move(
    direction: Vec3,
    curr_velocity: &mut Vec3,
    time: &Res<Time>,
    speed_mod: f32,
    motion_config: &Res<PlayerMotionConfig>,
) {
    *curr_velocity = accelerate(
        direction,
        *curr_velocity,
        motion_config.max_acceleration() * speed_mod,
        motion_config.max_velocity_air * speed_mod,
        time,
    );
}
