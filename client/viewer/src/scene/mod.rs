//! Replay scene loading for the Bevy viewer: config, walls, poses and traces.
pub(crate) mod generate;
pub(crate) mod lists;
pub(crate) mod session;
mod traces;
mod zone;

pub use zone::{zone_radius, ZoneInfo};

use glam::DVec3;
use sim_contract::{HitPose, MotionProvider};
use sim_core::config::{
    config_fingerprint, package_files, read_json, resolve, ArenaConfig, CharacterCatalog,
    CharacterManifest, DroneConfig, Heals, Map3d, RulesConfig, WeaponTable, WorldConfig,
};
use sim_core::geom::{build_walls, ShotKind};
use sim_core::protocol::{EventKind, Observation};
use sim_core::replay::Replay;
use std::collections::BTreeMap;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use traces::shot_traces;
use zone::zone_info;

#[derive(Debug, Clone, Copy)]
pub struct ShotTrace {
    pub tick: u64,
    pub agent: usize,
    pub from: DVec3,
    pub to: DVec3,
    pub kind: ShotKind,
}

pub struct Scene {
    pub replay: Replay,
    pub walls: Vec<[f64; 6]>,
    pub floor_y: f64,
    pub zone: ZoneInfo,
    pub ads_fov_scale: f64,
    pub fov_deg: f64,
    pub max_distance_m: f64,
    pub max_hp: f64,
    pub max_shield: f64,
    pub burst_cap: f64,
    pub mag: u32,
    pub reload_s: f64,
    pub heal_pool_hp: f64,
    pub drone_base_cap_s: f64,
    pub drone_sprint_cap_s: f64,
    providers: BTreeMap<String, Box<dyn MotionProvider>>,
    pub traces: Vec<ShotTrace>,
}

impl Scene {
    pub fn load(root: &Path, path: &Path) -> Result<Self, String> {
        let replay = Replay::load(path).map_err(|error| error.to_string())?;
        replay.check_version().map_err(|error| error.to_string())?;
        Self::from_replay(replay, root)
    }

    pub fn from_replay(replay: Replay, root: &Path) -> Result<Self, String> {
        let arena: ArenaConfig = read_json(&resolve(root, &replay.meta.config_path))
            .map_err(|error| format!("cannot read match config: {error}"))?;
        let world: WorldConfig = read_json(&resolve(root, &arena.world))
            .map_err(|error| format!("cannot read world config: {error}"))?;
        let catalog: CharacterCatalog = read_json(&resolve(root, &world.characters))
            .map_err(|error| format!("cannot read characters: {error}"))?;
        let mut fingerprint: Vec<(String, std::path::PathBuf)> = vec![
            ("match".to_string(), resolve(root, &replay.meta.config_path)),
            ("world".to_string(), resolve(root, &arena.world)),
            ("map".to_string(), resolve(root, &arena.map)),
            ("characters".to_string(), resolve(root, &world.characters)),
            ("rules".to_string(), resolve(root, &world.rules)),
            ("weapons".to_string(), resolve(root, &world.weapons)),
            ("sights".to_string(), resolve(root, &world.sights)),
            ("movement".to_string(), resolve(root, &world.movement)),
            ("heals".to_string(), resolve(root, &world.heals)),
            ("drone".to_string(), resolve(root, &world.drone)),
            ("sound".to_string(), resolve(root, &world.sound)),
        ];
        for (id, manifest_rel) in &catalog {
            let manifest_path = resolve(root, manifest_rel);
            let manifest: CharacterManifest = read_json(&manifest_path)
                .map_err(|error| format!("cannot read character manifest: {error}"))?;
            fingerprint.push(("body".to_string(), resolve(root, &manifest.body)));
            fingerprint.push((format!("{id}:manifest"), manifest_path));
            let package_dir = resolve(root, &manifest.motion.package);
            for (label, path) in package_files(&package_dir)
                .map_err(|error| format!("cannot hash character package: {error}"))?
            {
                fingerprint.push((format!("{id}:{label}"), path));
            }
        }
        let hash = config_fingerprint(&fingerprint)
            .map_err(|error| format!("cannot hash config: {error}"))?;
        if hash != replay.meta.config_hash {
            return Err(format!(
                "viewer config hash {hash} != replay hash {}",
                replay.meta.config_hash
            ));
        }
        let map: Map3d = read_json(&resolve(root, &arena.map))
            .map_err(|error| format!("cannot read map: {error}"))?;
        let rules: RulesConfig = read_json(&resolve(root, &world.rules))
            .map_err(|error| format!("cannot read rules: {error}"))?;
        let weapons: WeaponTable = read_json(&resolve(root, &world.weapons))
            .map_err(|error| format!("cannot read weapons: {error}"))?;
        let sights: sim_core::config::SightTable = read_json(&resolve(root, &world.sights))
            .map_err(|error| format!("cannot read sights: {error}"))?;
        let weapon = weapons.get(&arena.weapon);
        let ads_fov_scale = sights
            .get(&arena.sight)
            .map(|sight| sight.fov_scale)
            .unwrap_or(1.0);
        let mag = weapon.map(|weapon| weapon.mag).unwrap_or(0);
        let reload_s = weapon.map(|weapon| weapon.reload_s).unwrap_or(0.0);
        let heals: Heals = read_json(&resolve(root, &world.heals))
            .map_err(|error| format!("cannot read heals: {error}"))?;
        let drone: DroneConfig = read_json(&resolve(root, &world.drone))
            .map_err(|error| format!("cannot read drone: {error}"))?;
        let _sound: serde_json::Value = read_json(&resolve(root, &world.sound))
            .map_err(|error| format!("cannot read sound: {error}"))?;

        let walls: Vec<[f64; 6]> = map
            .walls
            .iter()
            .map(|wall| {
                [
                    wall.min[0],
                    wall.min[1],
                    wall.min[2],
                    wall.max[0],
                    wall.max[1],
                    wall.max[2],
                ]
            })
            .collect();
        let collision_walls = build_walls(&map);
        let providers = sim_bootstrap::provider_for(root, &replay.meta.config_path)
            .map_err(|error| error.to_string())?;
        let traces = shot_traces(&replay, &providers, &collision_walls, arena.max_distance_m);
        let zone = zone_info(&arena);
        Ok(Self {
            replay,
            walls,
            floor_y: map.floor_y,
            zone,
            ads_fov_scale,
            fov_deg: rules.fov_deg,
            max_distance_m: arena.max_distance_m,
            max_hp: rules.hp,
            max_shield: rules.shield,
            burst_cap: heals.burst.shield,
            mag,
            reload_s,
            heal_pool_hp: heals.stream.pool_hp,
            drone_base_cap_s: drone.base_cap_s,
            drone_sprint_cap_s: drone.sprint_cap_s,
            providers,
            traces,
        })
    }

