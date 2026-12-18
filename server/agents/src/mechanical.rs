//! Mechanical execution: aim error, turn smoothing, trigger discipline and delay.
use crate::profile::MechanicalProfile;
use crate::rng::{gaussian, stream};
use crate::{Decision, Focus, MotorCommand, SyntheticObservation};
use glam::DVec3;
use rand_chacha::ChaCha8Rng;
use sim_contract::MoveInput;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusKey {
    None,
    Contact(usize),
    World,
}

#[derive(Debug, Clone, Copy)]
struct DelayedCommand {
    release_tick: u64,
    command: MotorCommand,
}

pub struct MechanicalLayer {
    profile: MechanicalProfile,
    rng: ChaCha8Rng,
    yaw: Option<f64>,
    pitch: Option<f64>,
    focus: FocusKey,
    aim_bias: [f64; 2],
    pending: VecDeque<DelayedCommand>,
    last_output: Option<MotorCommand>,
}

impl MechanicalLayer {
    pub fn new(profile: MechanicalProfile, seed: u64, agent: usize) -> Self {
        Self {
            profile,
            rng: stream(seed, agent, 2),
            yaw: None,
            pitch: None,
            focus: FocusKey::None,
            aim_bias: [0.0, 0.0],
            pending: VecDeque::new(),
            last_output: None,
        }
    }

    pub fn profile(&self) -> &MechanicalProfile {
        &self.profile
    }

    /// Replace the active profile; pending motor commands from the old limits are
    /// discarded and focus error is sampled again when focus is next updated.
    pub fn set_profile(&mut self, profile: MechanicalProfile) -> Result<(), String> {
        profile.validate()?;
        self.profile = profile;
        self.focus = FocusKey::None;
        self.aim_bias = [0.0, 0.0];
        self.pending.clear();
        Ok(())
    }

    pub fn execute(
        &mut self,
        decision: &Decision,
        observation: &SyntheticObservation,
        tick_hz: f64,
    ) -> MotorCommand {
        assert!(
            tick_hz.is_finite() && tick_hz > 0.0,
            "tick_hz must be finite and positive"
        );
        let dt = 1.0 / tick_hz;
        let yaw = self.yaw.unwrap_or(observation.me.state.yaw);
        let pitch = self.pitch.unwrap_or(observation.me.state.pitch);
        self.update_focus(decision.focus);

        let desired = decision.focus.map(|focus| {
            let (mut yaw, mut pitch) = angles_to(observation.me.cam, focus.point());
            yaw += self.aim_bias[0]
                - observation.me.weapon_offset[0] * self.profile.weapon_compensation;
            pitch += self.aim_bias[1]
                - observation.me.weapon_offset[1] * self.profile.weapon_compensation;
            (yaw.rem_euclid(360.0), pitch.clamp(-89.0, 89.0))
        });
        let desired_yaw = desired.map_or(yaw, |angles| angles.0);
        let desired_pitch = desired.map_or(pitch, |angles| angles.1);
        let max_step = self.profile.turn_speed_deg_s * dt;
        let next_yaw =
            (yaw + shortest_delta(yaw, desired_yaw).clamp(-max_step, max_step)).rem_euclid(360.0);
        let next_pitch = pitch + (desired_pitch - pitch).clamp(-max_step, max_step);
        self.yaw = Some(next_yaw);
        self.pitch = Some(next_pitch);

        let aligned = desired.is_some_and(|(target_yaw, target_pitch)| {
            let yaw_error = shortest_delta(next_yaw, target_yaw);
            let pitch_error = target_pitch - next_pitch;
            yaw_error.hypot(pitch_error) <= self.profile.fire_tolerance_deg
        });
        let command = MotorCommand {
            input: movement(
                decision.move_toward,
                observation,
                next_yaw,
                decision.sprint,
                decision.sneak,
            ),
            aim_yaw: next_yaw,
            aim_pitch: next_pitch,
            fire: decision.fire && aligned && !decision.reload,
            ads: decision.ads,
            crouch: decision.crouch,
            reload: decision.reload,
            lean: decision.lean,
            heal: decision.heal,
            drone: decision.drone,
        };
        self.delay(command, observation, tick_hz)
    }

