//! Complete synthetic-agent pipeline with a replaceable policy.
use crate::{
    AgentProfile, Controller, MapGeometry, MechanicalLayer, MechanicalProfile, PerceptionLayer,
    PerceptionProfile, Policy, ScriptedPolicy,
};
use sim_contract::{ActionPacket, Observation};
use std::sync::Arc;

pub struct SyntheticAgentPipeline {
    perception: PerceptionLayer,
    policy: Box<dyn Policy>,
    mechanical: MechanicalLayer,
    controller: Controller,
    map: Arc<MapGeometry>,
}

impl SyntheticAgentPipeline {
    pub fn scripted(
        seed: u64,
        agent: usize,
        profile: &AgentProfile,
        map: Arc<MapGeometry>,
    ) -> Self {
        let policy = Box::new(ScriptedPolicy::new(profile.policy.clone()));
        Self::with_policy(seed, agent, profile, map, policy)
    }

    pub fn with_policy(
        seed: u64,
        agent: usize,
        profile: &AgentProfile,
        map: Arc<MapGeometry>,
        policy: Box<dyn Policy>,
    ) -> Self {
        Self {
            perception: PerceptionLayer::new(profile.perception.clone(), seed, agent),
            policy,
            mechanical: MechanicalLayer::new(profile.mechanical.clone(), seed, agent),
            controller: Controller,
            map,
        }
    }

    pub fn act(&mut self, observation: &Observation, tick_hz: f64) -> ActionPacket {
        let synthetic = self
            .perception
            .perceive(observation, tick_hz, self.mechanical.profile());
        let decision = self.policy.decide(&synthetic, self.map.as_ref());
        let motor = self.mechanical.execute(&decision, &synthetic, tick_hz);
        self.controller.packet(observation.tick, motor)
    }

    pub fn set_perception_profile(&mut self, profile: PerceptionProfile) -> Result<(), String> {
        self.perception.set_profile(profile)
    }

    pub fn set_mechanical_profile(&mut self, profile: MechanicalProfile) -> Result<(), String> {
        self.mechanical.set_profile(profile)
    }

    pub fn set_map(&mut self, map: Arc<MapGeometry>) {
        self.map = map;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Decision, MapGeometry, SyntheticObservation};
    use std::sync::Mutex;

    #[derive(Default)]
    struct Seen {
        delay: Vec<f64>,
        map: Vec<String>,
    }

    struct ProbePolicy {
        seen: Arc<Mutex<Seen>>,
    }

    impl Policy for ProbePolicy {
        fn decide(&mut self, observation: &SyntheticObservation, map: &MapGeometry) -> Decision {
            let mut seen = self.seen.lock().expect("probe state");
            seen.delay.push(observation.perception.detection_delay_s);
            seen.map.push(map.name().to_string());
            Decision::default()
        }
    }

    #[test]
    fn policy_sees_live_layer_profiles_and_map() {
        let profile = crate::test_support::profile();
        let map = crate::test_support::map();
        let seen = Arc::new(Mutex::new(Seen::default()));
        let mut pipeline = SyntheticAgentPipeline::with_policy(
            9,
            0,
            &profile,
            map,
            Box::new(ProbePolicy { seen: seen.clone() }),
        );
        let observation = crate::test_support::observation_without_enemies();
        pipeline.act(&observation, 100.0);
        let mut changed = profile.perception.clone();
        changed.detection_delay_s = 0.75;
        pipeline
            .set_perception_profile(changed)
            .expect("profile validates");
        pipeline.set_map(Arc::new(
            MapGeometry::new("replacement".to_string(), 0.0, Vec::new()).expect("map"),
        ));
        pipeline.act(&observation, 100.0);
        let seen = seen.lock().expect("probe state");
        assert_eq!(seen.delay, vec![0.0, 0.75]);
        assert_eq!(seen.map, vec!["test", "replacement"]);
    }

    #[test]
    fn invalid_runtime_profile_is_rejected() {
        let profile = crate::test_support::profile();
        let map = crate::test_support::map();
        let mut pipeline = SyntheticAgentPipeline::scripted(9, 0, &profile, map);
        let mut invalid = profile.mechanical.clone();
        invalid.turn_speed_deg_s = 0.0;
        assert!(pipeline.set_mechanical_profile(invalid).is_err());
    }

    #[test]
    fn complete_pipeline_is_deterministic() {
        let profile = crate::test_support::profile();
        let observation = crate::test_support::observation(5.0);
        let map = crate::test_support::map();
        let mut left = SyntheticAgentPipeline::scripted(9, 0, &profile, map.clone());
        let mut right = SyntheticAgentPipeline::scripted(9, 0, &profile, map);
        for tick in 0..40 {
            let mut frame = observation.clone();
            frame.tick = tick;
            assert_eq!(left.act(&frame, 100.0), right.act(&frame, 100.0));
        }
    }
}
