//! Provider-private hitbox pack parser and placeholder-pose builder.
use glam::{DQuat, DVec3};
use serde::Deserialize;
use sim_contract::{
    CapsulePose, HitBodySpec, HitPart, HitPartSpec, HitPose, PartPose, RoundBoxPose, SpherePose,
};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn load(package_dir: &Path) -> Result<(HitBodySpec, HitPose), String> {
    let path = package_dir.join("hitboxes3d.json");
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let file: HitboxesFile = serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    build(&file)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HitboxesFile {
    head: HeadFile,
    joints: BTreeMap<String, [f64; 3]>,
    parts: Vec<PartFile>,
    joint_balls: Vec<JointBallFile>,
    weapon: WeaponFile,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct HeadFile {
    radius_m: f64,
    damage_class: String,
    joint: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartFile {
    name: String,
    damage_class: String,
    a: String,
    b: String,
    shape: ShapeFile,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ShapeFile {
    Capsule {
        radius_m: f64,
    },
    RoundBox {
        half_width_m: f64,
        half_depth_m: f64,
        radius_m: f64,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct JointBallFile {
    joint: String,
    damage_class: String,
    radius_m: f64,
}

#[derive(Debug, Clone, Deserialize)]
struct WeaponFile {
    anchor: String,
    length_m: f64,
    #[serde(rename = "radius_m")]
    _radius_m: f64,
    muzzle_lateral_m: f64,
    muzzle_vertical_m: f64,
    #[serde(flatten)]
    _provider_private: BTreeMap<String, serde_json::Value>,
}

pub(crate) fn build(file: &HitboxesFile) -> Result<(HitBodySpec, HitPose), String> {
    let joint = |name: &str| {
        file.joints
            .get(name)
            .map(|point| DVec3::from_array(*point))
            .ok_or_else(|| format!("hitbody references missing joint {name}"))
    };
    let head_center = joint(&file.head.joint)?;
    let mut parts = Vec::with_capacity(file.parts.len() + 1);
    let mut classes = BTreeMap::new();
    classes.insert(
        "head".into(),
        HitPartSpec {
            damage_class: file.head.damage_class.clone(),
            targetable: true,
        },
    );
    parts.push(HitPart {
        part_name: "head".into(),
        shape: PartPose::Sphere(SpherePose {
            center: head_center,
            radius_m: file.head.radius_m,
        }),
    });
    for part in &file.parts {
        let a = joint(&part.a)?;
        let b = joint(&part.b)?;
        let shape = match part.shape {
            ShapeFile::Capsule { radius_m } => PartPose::Capsule(CapsulePose { a, b, radius_m }),
            ShapeFile::RoundBox {
                half_width_m,
                half_depth_m,
                radius_m,
            } => {
                let up = (b - a).normalize_or_zero();
                let mut lateral = (DVec3::X - up * up.x).normalize_or_zero();
                if lateral.length_squared() < 1e-9 {
                    lateral = DVec3::Z;
                }
                let depth = lateral.cross(up).normalize_or_zero();
                let rotation = DQuat::from_mat3(&glam::DMat3::from_cols(lateral, up, depth));
                PartPose::RoundBox(RoundBoxPose {
                    center: (a + b) * 0.5,
                    rotation,
                    half: DVec3::new(half_width_m, (b - a).length() * 0.5, half_depth_m),
                    radius_m,
                })
            }
        };
        parts.push(HitPart {
            part_name: part.name.clone().into(),
            shape,
        });
        classes.insert(
            part.name.clone().into(),
            HitPartSpec {
                damage_class: part.damage_class.clone(),
                targetable: true,
            },
        );
    }
    for ball in &file.joint_balls {
        if parts
            .iter()
            .any(|part| part.part_name.as_str() == ball.joint)
        {
            continue;
        }
        parts.push(HitPart {
            part_name: ball.joint.clone().into(),
            shape: PartPose::Sphere(SpherePose {
                center: joint(&ball.joint)?,
                radius_m: ball.radius_m,
            }),
        });
        classes.insert(
            ball.joint.clone().into(),
            HitPartSpec {
                damage_class: ball.damage_class.clone(),
                targetable: false,
            },
        );
    }
    let anchor = joint(&file.weapon.anchor)?;
    let muzzle = anchor
        + DVec3::Z * file.weapon.length_m
        + DVec3::X * file.weapon.muzzle_lateral_m
        + DVec3::Y * file.weapon.muzzle_vertical_m;
    let cam = head_center + DVec3::Z * 0.06;
    let template = HitPose { cam, muzzle, parts };
    let spec = HitBodySpec { parts: classes };
    Ok((spec, template))
}
