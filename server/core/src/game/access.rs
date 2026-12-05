//! Read-only configuration and state accessors for the match.
use super::Match;
use glam::DVec3;

impl Match {
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn round_time_s(&self) -> f64 {
        self.round_time_s
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn config_path(&self) -> &str {
        &self.config_path
    }

    pub fn config_hash(&self) -> &str {
        &self.config_hash
    }

    pub fn map_name(&self) -> &str {
        &self.map_name
    }

    pub fn map_bounds(&self) -> [f64; 4] {
        self.map_bounds
    }

    pub fn objective(&self) -> DVec3 {
        self.point
    }

    pub fn max_hp(&self) -> f64 {
        self.rules.hp
    }

    pub fn max_shield(&self) -> f64 {
        self.rules.shield
    }

    pub fn burst_cap(&self) -> f64 {
        self.heals.burst.shield
    }

    /// Current eye FOV; ADS narrows it by the sight `fov_scale` and `ads_amount`.
    pub fn effective_fov(&self, index: usize) -> f64 {
        let ads_amount = self.agents.get(index).map_or(0.0, |agent| agent.ads_amount);
        self.fov_deg * (1.0 + (self.sight.fov_scale - 1.0) * ads_amount)
    }

    pub fn sight_zoom(&self) -> f64 {
        self.sight.zoom()
    }

    pub fn sight_name(&self) -> &str {
        &self.sight_name
    }

    pub fn heal_pool_hp(&self) -> f64 {
        self.heals.stream.pool_hp
    }

    pub fn drone_sprint_cap_s(&self) -> f64 {
        self.drone.sprint_cap_s
    }

    pub fn drone_call_cost_pool_s(&self) -> f64 {
        self.drone.call_cost_pool_s
    }

    pub fn reload_s(&self) -> f64 {
        self.weapon.reload_s
    }

    pub fn lean_can_shoot(&self) -> bool {
        self.movement.lean.can_shoot
    }

    pub fn drone_can_shoot_while_feed(&self) -> bool {
        self.drone.can_shoot_while_feed
    }

    pub fn zone_radius_m(&self) -> f64 {
        self.zone.radius_m()
    }

    pub fn zone_active(&self) -> bool {
        self.zone.active(self.time)
    }

    pub fn charge_radius_m(&self) -> f64 {
        self.zone.charge_radius_m()
    }

    pub fn charge_cap(&self) -> f64 {
        self.zone.charge_cap()
    }

    pub fn sound_sectors(&self) -> u8 {
        self.sound.sectors
    }

    /// World pitch in degrees for each elevation band centre.
    pub fn sound_elevation_pitches(&self) -> Vec<f64> {
        let bands = self.sound.elevation_bands.max(1) as f64;
        let limit = self.sound.elevation_limit_deg.max(0.0);
        (0..bands as u8)
            .map(|band| -limit + (band as f64 + 0.5) * (2.0 * limit / bands))
            .collect()
    }

    /// Whether a standing body at `feet` intersects a wall.
    pub fn blocked_at(&self, feet: DVec3) -> bool {
        crate::geom::capsule_blocked(feet, &self.walls, self.default_body())
    }

    pub fn set_recording(&mut self, enabled: bool) {
        self.recording = enabled;
        if !enabled {
            self.recorder = Default::default();
        }
    }

    pub fn hold(&self) -> [f64; 2] {
        self.hold
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub(crate) fn max_distance(&self) -> f64 {
        self.max_distance_m
    }
}
