//! Synthetic perception: detection delay, missed detections and sensor noise.
use crate::profile::{MechanicalProfile, PerceptionProfile};
use crate::rng::{gaussian, stream};
use glam::DVec3;
use rand_chacha::ChaCha8Rng;
use sim_contract::{ContactView, HitPose, ObjectiveView, PartPose, SelfView, SoundCue};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct SyntheticObservation {
    pub tick: u64,
    pub me: SelfView,
    pub teammates: Vec<ContactView>,
    pub enemies: Vec<ContactView>,
    pub sounds: Vec<SoundCue>,
    pub objective: ObjectiveView,
    /// Own configured perception parameters, copied by value for this decision.
    pub perception: PerceptionProfile,
    /// Own configured mechanical parameters, copied by value for this decision.
    pub mechanical: MechanicalProfile,
}

pub struct PerceptionLayer {
    profile: PerceptionProfile,
    rng: ChaCha8Rng,
    first_seen: BTreeMap<usize, u64>,
}

impl PerceptionLayer {
    pub fn new(profile: PerceptionProfile, seed: u64, agent: usize) -> Self {
        Self {
            profile,
            rng: stream(seed, agent, 1),
            first_seen: BTreeMap::new(),
        }
    }

    pub fn profile(&self) -> &PerceptionProfile {
        &self.profile
    }

    /// Replace the active profile and restart contact acquisition for the new one.
    pub fn set_profile(&mut self, profile: PerceptionProfile) -> Result<(), String> {
        profile.validate()?;
        self.profile = profile;
        self.first_seen.clear();
        Ok(())
    }

    pub fn perceive(
        &mut self,
        observation: &sim_contract::Observation,
        tick_hz: f64,
        mechanical: &MechanicalProfile,
    ) -> SyntheticObservation {
        assert!(
            tick_hz.is_finite() && tick_hz > 0.0,
            "tick_hz must be finite and positive"
        );
        let visible: BTreeSet<usize> = observation
            .enemies
            .iter()
            .map(|contact| contact.agent)
            .collect();
        self.first_seen.retain(|agent, _| visible.contains(agent));

        let mut enemies = Vec::new();
        for contact in &observation.enemies {
            let first_seen = *self
                .first_seen
                .entry(contact.agent)
                .or_insert(observation.tick);
            let delay = observation.tick.saturating_sub(first_seen) as f64 / tick_hz;
            if delay + 1e-12 < self.profile.detection_delay_s {
                continue;
            }
            if self.profile.miss_probability > 0.0
                && self.random_unit() < self.profile.miss_probability
            {
                continue;
            }
            enemies.push(self.noisy_contact(contact));
        }

        SyntheticObservation {
            tick: observation.tick,
            me: observation.me.clone(),
            teammates: observation
                .teammates
                .iter()
                .map(|contact| self.noisy_contact(contact))
                .collect(),
            enemies,
            sounds: observation.sounds.clone(),
            objective: observation.objective.clone(),
            perception: self.profile.clone(),
            mechanical: mechanical.clone(),
        }
    }

    fn noisy_contact(&mut self, contact: &ContactView) -> ContactView {
        let position_sigma = self.profile.position_noise_m;
        let angle_sigma = self.profile.angle_noise_deg;
        let offset = DVec3::new(
            gaussian(&mut self.rng) * position_sigma,
            gaussian(&mut self.rng) * position_sigma,
            gaussian(&mut self.rng) * position_sigma,
        );
        let yaw_noise = gaussian(&mut self.rng) * angle_sigma;
        let pitch_noise = gaussian(&mut self.rng) * angle_sigma;
        let mut perceived = contact.clone();
        perceived.pos = (DVec3::from_array(contact.pos) + offset).to_array();
        perceived.drone_pos = (DVec3::from_array(contact.drone_pos) + offset).to_array();
        perceived.yaw = (contact.yaw + yaw_noise).rem_euclid(360.0);
        perceived.pitch = (contact.pitch + pitch_noise).clamp(-89.0, 89.0);
        perceived.pose = translate_pose(&contact.pose, offset);
        perceived
    }

    fn random_unit(&mut self) -> f64 {
        use rand::RngExt;
        self.rng.random::<f64>()
    }
}

fn translate_pose(pose: &HitPose, offset: DVec3) -> HitPose {
    let mut translated = pose.clone();
    translated.cam += offset;
    translated.muzzle += offset;
    for part in &mut translated.parts {
        match &mut part.shape {
            PartPose::Capsule(capsule) => {
                capsule.a += offset;
                capsule.b += offset;
            }
            PartPose::RoundBox(round_box) => round_box.center += offset,
            PartPose::Sphere(sphere) => sphere.center += offset,
        }
    }
    translated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_delay_hides_new_contacts_without_memory() {
        let mut profile = crate::test_support::profile();
        profile.perception.detection_delay_s = 0.2;
        profile.perception.position_noise_m = 0.0;
        profile.perception.angle_noise_deg = 0.0;
        let mut layer = PerceptionLayer::new(profile.perception, 7, 0);
        let observation = crate::test_support::observation(5.0);
        for tick in 0..20 {
            let mut frame = observation.clone();
            frame.tick = tick;
            let perceived = layer.perceive(&frame, 100.0, &profile.mechanical);
            assert_eq!(perceived.enemies.is_empty(), tick < 20);
        }
        let empty = crate::test_support::observation_without_enemies();
        assert!(layer
            .perceive(&empty, 100.0, &profile.mechanical)
            .enemies
            .is_empty());
        assert!(layer.first_seen.is_empty());
    }

    #[test]
    fn position_noise_moves_root_and_pose_together() {
        let mut profile = crate::test_support::profile();
        profile.perception.detection_delay_s = 0.0;
        profile.perception.position_noise_m = 0.25;
        profile.perception.angle_noise_deg = 0.0;
        let mut layer = PerceptionLayer::new(profile.perception, 7, 0);
        let observation = crate::test_support::observation(5.0);
        let perceived = layer.perceive(&observation, 100.0, &profile.mechanical);
        let actual = &perceived.enemies[0];
        let expected = &observation.enemies[0];
        let root_delta = DVec3::from_array(actual.pos) - DVec3::from_array(expected.pos);
        let cam_delta = actual.pose.cam - expected.pose.cam;
        assert!(root_delta.length() > 0.0);
        assert!((root_delta - cam_delta).length() < 1e-12);
    }

    #[test]
    fn perception_is_deterministic_for_same_seed() {
        let profile = crate::test_support::profile();
        let observation = crate::test_support::observation(5.0);
        let mut left = PerceptionLayer::new(profile.perception.clone(), 7, 0);
        let mut right = PerceptionLayer::new(profile.perception, 7, 0);
        for tick in 0..30 {
            let mut frame = observation.clone();
            frame.tick = tick;
            let a = left.perceive(&frame, 100.0, &profile.mechanical);
            let b = right.perceive(&frame, 100.0, &profile.mechanical);
            assert_eq!(a.enemies, b.enemies);
            assert_eq!(a.teammates, b.teammates);
        }
    }
}
