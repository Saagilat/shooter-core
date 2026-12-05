//! Character specs, team slots and agent construction.
use super::{agent_salt, Agent};
use crate::config::{
    ArenaConfig, BodyContract, BodyPlan, ConfigError, DroneConfig, Heals, Map3d, RulesConfig,
    WeaponConfig,
};
use crate::world::geom::vec3;
use glam::DVec3;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use sim_contract::{HitBodySpec, MotionInput, MotionProvider};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub struct CharacterSpec {
    pub hit_parts: HitBodySpec,
    pub body: BodyPlan,
    pub body_contract: BodyContract,
    pub body_file: PathBuf,
    pub manifest: PathBuf,
    pub package_dir: PathBuf,
    pub provider: Box<dyn MotionProvider>,
    pub provider_id: String,
    pub provider_version: u32,
}

pub(super) fn assign_team_slots(map: &Map3d, path: &Path) -> Result<Vec<u32>, ConfigError> {
    let mut next = [0u32; 2];
    let mut used = [BTreeSet::new(), BTreeSet::new()];
    let mut slots = Vec::with_capacity(map.spawns.len());
    for spawn in &map.spawns {
        let team = spawn.team as usize;
        if team > 1 {
            return Err(ConfigError::Invalid {
                path: path.to_path_buf(),
                reason: format!("spawn team must be 0 or 1, got {}", spawn.team),
            });
        }
        let slot = match spawn.slot {
            Some(slot) => slot,
            None => {
                while used[team].contains(&next[team]) {
                    next[team] = next[team].saturating_add(1);
                }
                let slot = next[team];
                next[team] = next[team].saturating_add(1);
                slot
            }
        };
        if !used[team].insert(slot) {
            return Err(ConfigError::Invalid {
                path: path.to_path_buf(),
                reason: format!("duplicate spawn slot {slot} for team {}", spawn.team),
            });
        }
        slots.push(slot);
    }
    for (team, slots) in used.iter().enumerate() {
        for (expected, slot) in slots.iter().enumerate() {
            if *slot != expected as u32 {
                return Err(ConfigError::Invalid {
                    path: path.to_path_buf(),
                    reason: format!(
                        "team {team} spawn slots must be contiguous 0..{}, got {slot}",
                        slots.len().saturating_sub(1)
                    ),
                });
            }
        }
    }
    Ok(slots)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_agents(
    map: &Map3d,
    config: &ArenaConfig,
    rules: &RulesConfig,
    weapon: &WeaponConfig,
    heals: &Heals,
    drone: &DroneConfig,
    slot_assignments: &[u32],
    characters: &BTreeMap<String, CharacterSpec>,
) -> Vec<Agent> {
    map.spawns
        .iter()
        .enumerate()
        .map(|(index, spawn)| {
            let character = spawn
                .character
                .clone()
                .unwrap_or_else(|| config.character.clone());
            let spec = characters
                .get(&character)
                .expect("spawn character was validated");
            Agent {
                team: spawn.team,
                character: character.clone(),
                team_slot: slot_assignments[index],
                pos: vec3(spawn.pos),
                vel: DVec3::ZERO,
                yaw: spawn.yaw,
                motion: spec.provider.initial(&MotionInput::at_spawn(
                    vec3(spawn.pos),
                    spawn.yaw,
                    0.0,
                    0.0,
                    config.weapon.clone(),
                )),
                pitch: spawn.pitch,
                weapon_yaw: spawn.yaw,
                weapon_pitch: spawn.pitch,
                sway_slow_yaw: 0.0,
                sway_slow_pitch: 0.0,
                sway_fast_yaw: 0.0,
                sway_fast_pitch: 0.0,
                recoil_yaw: 0.0,
                recoil_pitch: 0.0,
                recoil_index: 0,
                recoil_delay_left: 0.0,
                since_shot: 0.0,
                hp: rules.hp,
                shield: rules.shield,
                shield_regen_delay: 0.0,
                alive: true,
                ammo: weapon.mag,
                cooldown: 0.0,
                reload_left: 0.0,
                recoil_mrad: 0.0,
                last_seq: 0,
                rng: ChaCha8Rng::seed_from_u64(config.seed ^ agent_salt(index)),
                burst: 0.0,
                burst_left: 0.0,
                heals_instant: heals.instant.count,
                heals_stream: heals.stream.count,
                heals_burst: heals.burst.count,
                stream_pool: heals.stream.pool_hp,
                heal_kind: 0,
                hands: crate::hands::HandsAction::Idle,
                heal_left: 0.0,
                heal_total: 0.0,
                burst_heal_left: 0.0,
                burst_heal_rate: 0.0,
                lean_dir: 0,
                lean_side: 0,
                lean_amount: 0.0,
                drone_pool: drone.base_cap_s,
                drone_cast_left: 0.0,
                drone_active: false,
                drone_pos: vec3(spawn.pos),
                drone_side: 1,
                drone_idle: 0.0,
                sprinting: false,
                ads: false,
                ads_amount: 0.0,
                crouch: false,
                crouch_amount: 0.0,
                sneak: false,
            }
        })
        .collect()
}
