//! Weapon aim: camera follow, sway, recoil pattern and the resulting shot direction.
use crate::config::{RulesConfig, SightConfig, WeaponConfig};
use crate::game::Agent;
use rand::RngExt;
use rand_chacha::ChaCha8Rng;
use std::f64::consts::PI;

const MIRAD_TO_DEG: f64 = 0.001 * 180.0 / PI;
const RAD_TO_MRAD: f64 = PI / 180.0 * 1000.0;

/// Advance the weapon aim for one tick. Call after movement so sway sees speed.
pub fn advance(
    agent: &mut Agent,
    weapon: &WeaponConfig,
    sight: &SightConfig,
    rules: &RulesConfig,
    speed_mps: f64,
    dt: f64,
) {
    let follow_hz = lerp(
        rules.weapon_follow_hip_hz,
        rules.weapon_follow_ads_hz,
        agent.ads_amount,
    )
    .max(0.01);
    let alpha = 1.0 - (-follow_hz * dt).exp();
    let delta_yaw = shortest_delta(agent.weapon_yaw, agent.yaw);
    agent.weapon_yaw = (agent.weapon_yaw + delta_yaw * alpha).rem_euclid(360.0);
    agent.weapon_pitch += (agent.pitch - agent.weapon_pitch) * alpha;

    let ads_sway = rules.sway_ads_multiplier * sight.sway_multiplier;
    let ads_multiplier = 1.0 + (ads_sway - 1.0) * agent.ads_amount;
    let penalty = lerp(
        rules.hip_move_penalty_mrad_per_mps,
        rules.ads_move_penalty_mrad_per_mps,
        agent.ads_amount,
    );
    let movement = penalty * (speed_mps / rules.speed_penalty_ref_m.max(1e-6));
    let crouch_scale =
        1.0 - (1.0 - rules.crouch_sway_multiplier) * agent.crouch_amount.clamp(0.0, 1.0);
    let slow_sigma =
        (rules.sway_slow_mrad + movement) * weapon.sway_scale * ads_multiplier * crouch_scale;
    let fast_sigma = rules.sway_fast_mrad * weapon.sway_scale * ads_multiplier * crouch_scale;
    agent.sway_slow_yaw = ou(
        agent.sway_slow_yaw,
        rules.sway_slow_tau_s,
        slow_sigma,
        dt,
        &mut agent.rng,
    );
    agent.sway_slow_pitch = ou(
        agent.sway_slow_pitch,
        rules.sway_slow_tau_s,
        slow_sigma,
        dt,
        &mut agent.rng,
    );
    agent.sway_fast_yaw = ou(
        agent.sway_fast_yaw,
        rules.sway_fast_tau_s,
        fast_sigma,
        dt,
        &mut agent.rng,
    );
    agent.sway_fast_pitch = ou(
        agent.sway_fast_pitch,
        rules.sway_fast_tau_s,
        fast_sigma,
        dt,
        &mut agent.rng,
    );

    agent.since_shot += dt;
    if agent.since_shot > rules.recoil_reset_s.max(0.0) {
        agent.recoil_index = 0;
    }
    if agent.recoil_delay_left > 0.0 {
        agent.recoil_delay_left = (agent.recoil_delay_left - dt).max(0.0);
    } else {
        let step = weapon.recoil_recovery_mrad_per_s.max(0.0) * dt * MIRAD_TO_DEG;
        agent.recoil_yaw = toward_zero(agent.recoil_yaw, step);
        agent.recoil_pitch = toward_zero(agent.recoil_pitch, step);
    }
    agent.recoil_mrad = agent.recoil_pitch.abs() * RAD_TO_MRAD;
}

/// Add the next recoil step. Call after the shot direction is taken.
pub fn add_recoil(agent: &mut Agent, weapon: &WeaponConfig, sight: &SightConfig) {
    let Some(point) = weapon
        .recoil_pattern
        .get(agent.recoil_index)
        .or_else(|| weapon.recoil_pattern.last())
    else {
        return;
    };
    let ads_recoil = weapon.ads_recoil_multiplier * sight.recoil_multiplier;
    let multiplier = 1.0 + (ads_recoil - 1.0) * agent.ads_amount;
    agent.recoil_yaw += point[0] * multiplier * MIRAD_TO_DEG;
    agent.recoil_pitch += point[1] * multiplier * MIRAD_TO_DEG;
    if agent.recoil_index + 1 < weapon.recoil_pattern.len() {
        agent.recoil_index += 1;
    }
    agent.recoil_delay_left = weapon.recoil_recovery_delay_s;
    agent.since_shot = 0.0;
    agent.recoil_mrad = agent.recoil_pitch.abs() * RAD_TO_MRAD;
}

