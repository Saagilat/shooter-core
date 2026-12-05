//! Content/catalog loading, map and character validation.
use super::{
    spawn::{assign_team_slots, build_agents},
    zone, CharacterSpec, Match,
};
use crate::config::{
    config_fingerprint, package_files, read_json, resolve, validate_body, validate_hit_body_spec,
    validate_map, validate_movement, validate_sight, validate_weapon, ArenaConfig, BodyContract,
    CharacterCatalog, CharacterManifest, ConfigError, DroneConfig, Heals, Map3d, MovementConfig,
    RulesConfig, SightTable, SoundConfig, WeaponTable, WorldConfig,
};
use crate::world::geom::{build_walls, vec3};
use crate::world::motion_world::MatchWorld;
use sim_contract::MotionProvider;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

impl Match {
    pub fn load(
        root: &Path,
        relative: &str,
        mut providers: BTreeMap<String, Box<dyn MotionProvider>>,
    ) -> Result<Self, ConfigError> {
        let config: ArenaConfig = read_json(&resolve(root, relative))?;
        let world: WorldConfig = read_json(&resolve(root, &config.world))?;
        let map_path = resolve(root, &config.map);
        let map: Map3d = read_json(&map_path)?;
        validate_map(&map, &map_path)?;
        if map.spawns.is_empty() {
            return Err(ConfigError::Invalid {
                path: map_path,
                reason: "map has no spawns".to_string(),
            });
        }
        let map_bounds = map.walls.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |bounds, wall| {
                [
                    bounds[0].min(wall.min[0]),
                    bounds[1].min(wall.min[2]),
                    bounds[2].max(wall.max[0]),
                    bounds[3].max(wall.max[2]),
                ]
            },
        );
        let character_files: CharacterCatalog = read_json(&resolve(root, &world.characters))?;
        let mut characters = std::collections::BTreeMap::new();
        for (id, manifest_rel) in &character_files {
            let manifest_path = resolve(root, manifest_rel);
            let manifest: CharacterManifest = read_json(&manifest_path)?;
            let body_file = resolve(root, &manifest.body);
            let body_contract: BodyContract = read_json(&body_file)?;
            validate_body(&body_contract, &body_file)?;
            let provider = providers.remove(id).ok_or_else(|| ConfigError::Invalid {
                path: manifest_path.clone(),
                reason: format!("no motion provider for {id}"),
            })?;
            let spec = provider.hit_body_spec();
            validate_hit_body_spec(&spec, &manifest_path)?;
            let package_dir = resolve(root, &manifest.motion.package);
            characters.insert(
                id.clone(),
                CharacterSpec {
                    body: body_contract.body_plan(),
                    hit_parts: spec,
                    body_contract,
                    body_file,
                    manifest: manifest_path,
                    package_dir,
                    provider,
                    provider_id: manifest.motion.identity.id.clone(),
                    provider_version: manifest.motion.identity.version,
                },
            );
        }
        if characters.is_empty() {
            return Err(ConfigError::Invalid {
                path: resolve(root, &world.characters),
                reason: "character catalog is empty".to_string(),
            });
        }
        let rules: RulesConfig = read_json(&resolve(root, &world.rules))?;
        if !config.tick_hz.is_finite() || !(10.0..=240.0).contains(&config.tick_hz) {
            return Err(ConfigError::Invalid {
                path: resolve(root, relative),
                reason: format!("tick_hz {} must be finite and in 10..=240", config.tick_hz),
            });
        }
        if !config.round_time_s.is_finite()
            || config.round_time_s <= 0.0
            || config.round_time_s > rules.round_time_cap_s
        {
            return Err(ConfigError::Invalid {
                path: resolve(root, &world.rules),
                reason: format!(
                    "round_time_s {} must be > 0 and <= {}",
                    config.round_time_s, rules.round_time_cap_s
                ),
            });
        }
        let weapons_path = resolve(root, &world.weapons);
        let weapons: WeaponTable = read_json(&weapons_path)?;
        for (name, weapon) in &weapons {
            validate_weapon(name, weapon, &weapons_path)?;
        }
        let weapon = weapons
            .get(&config.weapon)
            .cloned()
            .ok_or_else(|| ConfigError::Invalid {
                path: weapons_path,
                reason: format!("unknown weapon: {}", config.weapon),
            })?;
        let sights_path = resolve(root, &world.sights);
        let sights: SightTable = read_json(&sights_path)?;
        for (name, sight) in &sights {
            validate_sight(name, sight, &sights_path)?;
        }
        if !weapon.sights.iter().any(|name| name == &config.sight) {
            return Err(ConfigError::Invalid {
                path: sights_path,
                reason: format!(
                    "weapon {} does not support sight {}",
                    config.weapon, config.sight
                ),
            });
        }
        let sight = sights
            .get(&config.sight)
            .cloned()
            .ok_or_else(|| ConfigError::Invalid {
                path: resolve(root, &world.sights),
                reason: format!("unknown sight: {}", config.sight),
            })?;
        let movement: MovementConfig = read_json(&resolve(root, &world.movement))?;
        validate_movement(&movement, &resolve(root, &world.movement))?;
        let heals: Heals = read_json(&resolve(root, &world.heals))?;
        let drone: DroneConfig = read_json(&resolve(root, &world.drone))?;
        let sound: SoundConfig = read_json(&resolve(root, &world.sound))?;
        let zone = zone::ZoneState::new(
            &resolve(root, relative),
            config.victory,
            config.charge,
            config.shrink.clone(),
        )?;
        let mut fingerprint: Vec<(String, PathBuf)> = vec![
            ("match".to_string(), resolve(root, relative)),
            ("world".to_string(), resolve(root, &config.world)),
            ("map".to_string(), resolve(root, &config.map)),
            ("characters".to_string(), resolve(root, &world.characters)),
            ("rules".to_string(), resolve(root, &world.rules)),
            ("weapons".to_string(), resolve(root, &world.weapons)),
            ("sights".to_string(), resolve(root, &world.sights)),
            ("movement".to_string(), resolve(root, &world.movement)),
            ("heals".to_string(), resolve(root, &world.heals)),
            ("drone".to_string(), resolve(root, &world.drone)),
            ("sound".to_string(), resolve(root, &world.sound)),
        ];
        for (id, spec) in characters.iter() {
            fingerprint.push(("body".to_string(), spec.body_file.clone()));
            fingerprint.push((format!("{id}:manifest"), spec.manifest.clone()));
            for (label, path) in package_files(&spec.package_dir)? {
                fingerprint.push((format!("{id}:{label}"), path));
            }
        }
        let config_hash = config_fingerprint(&fingerprint)?;
        for spawn in &map.spawns {
            let character = spawn
                .character
                .as_deref()
                .unwrap_or(config.character.as_str());
            if !characters.contains_key(character) {
                return Err(ConfigError::Invalid {
                    path: map_path.clone(),
                    reason: format!("unknown character: {character}"),
                });
            }
        }
        let motion_world = MatchWorld::from_map(&map);
        let slot_assignments = assign_team_slots(&map, &map_path)?;
        let agents = build_agents(
            &map,
            &config,
            &rules,
            &weapon,
            &heals,
            &drone,
            &slot_assignments,
            &characters,
        );
        let mut game = Self {
            name: config.name,
            agents,
            events: Vec::new(),
            round_time_s: config.round_time_s,
            fov_deg: rules.fov_deg,
            max_distance_m: config.max_distance_m,
            seed: config.seed,
            config_path: relative.to_string(),
            config_hash,
            map_name: map.name.clone(),
            map_bounds,
            tick_hz: config.tick_hz,
            character: config.character.clone(),
            point: vec3(config.point),
            point_radius_m: config.point_radius_m,
            hold_time_s: config.hold_time_s,
            hold: [0.0, 0.0],
            zone,
            time: 0.0,
            tick: 0,
            event_seq: 0,
            shots: 0,
            hits: 0,
            deaths: 0,
            winner: None,
            reason: "timer",
            finished: false,
            characters,
            rules,
            weapon,
            weapon_name: config.weapon.clone(),
            sight,
            sight_name: config.sight.clone(),
            movement,
            heals,
            drone,
            sound,
            walls: build_walls(&map),
            motion_world,
            motion_events: vec![Vec::new(); map.spawns.len()],
            recorder: Default::default(),
            recording: true,
            initial_agents: Vec::new(),
        };
        game.initial_agents = game.agents.clone();
        game.push_event(crate::protocol::EventKind::RoundStart);
        Ok(game)
    }
}
