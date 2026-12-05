//! Body contract validation.
use super::ConfigError;
use sim_contract::HitBodySpec;
use std::path::Path;

pub use sim_contract::body::*;

pub fn validate_hit_body_spec(spec: &HitBodySpec, path: &Path) -> Result<(), ConfigError> {
    let mut reason = None;
    let mut names = std::collections::BTreeSet::new();
    for (name, part) in &spec.parts {
        if name.trim().is_empty() || !names.insert(name.as_str()) {
            reason.get_or_insert_with(|| format!("duplicate or empty hit part {name}"));
        }
        if part.damage_class.trim().is_empty() {
            reason.get_or_insert_with(|| format!("part {name} damage class is empty"));
        }
    }
    if names.len() < 2 {
        reason.get_or_insert_with(|| "hit body needs at least one part".to_string());
    }
    match reason {
        Some(reason) => Err(ConfigError::Invalid {
            path: path.to_path_buf(),
            reason,
        }),
        None => Ok(()),
    }
}

pub fn validate_pose(pose: &sim_contract::HitPose, hit_parts: &HitBodySpec) -> Result<(), String> {
    let finite = |point: glam::DVec3| point.is_finite();
    if !(finite(pose.cam) && finite(pose.muzzle)) {
        return Err("pose has a non-finite anchor".to_string());
    }
    let mut seen = std::collections::BTreeSet::new();
    for part in &pose.parts {
        if !hit_parts.parts.contains_key(&part.part_name) {
            return Err(format!("pose has unknown part {}", part.part_name));
        }
        if !seen.insert(part.part_name.as_str()) {
            return Err(format!("pose has duplicate part {}", part.part_name));
        }
        let shape_ok = match part.shape {
            sim_contract::PartPose::Capsule(capsule) => {
                finite(capsule.a)
                    && finite(capsule.b)
                    && capsule.radius_m.is_finite()
                    && capsule.radius_m > 0.0
            }
            sim_contract::PartPose::RoundBox(round_box) => {
                finite(round_box.center)
                    && round_box.rotation.is_finite()
                    && round_box.half.is_finite()
                    && round_box.half.x > 0.0
                    && round_box.half.y > 0.0
                    && round_box.half.z > 0.0
                    && round_box.radius_m.is_finite()
                    && round_box.radius_m >= 0.0
            }
            sim_contract::PartPose::Sphere(sphere) => {
                finite(sphere.center) && sphere.radius_m.is_finite() && sphere.radius_m > 0.0
            }
        };
        if !shape_ok {
            return Err(format!("part {} has an invalid shape", part.part_name));
        }
    }
    for name in hit_parts.parts.keys() {
        if !seen.contains(name.as_str()) {
            return Err(format!("pose misses part {name}"));
        }
    }
    Ok(())
}

pub fn validate_body(body: &BodyContract, path: &Path) -> Result<(), ConfigError> {
    let mut reason = None;
    let collision = body.collision;
    if !(collision.radius_m > 0.0 && collision.height_m > collision.radius_m * 2.0) {
        reason.get_or_insert_with(|| "invalid collision capsule".to_string());
    }
    match collision.crouch_height_m {
        Some(height) if body.capabilities.crouch => {
            if !(height > collision.radius_m * 2.0 && height <= collision.height_m) {
                reason.get_or_insert_with(|| "invalid crouch collision height".to_string());
            }
        }
        Some(_) if !body.capabilities.crouch => {
            reason.get_or_insert_with(|| "crouch height without crouch capability".to_string());
        }
        None if body.capabilities.crouch => {
            reason.get_or_insert_with(|| "crouch capability without crouch height".to_string());
        }
        _ => {}
    }
    if body.weapon_barrel_from_muzzle_m <= 0.0 || !body.weapon_barrel_from_muzzle_m.is_finite() {
        reason.get_or_insert_with(|| "invalid weapon barrel length".to_string());
    }
    match reason {
        Some(reason) => Err(ConfigError::Invalid {
            path: path.to_path_buf(),
            reason,
        }),
        None => Ok(()),
    }
}
