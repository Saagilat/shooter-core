//! Shot tracers: short-lived muzzle-to-impact beams with moving heads.
use crate::launcher::{Launcher, Mode};
use crate::render::to_vec3;
use crate::scene::{Scene, ShotTrace};
use crate::state::{Playback, ViewMode, ViewerState};
use bevy::prelude::*;
use sim_core::geom::ShotKind;

const TRACER_LIFETIME_S: f32 = 0.18;
const TRACER_TRAVEL_S: f32 = 0.05;
const MUZZLE_FLASH_S: f32 = 0.06;
const IMPACT_FLASH_S: f32 = 0.12;
const TRACER_HEAD_M: f32 = 3.0;
const TRACER_LINE_WIDTH: f32 = 3.0;

/// Tracers get their own gizmo group so they stay readable over debug lines.
#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct TracerGizmos;

pub fn setup(mut config_store: ResMut<GizmoConfigStore>) {
    let (config, _) = config_store.config_mut::<TracerGizmos>();
    config.line_width = TRACER_LINE_WIDTH;
    config.depth_bias = -0.01;
}

/// Keep the custom group disabled while the `R` toggle is off, so stale
/// gizmo meshes cannot remain visible after the group stops drawing.
pub fn visibility(
    scene: Option<Res<Scene>>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
    mut config_store: ResMut<GizmoConfigStore>,
) {
    let (config, _) = config_store.config_mut::<TracerGizmos>();
    let has_scene = scene
        .as_ref()
        .is_some_and(|scene| scene.snapshot_count() > 0);
    config.enabled = state.show_traces && has_scene && launcher.mode == Mode::Viewing;
}

pub fn draw(
    mut gizmos: Gizmos<TracerGizmos>,
    scene: Option<Res<Scene>>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    launcher: Res<Launcher>,
) {
    if launcher.mode != Mode::Viewing || !state.show_traces {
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
    let agent = if state.view != ViewMode::World {
        Some(playback.selected)
    } else {
        None
    };
    let tick = snapshot.tick as f32 + playback.alpha();
    draw_at(&mut gizmos, &scene, tick, agent);
}

fn draw_at(gizmos: &mut Gizmos<TracerGizmos>, scene: &Scene, tick: f32, agent: Option<usize>) {
    let hz = scene.replay.meta.tick_hz.max(1.0) as f32;
    for trace in &scene.traces {
        let age_ticks = tick - trace.tick as f32;
        if age_ticks < 0.0 {
            continue;
        }
        let age_s = age_ticks / hz;
        if age_s > TRACER_LIFETIME_S {
            continue;
        }
        if agent.is_some_and(|selected| trace.agent != selected) {
            continue;
        }
        draw_trace(gizmos, trace, age_s);
    }
}

fn draw_trace(gizmos: &mut Gizmos<TracerGizmos>, trace: &ShotTrace, age_s: f32) {
    let from = to_vec3(trace.from);
    let to = to_vec3(trace.to);
    let base = trace_color(trace.kind);
    let fade = tracer_fade(age_s);

    // Keep the full path faintly visible on pause, then fade it quickly.
    gizmos.line_gradient(
        from,
        to,
        base.with_alpha(0.85 * fade),
        base.with_alpha(0.15 * fade),
    );

    let length = from.distance(to);
    if length > 1e-3 {
        let progress = (age_s / TRACER_TRAVEL_S).clamp(0.0, 1.0);
        let head = from.lerp(to, progress);
        let tail = from.lerp(to, (progress - TRACER_HEAD_M / length).max(0.0));
        if tail.distance_squared(head) > 1e-6 {
            gizmos.line(tail, head, Color::srgb(1.0, 0.94, 0.72).with_alpha(fade));
        }
    }

    if age_s < MUZZLE_FLASH_S {
        let alpha = 1.0 - age_s / MUZZLE_FLASH_S;
        gizmos.sphere(
            Isometry3d::from_translation(from),
            0.11,
            base.with_alpha(0.9 * alpha),
        );
    }
    if age_s < IMPACT_FLASH_S {
        let alpha = 1.0 - age_s / IMPACT_FLASH_S;
        gizmos.sphere(
            Isometry3d::from_translation(to),
            0.08,
            base.with_alpha(0.9 * alpha),
        );
    }
}

pub(crate) fn tracer_fade(age_s: f32) -> f32 {
    if age_s < 0.0 {
        return 0.0;
    }
    (1.0 - age_s / TRACER_LIFETIME_S).clamp(0.0, 1.0)
}

fn trace_color(kind: ShotKind) -> Color {
    match kind {
        ShotKind::Hit => Color::srgb(1.0, 0.70, 0.20),
        ShotKind::Wall => Color::srgb(0.82, 0.86, 0.95),
        ShotKind::Miss => Color::srgb(0.35, 0.85, 0.45),
    }
}

#[cfg(test)]
mod tests {
    use super::tracer_fade;

    #[test]
    fn tracer_fade_has_hard_bounds() {
        assert_eq!(tracer_fade(-1.0), 0.0);
        assert_eq!(tracer_fade(0.0), 1.0);
        assert_eq!(tracer_fade(1.0), 0.0);
        assert!(tracer_fade(0.11) > 0.0);
    }
}
