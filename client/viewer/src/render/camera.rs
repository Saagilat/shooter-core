//! Playback advance and camera modes for the viewer.
use crate::launcher::{Launcher, Mode};
use crate::render::{to_vec3, ViewerCamera};
use crate::scene::Scene;
use crate::state::{CameraMode, Playback, ViewerConfig, ViewerState};
use bevy::prelude::*;
use bevy::render::camera::Projection;

pub fn playback_system(time: Res<Time>, scene: Option<Res<Scene>>, mut playback: ResMut<Playback>) {
    let Some(scene) = scene else {
        playback.acc = 0.0;
        playback.last_step = 0;
        return;
    };
    let count = scene.snapshot_count();
    if count == 0 || !playback.playing {
        playback.acc = 0.0;
        playback.last_step = 0;
        return;
    }
    let hz = scene.replay.meta.tick_hz.max(1.0) as f32;
    playback.acc += time.delta_secs() * playback.speed * hz;
    let step = playback.acc.floor() as usize;
    playback.last_step = step;
    if step > 0 {
        playback.acc -= step as f32;
        playback.index = (playback.index + step).min(count - 1);
        if playback.index >= count - 1 {
            playback.index = count - 1;
            playback.playing = false;
            playback.acc = 0.0;
            playback.last_step = 0;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn camera_system(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    config: Res<ViewerConfig>,
    launcher: Res<Launcher>,
    mut state: ResMut<ViewerState>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<ViewerCamera>>,
) {
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    let Some((mut transform, mut projection)) = cameras.iter_mut().next() else {
        return;
    };
    let count = scene.snapshot_count();
    let index = playback.index.min(count.saturating_sub(1));
    let next_index = (index + 1).min(count.saturating_sub(1));
    let alpha = playback.alpha() as f64;
    let current = scene.replay.snapshots.get(index);
    let next = scene.replay.snapshots.get(next_index);
    let ads_amount = match (current, next) {
        (Some(a), Some(b)) => {
            let first = a
                .agents
                .get(playback.selected)
                .map_or(0.0, |agent| agent.ads_amount);
            let second = b
                .agents
                .get(playback.selected)
                .map_or(first, |agent| agent.ads_amount);
            lerp_f64(first, second, alpha) as f32
        }
        _ => 0.0,
    }
    .clamp(0.0, 1.0);
    let map_fov = config.map_fov_deg.to_radians();
    let fov = if state.camera == CameraMode::Fps {
        let base = config.fps_fov_deg.to_radians();
        base * (1.0 + (scene.ads_fov_scale as f32 - 1.0) * ads_amount)
    } else {
        map_fov
    };
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = fov;
    }
    let dt = time.delta_secs();
    match state.camera {
        CameraMode::Fps => {
            let (Some(snapshot), Some(next_snapshot)) = (current, next) else {
                return;
            };
            let (Some(agent), Some(next_agent)) = (
                snapshot.agents.get(playback.selected),
                next_snapshot.agents.get(playback.selected),
            ) else {
                return;
            };
            let (Some(pose), Some(next_pose)) = (
                scene.pose_at(index, playback.selected),
                scene.pose_at(next_index, playback.selected),
            ) else {
                return;
            };
            let eye = to_vec3(pose.cam).lerp(to_vec3(next_pose.cam), alpha as f32);
            let yaw = lerp_angle_deg(agent.state.yaw, next_agent.state.yaw, alpha);
            let pitch = lerp_f64(agent.state.pitch, next_agent.state.pitch, alpha);
            let direction = to_vec3(sim_core::geom::forward(yaw, pitch));
            let mut next_transform =
                Transform::from_translation(eye).looking_to(direction, Vec3::Y);
            let roll_a = agent.state.lean_side as f64 * agent.state.lean;
            let roll_b = next_agent.state.lean_side as f64 * next_agent.state.lean;
            let roll = lerp_f64(roll_a, roll_b, alpha) as f32 * state.roll_deg.to_radians();
            next_transform.rotate_local_z(roll);
            *transform = next_transform;
        }
        CameraMode::Top => {
            let pan = 30.0 * dt;
            if keys.pressed(KeyCode::KeyW) {
                state.top.z -= pan;
            }
            if keys.pressed(KeyCode::KeyS) {
                state.top.z += pan;
            }
            if keys.pressed(KeyCode::KeyA) {
                state.top.x -= pan;
            }
            if keys.pressed(KeyCode::KeyD) {
                state.top.x += pan;
            }
            let floor = scene.floor_y as f32;
            let target = Vec3::new(state.top.x, floor, state.top.z);
            *transform = Transform::from_xyz(state.top.x, state.top_height, state.top.z)
                .looking_at(target, Vec3::Z);
        }
        CameraMode::Free => {
            let rotation = Quat::from_euler(EulerRot::YXZ, state.free_yaw, state.free_pitch, 0.0);
            let forward = rotation * Vec3::NEG_Z;
            let right = rotation * Vec3::X;
            let speed = 15.0 * dt;
            let mut position = state.free_pos;
            if keys.pressed(KeyCode::KeyW) {
                position += forward * speed;
            }
            if keys.pressed(KeyCode::KeyS) {
                position -= forward * speed;
            }
            if keys.pressed(KeyCode::KeyD) {
                position += right * speed;
            }
            if keys.pressed(KeyCode::KeyA) {
                position -= right * speed;
            }
            if keys.pressed(KeyCode::KeyE) {
                position.y += speed;
            }
            if keys.pressed(KeyCode::KeyQ) {
                position.y -= speed;
            }
            state.free_pos = position;
            *transform = Transform::from_translation(position).with_rotation(rotation);
        }
    }
}

fn lerp_f64(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn lerp_angle_deg(a: f64, b: f64, t: f64) -> f64 {
    a + ((b - a + 180.0).rem_euclid(360.0) - 180.0) * t
}
