//! Gizmo rendering of the arena, zones, agents and shot traces.
pub(crate) mod arena;
pub(crate) mod camera;
pub(crate) mod effects;
pub(crate) mod parts;
pub(crate) mod tracers;

use self::arena::{draw_arena, draw_fov_cone, draw_zone};
use self::parts::draw_part_lerp;
use crate::launcher::{Launcher, Mode};
use crate::scene::Scene;
use crate::state::{CameraMode, Playback, ViewMode, ViewerState};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use glam::DVec3;

#[derive(Component)]
pub struct ViewerCamera;

pub fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Transform::from_xyz(0.0, 40.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
        ViewerCamera,
    ));
}

pub fn scene_bounds(scene: &Scene) -> (Vec3, Vec3) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for wall in &scene.walls {
        for axis in 0..3 {
            min[axis] = min[axis].min(wall[axis] as f32);
            max[axis] = max[axis].max(wall[axis + 3] as f32);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        (Vec3::splat(-30.0), Vec3::splat(30.0))
    } else {
        (min, max)
    }
}

pub(crate) fn to_vec3(point: DVec3) -> Vec3 {
    Vec3::new(point.x as f32, point.y as f32, point.z as f32)
}

fn team_color(team: u8) -> Color {
    if team == 0 {
        Color::srgb(0.30, 0.70, 1.0)
    } else {
        Color::srgb(1.0, 0.45, 0.30)
    }
}

pub fn draw(
    mut gizmos: Gizmos,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
) {
    if launcher.mode != Mode::Viewing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    if scene.snapshot_count() == 0 {
        return;
    }
    let index = playback.index.min(scene.snapshot_count() - 1);
    let Some(snapshot) = scene.replay.snapshots.get(index) else {
        return;
    };
    let (min, max) = scene_bounds(&scene);
    draw_arena(&mut gizmos, &scene, min, max);
    if state.show_zone {
        draw_zone(&mut gizmos, &scene, snapshot.time);
    }
    let observation = if state.view == ViewMode::Observation {
        scene.observation_at(playback.selected, snapshot.tick)
    } else {
        None
    };
    if state.camera == CameraMode::Top {
        if let Some(agent) = snapshot.agents.get(playback.selected) {
            if agent.state.alive {
                draw_fov_cone(&mut gizmos, &scene, agent);
            }
        }
    }
    let hitbox_body = Color::srgb(0.2, 0.9, 1.0);
    let next_index = (index + 1).min(scene.snapshot_count() - 1);
    let alpha = playback.alpha() as f64;
    for (agent_index, agent) in snapshot.agents.iter().enumerate() {
        if !agent.state.alive {
            continue;
        }
        if let Some(observation) = observation {
            if agent_index != playback.selected && !scene.observes(observation, agent.state.pos) {
                continue;
            }
        }
        let self_fps = state.camera == CameraMode::Fps && agent_index == playback.selected;
        if self_fps && !state.show_hitboxes {
            continue;
        }
        let Some(pose) = scene.pose_at(index, agent_index) else {
            continue;
        };
        let next_pose = scene
            .pose_at(next_index, agent_index)
            .unwrap_or_else(|| pose.clone());
        if state.show_hitboxes {
            for (a, b) in pose.parts.iter().zip(next_pose.parts.iter()) {
                draw_part_lerp(&mut gizmos, &a.shape, &b.shape, alpha, hitbox_body);
            }
            continue;
        }
        let color = if agent_index == playback.selected {
            Color::srgb(1.0, 0.86, 0.2)
        } else {
            team_color(agent.state.team)
        };
        for (a, b) in pose.parts.iter().zip(next_pose.parts.iter()) {
            draw_part_lerp(&mut gizmos, &a.shape, &b.shape, alpha, color);
        }
        crate::effects::draw_drone(&mut gizmos, agent);
        crate::effects::draw_heal(&mut gizmos, agent, &pose);
    }
}
