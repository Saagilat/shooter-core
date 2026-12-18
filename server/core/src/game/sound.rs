//! Coarse auditory cues: no positions, only sector and distance band.
use super::Match;
use crate::geom::line_blocked;
use crate::protocol::SoundCue;
use sim_contract::HitPose;

impl Match {
    pub(crate) fn sound_cues_with_poses(
        &self,
        listener: usize,
        poses: &[HitPose],
    ) -> Vec<SoundCue> {
        let origin = poses[listener].cam;
        let listener_yaw = self.agents[listener].yaw;
        let sectors = self.sound.sectors.max(1);
        (0..self.agents.len())
            .filter(|source| *source != listener && self.agents[*source].alive)
            .filter_map(|source| {
                let agent = &self.agents[source];
                let radius = self.sound_radius(agent);
                if radius <= 0.0 {
                    return None;
                }
                let target = poses[source].cam;
                let distance = origin.distance(target);
                let blocked = line_blocked(origin, target, &self.walls);
                let effective = if blocked {
                    radius * self.sound.through_wall_multiplier
                } else {
                    radius
                };
                if distance > effective || effective <= 0.0 {
                    return None;
                }
                let delta = target - origin;
                let angle = delta.x.atan2(delta.z).to_degrees();
                let relative = (angle - listener_yaw).rem_euclid(360.0);
                let sector = ((relative / (360.0 / sectors as f64)).floor() as u8) % sectors;
                let horizontal = (delta.x * delta.x + delta.z * delta.z).sqrt();
                let elevation_deg = delta.y.atan2(horizontal.max(1e-9)).to_degrees();
                let elevation = elevation_band(
                    elevation_deg,
                    self.sound.elevation_bands,
                    self.sound.elevation_limit_deg,
                );
                Some(SoundCue {
                    sector,
                    elevation,
                    distance_ratio: (distance / effective).clamp(0.0, 1.0),
                    through_wall: blocked,
                })
            })
            .collect()
    }

    fn sound_radius(&self, agent: &super::Agent) -> f64 {
        let radii = &self.sound.radius_m;
        if agent.sneak {
            return radii.sneak;
        }
        if agent.crouch && agent.vel.length() >= self.sound.min_speed_mps {
            return radii.crouch;
        }
        if agent.sprinting {
            return radii.sprint;
        }
        if agent.reload_left > 0.0 {
            return radii.reload;
        }
        if agent.heal_kind != 0 {
            return radii.heal;
        }
        if agent.drone_active || agent.drone_cast_left > 0.0 {
            return radii.drone;
        }
        if agent.vel.length() >= self.sound.min_speed_mps {
            return radii.walk.max(radii.strafe);
        }
        0.0
    }
}

fn elevation_band(deg: f64, bands: u8, limit_deg: f64) -> u8 {
    let bands = bands.max(1) as f64;
    let limit = limit_deg.max(0.0);
    let t = ((deg + limit) / (2.0 * limit).max(1e-9)).clamp(0.0, 0.999_999);
    (t * bands).floor() as u8
}
