//! Thin viewer effects: drone, heal and magazine. No body state machine.
use crate::render::to_vec3;
use bevy::prelude::*;
use sim_contract::HitPose;
use sim_core::replay::AgentSnapshot;

pub fn draw_drone(gizmos: &mut Gizmos, agent: &AgentSnapshot) {
    if !agent.state.drone_active {
        return;
    }
    let body = Vec3::new(
        agent.state.pos[0] as f32,
        agent.state.pos[1] as f32 + 1.0,
        agent.state.pos[2] as f32,
    );
    let drone = Vec3::new(
        agent.state.drone_pos[0] as f32,
        agent.state.drone_pos[1] as f32,
        agent.state.drone_pos[2] as f32,
    );
    let color = Color::srgba(1.0, 0.78, 0.25, 0.9);
    gizmos.line(body, drone, color.with_alpha(0.35));
    gizmos.sphere(Isometry3d::from_translation(drone), 0.16, color);
    gizmos.sphere(
        Isometry3d::from_translation(drone),
        0.32,
        color.with_alpha(0.18),
    );
}

pub fn draw_heal(gizmos: &mut Gizmos, agent: &AgentSnapshot, pose: &HitPose) {
    if agent.state.heal_left <= 0.0 {
        return;
    }
    let total = agent.state.heal_total.max(1e-6);
    let remaining = (agent.state.heal_left / total).clamp(0.0, 1.0);
    let (bottom, top) = pose.body_bounds();
    let center = to_vec3((bottom + top) * 0.5);
    let color = heal_color(agent.state.heal_kind);
    gizmos.sphere(
        Isometry3d::from_translation(center),
        0.55 + 0.25 * remaining as f32,
        color.with_alpha(0.16),
    );
    gizmos.sphere(
        Isometry3d::from_translation(center + Vec3::Y * 0.9),
        0.12 + 0.1 * remaining as f32,
        color.with_alpha(0.7),
    );
}

fn heal_color(kind: u8) -> Color {
    match kind {
        1 => Color::srgb(0.35, 0.9, 0.45),
        2 => Color::srgb(0.30, 0.75, 0.95),
        3 => Color::srgb(0.95, 0.75, 0.30),
        _ => Color::srgb(0.55, 0.9, 0.55),
    }
}

#[cfg(test)]
mod tests {
    use super::heal_color;

    #[test]
    fn heal_kinds_have_distinct_colors() {
        let colors = [1, 2, 3, 4].map(heal_color);
        for (index, color) in colors.iter().enumerate() {
            for other in colors.iter().skip(index + 1) {
                assert_ne!(color, other);
            }
        }
    }
}
