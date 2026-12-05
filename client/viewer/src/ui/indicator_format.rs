//! Formatting helpers shared by the resource indicator cards.
use crate::scene::Scene;
use bevy::prelude::Color;
use sim_core::replay::AgentSnapshot;

pub(crate) fn status_text(scene: &Scene, agent: &AgentSnapshot) -> String {
    let reload = if agent.state.reload_left > 0.0 {
        format!("{:.1}", agent.state.reload_left)
    } else {
        "-".to_string()
    };
    let drone_cap = if agent.state.sprinting {
        scene.drone_sprint_cap_s
    } else {
        scene.drone_base_cap_s
    };
    format!(
        "A {}/{} R {} H{} P{} B{}\nPOOL {:.0}/{:.0} DRONE {:.1}/{:.0}\nADS {:.1} CR {:.1} SNK {} SPR {} ACT {} L{:.1}{}",
        agent.state.ammo,
        scene.mag,
        reload,
        agent.state.heals_instant,
        agent.state.heals_stream,
        agent.state.heals_burst,
        agent.state.stream_pool,
        scene.heal_pool_hp,
        agent.state.drone_pool,
        drone_cap,
        agent.ads_amount,
        agent.state.crouch_amount,
        on_off(agent.state.sneak),
        on_off(agent.state.sprinting),
        on_off(agent.state.drone_active),
        agent.state.lean,
        side_name(agent.state.lean_side),
    )
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "-"
    }
}

pub(crate) fn ratio(value: f64, max: f64) -> f32 {
    if max <= 0.0 {
        0.0
    } else {
        ((value / max).clamp(0.0, 1.0) * 100.0) as f32
    }
}

pub(crate) fn side_name(side: i8) -> &'static str {
    match side {
        -1 => "L",
        1 => "R",
        _ => "-",
    }
}

pub(crate) fn team_color(team: u8) -> Color {
    if team == 0 {
        Color::srgba(0.30, 0.70, 1.0, 0.9)
    } else {
        Color::srgba(1.0, 0.45, 0.30, 0.9)
    }
}
