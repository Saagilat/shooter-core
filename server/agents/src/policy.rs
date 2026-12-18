//! Shared policy decisions over synthetic observations and known map geometry.
use crate::{Decision, Focus, MapGeometry, PolicyProfile, SyntheticObservation};
use glam::DVec3;
use sim_contract::{ContactView, PartPose};

pub trait Policy {
    fn decide(&mut self, observation: &SyntheticObservation, map: &MapGeometry) -> Decision;
}

pub struct ScriptedPolicy {
    profile: PolicyProfile,
}

impl ScriptedPolicy {
    pub fn new(profile: PolicyProfile) -> Self {
        Self { profile }
    }
}

impl Policy for ScriptedPolicy {
    fn decide(&mut self, observation: &SyntheticObservation, _map: &MapGeometry) -> Decision {
        if !observation.me.state.alive {
            return Decision::default();
        }
        let origin = DVec3::from_array(observation.me.state.pos);
        let target = observation.enemies.iter().min_by(|left, right| {
            let left_distance = DVec3::from_array(left.pos).distance(origin);
            let right_distance = DVec3::from_array(right.pos).distance(origin);
            left_distance
                .total_cmp(&right_distance)
                .then_with(|| left.agent.cmp(&right.agent))
        });
        let reloading = observation.me.state.ammo == 0 && observation.me.state.reload_left <= 0.0;
        let Some(target) = target else {
            return Decision {
                move_toward: self.objective_target(observation, origin),
                reload: reloading,
                sprint: self.profile.sprint,
                ..Decision::default()
            };
        };

        let distance = DVec3::from_array(target.pos).distance(origin);
        let engaged = distance <= self.profile.engage_range_m;
        Decision {
            focus: Some(Focus::Contact {
                agent: target.agent,
                point: aim_point(target).to_array(),
            }),
            move_toward: if engaged {
                None
            } else {
                self.objective_target(observation, origin)
            },
            fire: self.profile.fire
                && engaged
                && !reloading
                && observation.me.state.reload_left <= 0.0,
            ads: self.profile.ads && engaged,
            reload: reloading,
            sprint: self.profile.sprint && !engaged,
            ..Decision::default()
        }
    }
}

impl ScriptedPolicy {
    fn objective_target(
        &self,
        observation: &SyntheticObservation,
        origin: DVec3,
    ) -> Option<[f64; 3]> {
        let point = DVec3::from_array(observation.objective.point);
        let distance = (point - origin).length();
        (distance > self.profile.objective_stop_radius_m).then_some(point.to_array())
    }
}

fn aim_point(contact: &ContactView) -> DVec3 {
    if let Some(point) = part_center(contact, "chest") {
        return point;
    }
    let mut total = DVec3::ZERO;
    let mut count = 0usize;
    for part in &contact.pose.parts {
        total += center(&part.shape);
        count += 1;
    }
    if count > 0 {
        total / count as f64
    } else {
        DVec3::from_array(contact.pos)
    }
}

fn part_center(contact: &ContactView, name: &str) -> Option<DVec3> {
    contact
        .pose
        .parts
        .iter()
        .find(|part| part.part_name == name)
        .map(|part| center(&part.shape))
}

fn center(shape: &PartPose) -> DVec3 {
    match shape {
        PartPose::Capsule(capsule) => (capsule.a + capsule.b) * 0.5,
        PartPose::RoundBox(round_box) => round_box.center,
        PartPose::Sphere(sphere) => sphere.center,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PerceptionLayer;

    #[test]
    fn policy_uses_perceived_contacts_and_requests_fire() {
        let profile = crate::test_support::profile();
        let map = crate::test_support::map();
        let mut perception = PerceptionLayer::new(profile.perception.clone(), 4, 0);
        let observation = crate::test_support::observation(5.0);
        let perceived = perception.perceive(&observation, 100.0, &profile.mechanical);
        assert_eq!(
            perceived.mechanical.action_delay_s,
            profile.mechanical.action_delay_s
        );
        assert_eq!(
            perceived.perception.detection_delay_s,
            profile.perception.detection_delay_s
        );
        let decision = ScriptedPolicy::new(profile.policy).decide(&perceived, &map);
        assert!(decision.fire);
        assert!(decision.ads);
        assert!(matches!(
            decision.focus,
            Some(Focus::Contact { agent: 3, .. })
        ));
        assert!(decision.move_toward.is_none());
    }

    #[test]
    fn policy_moves_to_objective_without_a_target() {
        let profile = crate::test_support::profile();
        let map = crate::test_support::map();
        let mut perception = PerceptionLayer::new(profile.perception.clone(), 4, 0);
        let observation = crate::test_support::observation_without_enemies();
        let perceived = perception.perceive(&observation, 100.0, &profile.mechanical);
        let decision = ScriptedPolicy::new(profile.policy).decide(&perceived, &map);
        assert_eq!(decision.move_toward, Some([0.0, 0.0, 10.0]));
        assert!(!decision.fire);
    }
}
