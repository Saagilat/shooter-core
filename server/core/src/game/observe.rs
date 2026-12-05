//! Player-legal observation: only what a human can see, hear or read on the HUD.
use super::Match;
use crate::protocol::{ContactView, ObjectiveView, Observation, SelfView, OBSERVATION_VERSION};
use crate::visibility::body_visible;

impl Match {
    pub fn observe(&self, index: usize) -> Observation {
        let me = self.self_view(index);
        let mut teammates = Vec::new();
        let mut enemies = Vec::new();
        for (other, agent) in self.agents.iter().enumerate() {
            if other == index || !agent.alive {
                continue;
            }
            if !self.visible(index, other) {
                continue;
            }
            let view = self.contact_view(other);
            if agent.team == me.state.team {
                teammates.push(view);
            } else {
                enemies.push(view);
            }
        }
        Observation {
            version: OBSERVATION_VERSION,
            tick: self.tick,
            me,
            teammates,
            enemies,
            sounds: self.sound_cues(index),
            objective: self.objective_view(),
        }
    }

    fn self_view(&self, index: usize) -> SelfView {
        let agent = &self.agents[index];
        let eye = self.cam(index);
        SelfView {
            state: agent.private_state(),
            cam: [eye.x, eye.y, eye.z],
            mag: self.weapon.mag,
            zoom: self.sight.zoom(),
            weapon_offset: {
                let (yaw, pitch) = crate::aim::weapon_offset(agent);
                [yaw, pitch]
            },
            sway_offset: {
                let (yaw, pitch) = crate::aim::sway_offset(agent);
                [yaw, pitch]
            },
            pose: self.hit_pose(agent),
        }
    }

    fn contact_view(&self, index: usize) -> ContactView {
        let agent = &self.agents[index];
        let pose = self.hit_pose(agent);
        ContactView {
            agent: index,
            team: agent.team,
            pos: [agent.pos.x, agent.pos.y, agent.pos.z],
            yaw: agent.yaw,
            pitch: agent.pitch,
            alive: agent.alive,
            lean: agent.lean_amount,
            crouch: agent.crouch,
            crouch_amount: agent.crouch_amount,
            drone_active: agent.drone_active,
            drone_pos: [agent.drone_pos.x, agent.drone_pos.y, agent.drone_pos.z],
            pose,
        }
    }

    fn objective_view(&self) -> ObjectiveView {
        ObjectiveView {
            point: [self.point.x, self.point.y, self.point.z],
            radius_m: self.point_radius_m,
            hold: self.hold,
            round_time_s: self.round_time_s,
            round_time_left: (self.round_time_s - self.time).max(0.0),
            finished: self.finished,
            winner: self.winner,
            zone_radius_m: self.zone.radius_m(),
            zone_active: self.zone.active(self.time),
            charge_radius_m: self.zone.charge_radius_m(),
        }
    }

    pub fn visible(&self, index: usize, other: usize) -> bool {
        let target = &self.agents[other];
        let pose = self.hit_pose(target);
        let hit_parts = self.hit_parts_at(other);
        if body_visible(
            self.cam(index),
            self.agents[index].yaw,
            self.effective_fov(index),
            &pose,
            hit_parts,
            &self.walls,
        ) {
            return true;
        }
        // The drone can reveal a contact whose body is hidden from the camera.
        crate::drone::sees(&self.agents[index], pose.cam, self.fov_deg, &self.walls)
    }
}
