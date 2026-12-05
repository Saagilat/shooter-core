//! Pose-derived queries.
use super::Match;
use glam::DVec3;

impl Match {
    pub fn cam(&self, index: usize) -> DVec3 {
        let agent = &self.agents[index];
        self.hit_pose(agent).cam
    }
}
