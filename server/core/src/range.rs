//! A static shooting range used to validate 3D hit resolution.
use crate::config::{
    read_json, resolve, validate_body, validate_hit_body_spec, validate_map, validate_weapon,
    BodyContract, BodyPlan, ConfigError, Map3d, RangeConfig, RulesConfig, Spawn3d, WeaponConfig,
    WeaponTable,
};
use crate::geom::{build_walls, forward, resolve_targets, vec3, Shot, ShotKind, TargetBody, Wall};
use sim_contract::{HitBodySpec, MotionInput, MotionProvider};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ShotOutcome {
    pub kind: ShotKind,
    pub part: Option<String>,
    pub damage_class: Option<String>,
    pub distance: f64,
    pub damage: f64,
    pub shield_after: f64,
    pub hp_after: f64,
    pub killed: bool,
}

pub struct Range {
    pub name: String,
    pub shooter: Spawn3d,
    pub target: Spawn3d,
    pub hit_parts: HitBodySpec,
    pub body_contract: BodyContract,
    body: BodyPlan,
    provider: Box<dyn MotionProvider>,
    pub rules: RulesConfig,
    pub weapon: WeaponConfig,
    weapon_name: String,
    pub walls: Vec<Wall>,
    max_distance_m: f64,
    target_shield: f64,
    target_hp: f64,
}

impl Range {
    pub fn load(
        root: &Path,
        relative: &str,
        provider: Box<dyn MotionProvider>,
    ) -> Result<Self, ConfigError> {
        let config_path = resolve(root, relative);
        let config: RangeConfig = read_json(&config_path)?;

        let map_path = resolve(root, &config.map);
        let map: Map3d = read_json(&map_path)?;
        validate_map(&map, &map_path)?;

        let body_path = resolve(root, &config.body);
        let body_contract: BodyContract = read_json(&body_path)?;
        validate_body(&body_contract, &body_path)?;
        let spec = provider.hit_body_spec();
        validate_hit_body_spec(&spec, &config_path)?;
        let hit_parts = spec;
        let body = body_contract.body_plan();

        let rules: RulesConfig = read_json(&resolve(root, &config.rules))?;
        let weapons_path = resolve(root, &config.weapons);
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

        Ok(Self {
            name: config.name,
            shooter: config.shooter,
            target: config.target,
            hit_parts,
            body_contract,
            body,
            provider,
            rules,
            weapon,
            weapon_name: config.weapon.clone(),
            walls: build_walls(&map),
            max_distance_m: config.max_distance_m,
            target_shield: rules.shield,
            target_hp: rules.hp,
        })
    }

    pub fn aim_at_target(&self) -> (f64, f64) {
        let shooter = self.pose_at(self.shooter.pos, self.shooter.yaw, self.shooter.pitch);
        let target = self.pose_at(self.target.pos, self.target.yaw, self.target.pitch);
        crate::geom::angles_to(shooter.muzzle, target.cam)
    }

    fn pose_at(&self, pos: [f64; 3], yaw_deg: f64, pitch_deg: f64) -> sim_contract::HitPose {
        let _ = pitch_deg;
        let state = self.provider.initial(&MotionInput::at_spawn(
            vec3(pos),
            yaw_deg,
            0.0,
            0.0,
            self.weapon_name.clone(),
        ));
        self.provider.pose(&state)
    }

    pub fn shoot(&mut self, yaw_deg: f64, pitch_deg: f64) -> ShotOutcome {
        let target_state = self.provider.initial(&MotionInput::at_spawn(
            vec3(self.target.pos),
            self.target.yaw,
            0.0,
            0.0,
            self.weapon_name.clone(),
        ));
        let target_pose = self.provider.pose(&target_state);
        let shooter_state = self.provider.initial(&MotionInput::at_spawn(
            vec3(self.shooter.pos),
            yaw_deg,
            0.0,
            0.0,
            self.weapon_name.clone(),
        ));
        let pose = self.provider.pose(&shooter_state);
        let direction = forward(yaw_deg, pitch_deg);
        let barrel_start = pose.muzzle - direction * self.body.weapon_barrel_from_muzzle_m;
        if let Some(point) = crate::geom::segment_blocked(barrel_start, pose.muzzle, &self.walls) {
            return ShotOutcome {
                kind: ShotKind::Wall,
                part: None,
                damage_class: None,
                distance: (point - pose.muzzle).length(),
                damage: 0.0,
                shield_after: self.target_shield,
                hp_after: self.target_hp,
                killed: false,
            };
        }
        let target = TargetBody::from_pose(target_pose);
        let shot = resolve_targets(
            pose.muzzle,
            direction,
            self.max_distance_m,
            &self.walls,
            &[target],
            None,
        )
        .shot;
        self.apply_damage(shot)
    }

    fn apply_damage(&mut self, shot: Shot) -> ShotOutcome {
        let (damage, killed, part, damage_class) = match shot.kind {
            ShotKind::Hit => {
                let shield_before = self.target_shield;
                let hp_before = self.target_hp;
                let base = self.weapon.base_dmg * self.weapon.falloff_multiplier(shot.distance);
                let absorbed = self.target_shield.min(base);
                self.target_shield -= absorbed;
                let overflow = base - absorbed;
                let part = shot.part.unwrap_or_else(|| "body".to_string());
                let class = self.hit_parts.damage_class(&part).to_string();
                let multiplier = self.weapon.damage_multiplier(&class);
                self.target_hp -= overflow * multiplier;
                let killed = self.target_hp <= 0.0;
                if killed {
                    self.target_hp = 0.0;
                }
                let damage = (shield_before - self.target_shield) + (hp_before - self.target_hp);
                (damage.max(0.0), killed, Some(part), Some(class))
            }
            ShotKind::Wall | ShotKind::Miss => (0.0, false, None, None),
        };

        ShotOutcome {
            kind: shot.kind,
            part,
            damage_class,
            distance: shot.distance,
            damage,
            shield_after: self.target_shield,
            hp_after: self.target_hp,
            killed,
        }
    }

    pub fn reset_target(&mut self) {
        self.target_shield = self.rules.shield;
        self.target_hp = self.rules.hp;
    }
}
