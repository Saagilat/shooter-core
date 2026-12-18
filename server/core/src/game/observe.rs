//! Player-legal observation: only what a human can see, hear or read on the HUD.
use super::Match;
use crate::protocol::{ContactView, ObjectiveView, Observation, SelfView, OBSERVATION_VERSION};
use crate::visibility::body_visible;
use glam::DVec3;
use sim_contract::HitPose;

impl Match {
    pub fn observe(&self, index: usize) -> Observation {
        let poses = self.all_hit_poses();
        self.observe_with_poses(index, &poses)
    }

    /// Build every roster observation while evaluating each hit pose only once.
    pub fn observe_all(&self) -> Vec<Observation> {
        let poses = self.all_hit_poses();
        (0..self.agents.len())
            .map(|index| self.observe_with_poses(index, &poses))
            .collect()
    }

    fn all_hit_poses(&self) -> Vec<HitPose> {
        self.agents
            .iter()
            .map(|agent| self.hit_pose(agent))
            .collect()
    }

    fn observe_with_poses(&self, index: usize, poses: &[HitPose]) -> Observation {
        let me = self.self_view(index, &poses[index]);
        let mut teammates = Vec::new();
        let mut enemies = Vec::new();
        for (other, agent) in self.agents.iter().enumerate() {
            if other == index || !agent.alive {
                continue;
            }
            if !self.visible_with_pose(index, other, poses[index].cam, &poses[other]) {
                continue;
            }
            let view = self.contact_view(other, &poses[other]);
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
            sounds: self.sound_cues_with_poses(index, poses),
            objective: self.objective_view(),
        }
    }

    fn self_view(&self, index: usize, pose: &HitPose) -> SelfView {
        let agent = &self.agents[index];
        SelfView {
            state: agent.private_state(),
            cam: [pose.cam.x, pose.cam.y, pose.cam.z],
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
            pose: pose.clone(),
        }
    }

    fn contact_view(&self, index: usize, pose: &HitPose) -> ContactView {
        let agent = &self.agents[index];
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
            pose: pose.clone(),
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
        let viewer_cam = self.cam(index);
        let target_pose = self.hit_pose(&self.agents[other]);
        self.visible_with_pose(index, other, viewer_cam, &target_pose)
    }

    fn visible_with_pose(
        &self,
        index: usize,
        other: usize,
        viewer_cam: DVec3,
        target_pose: &HitPose,
    ) -> bool {
        let hit_parts = self.hit_parts_at(other);
        if body_visible(
            viewer_cam,
            self.agents[index].yaw,
            self.effective_fov(index),
            target_pose,
            hit_parts,
            &self.walls,
        ) {
            return true;
        }
        // The drone can reveal a contact whose body is hidden from the camera.
        crate::drone::sees(
            &self.agents[index],
            target_pose.cam,
            self.fov_deg,
            &self.walls,
        )
    }
}