    /// Evaluate the shared runtime for one snapshot and agent on demand.
    pub fn pose_at(&self, tick_index: usize, agent: usize) -> Option<HitPose> {
        let snapshot = self.replay.snapshots.get(tick_index)?;
        let agent = snapshot.agents.get(agent)?;
        let provider = self.providers.get(&agent.character)?;
        Some(provider.pose(&agent.motion))
    }

    pub fn agent_count(&self) -> usize {
        self.replay
            .snapshots
            .first()
            .map(|snapshot| snapshot.agents.len())
            .unwrap_or(0)
    }

    pub fn snapshot_count(&self) -> usize {
        self.replay.snapshots.len()
    }

    /// Latest audit observation for an agent at or before `tick`.
    pub fn observation_at(&self, agent: usize, tick: u64) -> Option<&Observation> {
        self.replay
            .observations
            .iter()
            .rev()
            .find(|frame| frame.agent == agent && frame.tick <= tick)
            .map(|frame| &frame.observation)
    }

    /// Old viewer visibility rule: an enemy is observed when its position
    /// matches one of the enemy views within 1.5 m.
    pub fn observes(&self, observation: &Observation, position: [f64; 3]) -> bool {
        observation.enemies.iter().any(|enemy| {
            let dx = enemy.pos[0] - position[0];
            let dy = enemy.pos[1] - position[1];
            let dz = enemy.pos[2] - position[2];
            dx * dx + dy * dy + dz * dz <= 1.5 * 1.5
        })
    }

    /// Unique ticks with shot/hit/death events, for timeline navigation.
    pub fn event_ticks(&self) -> Vec<u64> {
        let mut ticks = std::collections::BTreeSet::new();
        for event in &self.replay.events {
            if matches!(
                event.kind,
                EventKind::Shot { .. }
                    | EventKind::ShotBlocked { .. }
                    | EventKind::Hit { .. }
                    | EventKind::Death { .. }
            ) {
                ticks.insert(event.tick);
            }
        }
        ticks.into_iter().collect()
    }
}

#[cfg(test)]
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("sim-viewer is inside the workspace")
        .to_path_buf()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