    fn update_focus(&mut self, focus: Option<Focus>) {
        let key = match focus {
            None => FocusKey::None,
            Some(Focus::Contact { agent, .. }) => FocusKey::Contact(agent),
            Some(Focus::WorldPoint(_)) => FocusKey::World,
        };
        if key == self.focus {
            return;
        }
        self.focus = key;
        self.aim_bias = if key == FocusKey::None {
            [0.0, 0.0]
        } else {
            [
                gaussian(&mut self.rng) * self.profile.aim_error_deg,
                gaussian(&mut self.rng) * self.profile.aim_error_deg,
            ]
        };
    }

    fn delay(
        &mut self,
        command: MotorCommand,
        observation: &SyntheticObservation,
        tick_hz: f64,
    ) -> MotorCommand {
        let delay_ticks = (self.profile.action_delay_s * tick_hz).ceil() as u64;
        if delay_ticks == 0 {
            self.last_output = Some(command);
            return command;
        }
        self.pending.push_back(DelayedCommand {
            release_tick: observation.tick + delay_ticks,
            command,
        });
        while self
            .pending
            .front()
            .is_some_and(|delayed| delayed.release_tick <= observation.tick)
        {
            if let Some(delayed) = self.pending.pop_front() {
                self.last_output = Some(delayed.command);
            }
        }
        self.last_output.unwrap_or(MotorCommand {
            aim_yaw: observation.me.state.yaw,
            aim_pitch: observation.me.state.pitch,
            ..MotorCommand::default()
        })
    }
}

fn movement(
    target: Option<[f64; 3]>,
    observation: &SyntheticObservation,
    yaw_deg: f64,
    sprint: bool,
    sneak: bool,
) -> MoveInput {
    let Some(target) = target else {
        return MoveInput::default();
    };
    let delta = DVec3::from_array(target) - DVec3::from_array(observation.me.state.pos);
    let flat = DVec3::new(delta.x, 0.0, delta.z);
    if flat.length_squared() < 1e-12 {
        return MoveInput::default();
    }
    let direction = flat.normalize();
    let yaw = yaw_deg.to_radians();
    MoveInput {
        forward: direction.x * yaw.sin() + direction.z * yaw.cos(),
        right: direction.x * yaw.cos() - direction.z * yaw.sin(),
        sprint,
        sneak,
    }
}

fn angles_to(origin: [f64; 3], target: [f64; 3]) -> (f64, f64) {
    let delta = DVec3::from_array(target) - DVec3::from_array(origin);
    let yaw = delta.x.atan2(delta.z).to_degrees().rem_euclid(360.0);
    let pitch = delta.y.atan2(delta.x.hypot(delta.z)).to_degrees();
    (yaw, pitch)
}

fn shortest_delta(from: f64, to: f64) -> f64 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PerceptionLayer, Policy, ScriptedPolicy};

    #[test]
    fn turn_speed_limits_camera_motion() {
        let mut profile = crate::test_support::profile();
        profile.mechanical.turn_speed_deg_s = 90.0;
        profile.mechanical.action_delay_s = 0.0;
        profile.mechanical.aim_error_deg = 0.0;
        profile.mechanical.weapon_compensation = 0.0;
        let mut perception = PerceptionLayer::new(profile.perception.clone(), 4, 0);
        let observation = crate::test_support::observation(5.0);
        let perceived = perception.perceive(&observation, 100.0, &profile.mechanical);
        let decision = Decision {
            focus: Some(Focus::WorldPoint([10.0, 1.6, 0.0])),
            ..Decision::default()
        };
        let mut mechanical = MechanicalLayer::new(profile.mechanical, 4, 0);
        let command = mechanical.execute(&decision, &perceived, 100.0);
        assert!((command.aim_yaw - 0.9).abs() < 1e-9);
    }

    #[test]
    fn action_delay_holds_initial_command() {
        let mut profile = crate::test_support::profile();
        profile.mechanical.action_delay_s = 0.02;
        profile.mechanical.aim_error_deg = 0.0;
        let map = crate::test_support::map();
        let mut perception = PerceptionLayer::new(profile.perception.clone(), 4, 0);
        let mut policy = ScriptedPolicy::new(profile.policy);
        let mut mechanical = MechanicalLayer::new(profile.mechanical, 4, 0);
        let observation = crate::test_support::observation(5.0);
        for tick in 0..=2 {
            let mut frame = observation.clone();
            frame.tick = tick;
            let perceived = perception.perceive(&frame, 100.0, mechanical.profile());
            let decision = policy.decide(&perceived, &map);
            let command = mechanical.execute(&decision, &perceived, 100.0);
            assert_eq!(command.fire, tick >= 2);
        }
    }
}