/// Total weapon direction: follow base plus sway and recoil.
pub fn direction(agent: &Agent) -> (f64, f64) {
    let yaw = (agent.weapon_yaw + agent.sway_slow_yaw + agent.sway_fast_yaw + agent.recoil_yaw)
        .rem_euclid(360.0);
    let pitch =
        (agent.weapon_pitch + agent.sway_slow_pitch + agent.sway_fast_pitch + agent.recoil_pitch)
            .clamp(-89.0, 89.0);
    (yaw, pitch)
}

/// Weapon direction minus camera direction in degrees `[yaw, pitch]`.
pub fn weapon_offset(agent: &Agent) -> (f64, f64) {
    let (yaw, pitch) = direction(agent);
    let yaw = (yaw - agent.yaw + 180.0).rem_euclid(360.0) - 180.0;
    (yaw, pitch - agent.pitch)
}

/// Sway-only offset, excluding follow and recoil.
pub fn sway_offset(agent: &Agent) -> (f64, f64) {
    (
        agent.sway_slow_yaw + agent.sway_fast_yaw,
        agent.sway_slow_pitch + agent.sway_fast_pitch,
    )
}

fn ou(value: f64, tau: f64, sigma_mrad: f64, dt: f64, rng: &mut ChaCha8Rng) -> f64 {
    let tau = tau.max(1e-3);
    let decay = (-dt / tau).exp();
    let sigma = sigma_mrad * MIRAD_TO_DEG;
    value * decay + sigma * (1.0 - decay * decay).sqrt() * gaussian(rng)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn toward_zero(value: f64, step: f64) -> f64 {
    if value > 0.0 {
        (value - step).max(0.0)
    } else {
        (value + step).min(0.0)
    }
}

fn shortest_delta(from: f64, to: f64) -> f64 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

fn gaussian(rng: &mut ChaCha8Rng) -> f64 {
    let first: f64 = rng.random::<f64>().max(1e-12);
    let second: f64 = rng.random::<f64>();
    (-2.0 * first.ln()).sqrt() * (std::f64::consts::TAU * second).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{read_json, WeaponTable};
    use crate::game::Match;
    use std::path::Path;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf()
    }

    fn setup() -> (Match, WeaponConfig, SightConfig, RulesConfig) {
        let game =
            crate::test_support::load_match(&root(), "content/scenarios/basic3v3.json").unwrap();
        let weapons: WeaponTable =
            read_json(&root().join("server/core/configs/weapons.json")).unwrap();
        let sights: crate::config::SightTable =
            read_json(&root().join("server/core/configs/sights.json")).unwrap();
        let rules = read_json(&root().join("server/core/configs/rules.json")).unwrap();
        (game, weapons["ar"].clone(), sights["1x"], rules)
    }

    #[test]
    fn follow_lags_hip_and_locks_faster_in_ads() {
        let (mut game, weapon, sight, rules) = setup();
        game.agents[0].yaw = 90.0;
        advance(
            &mut game.agents[0],
            &weapon,
            &sight,
            &rules,
            0.0,
            1.0 / 128.0,
        );
        let hip_offset = shortest_delta(game.agents[0].weapon_yaw, 90.0).abs();
        assert!(hip_offset > 1.0);

        let (mut game, weapon, sight, rules) = setup();
        game.agents[0].yaw = 90.0;
        game.agents[0].ads_amount = 1.0;
        advance(
            &mut game.agents[0],
            &weapon,
            &sight,
            &rules,
            0.0,
            1.0 / 128.0,
        );
        let ads_offset = shortest_delta(game.agents[0].weapon_yaw, 90.0).abs();
        assert!(ads_offset < hip_offset);
    }

    #[test]
    fn recoil_uses_a_fixed_pattern_and_recovers() {
        let (mut game, weapon, sight, rules) = setup();
        let agent = &mut game.agents[0];
        add_recoil(agent, &weapon, &sight);
        let first = (agent.recoil_yaw, agent.recoil_pitch);
        assert!(first.1 > 0.0);
        add_recoil(agent, &weapon, &sight);
        assert!(agent.recoil_pitch > first.1);
        for _ in 0..600 {
            advance(agent, &weapon, &sight, &rules, 0.0, 1.0 / 128.0);
        }
        assert!(agent.recoil_pitch < 0.001);
    }

    #[test]
    fn sway_is_deterministic_for_the_same_seed() {
        let (mut left, weapon, sight, rules) = setup();
        let (mut right, _, _, _) = setup();
        for _ in 0..240 {
            advance(
                &mut left.agents[0],
                &weapon,
                &sight,
                &rules,
                4.0,
                1.0 / 128.0,
            );
            advance(
                &mut right.agents[0],
                &weapon,
                &sight,
                &rules,
                4.0,
                1.0 / 128.0,
            );
        }
        assert!(left.agents[0].sway_fast_yaw == right.agents[0].sway_fast_yaw);
        assert!(left.agents[0].sway_slow_pitch == right.agents[0].sway_slow_pitch);
    }
}
