//! Deterministic placeholder provider.
//!
//! This is a real provider under the same rules as any future animation
//! provider: it owns its package files and builds a static `HitPose`. It does not animate, use clips, solve IK or know core
//! rules. It exists so tools and tests have a stable provider before real
//! animation packages arrive.
use serde::{Deserialize, Serialize};
use sim_contract::{
    AdvanceContext, HitBodySpec, HitPose, MotionInput, MotionProvider, MotionProviderFactory,
    MotionState, PoseDecoder, ProviderRequest,
};

mod pack;
mod pose;

pub struct PlaceholderFactory;

impl MotionProviderFactory for PlaceholderFactory {
    fn id(&self) -> &'static str {
        "placeholder"
    }

    fn version(&self) -> u32 {
        1
    }

    fn create(&self, request: &ProviderRequest<'_>) -> Result<Box<dyn MotionProvider>, String> {
        Ok(Box::new(PlaceholderProvider::load(request)?))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedPose {
    pos: [f64; 3],
    yaw_deg: f64,
}

struct PlaceholderProvider {
    spec: HitBodySpec,
    template: HitPose,
}

impl PlaceholderProvider {
    fn cache(input: &MotionInput) -> MotionState {
        let cached = CachedPose {
            pos: input.pos.to_array(),
            yaw_deg: input.aim_yaw_deg,
        };
        MotionState {
            bytes: serde_json::to_vec(&cached).unwrap_or_default(),
        }
    }
}

impl PlaceholderProvider {
    fn load(request: &ProviderRequest<'_>) -> Result<Self, String> {
        let (spec, template) = pack::load(request.package_dir)?;
        Ok(Self { spec, template })
    }
}

impl PoseDecoder for PlaceholderProvider {
    fn pose(&self, state: &MotionState) -> HitPose {
        let cached: CachedPose = serde_json::from_slice(&state.bytes).unwrap_or(CachedPose {
            pos: [0.0; 3],
            yaw_deg: 0.0,
        });
        pose::place(
            &self.template,
            glam::DVec3::from_array(cached.pos),
            cached.yaw_deg,
        )
    }

    fn hit_body_spec(&self) -> HitBodySpec {
        self.spec.clone()
    }
}

impl MotionProvider for PlaceholderProvider {
    fn initial(&self, input: &MotionInput) -> MotionState {
        Self::cache(input)
    }

    fn advance(&self, state: &mut MotionState, ctx: &AdvanceContext<'_>) {
        *state = Self::cache(ctx.input);
    }
}

#[cfg(test)]
mod tests {
    use super::pack::{build, HitboxesFile};
    use super::pose::place;
    use glam::DVec3;

    fn file() -> HitboxesFile {
        serde_json::from_str(
            r#"{
                "head": {"radius_m": 0.1, "damage_class": "head", "joint": "head"},
                "joints": {"head": [0.0, 1.0, 0.0], "chest": [0.0, 0.5, 0.0]},
                "parts": [{"name": "body", "damage_class": "torso", "a": "chest", "b": "head",
                    "shape": {"capsule": {"radius_m": 0.2}}}],
                "joint_balls": [],
                "weapon": {"anchor": "chest", "length_m": 0.5, "radius_m": 0.02,
                    "muzzle_lateral_m": 0.0, "muzzle_vertical_m": 0.0}
            }"#,
        )
        .expect("sample hitboxes")
    }

    #[test]
    fn placeholder_pose_is_deterministic() {
        let (_, frame) = build(&file()).expect("build");
        let first = place(&frame, DVec3::new(1.0, 2.0, 3.0), 17.0);
        let second = place(&frame, DVec3::new(1.0, 2.0, 3.0), 17.0);
        assert_eq!(first, second);
        assert!(first.cam.is_finite());
        assert!(first.muzzle.is_finite());
    }
}
