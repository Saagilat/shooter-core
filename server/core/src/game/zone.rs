//! Charge zone and shrinking safe zone for the elimination mode.
use crate::config::{ChargeConfig, ConfigError, ShrinkConfig, VictoryMode};
use crate::protocol::EventKind;
use std::path::Path;

use super::Match;

#[derive(Debug, Clone)]
pub(crate) struct ZoneState {
    mode: VictoryMode,
    charge: Option<ChargeConfig>,
    shrink: Option<ShrinkConfig>,
    radius_m: f64,
    damage_per_s: f64,
}

impl ZoneState {
    pub(crate) fn new(
        path: &Path,
        mode: VictoryMode,
        charge: Option<ChargeConfig>,
        shrink: Option<ShrinkConfig>,
    ) -> Result<Self, ConfigError> {
        if mode == VictoryMode::ChargeZoneShrink {
            let charge = charge.ok_or_else(|| invalid(path, "charge config is required"))?;
            let shrink = shrink.ok_or_else(|| invalid(path, "shrink config is required"))?;
            if !charge.radius_m.is_finite() || charge.radius_m <= 0.0 {
                return Err(invalid(path, "charge.radius_m must be positive"));
            }
            if !charge.per_s.is_finite() || charge.per_s < 0.0 {
                return Err(invalid(path, "charge.per_s must be non-negative"));
            }
            if !charge.cap.is_finite() || charge.cap <= 0.0 {
                return Err(invalid(path, "charge.cap must be positive"));
            }
            if !charge.min_shield.is_finite() || charge.min_shield < 0.0 {
                return Err(invalid(path, "charge.min_shield must be non-negative"));
            }
            if !shrink.start_after_s.is_finite() || shrink.start_after_s < 0.0 {
                return Err(invalid(path, "zone.start_after_s must be non-negative"));
            }
            if !shrink.shrink_time_s.is_finite() || shrink.shrink_time_s <= 0.0 {
                return Err(invalid(path, "zone.shrink_time_s must be positive"));
            }
            if !shrink.start_radius_m.is_finite()
                || !shrink.end_radius_m.is_finite()
                || shrink.start_radius_m <= shrink.end_radius_m
                || shrink.end_radius_m < 0.0
            {
                return Err(invalid(path, "zone radii must satisfy start > end >= 0"));
            }
            if shrink
                .damage_per_s
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0)
            {
                return Err(invalid(path, "zone.damage_per_s must be non-negative"));
            }
            if !shrink.after_shrink_growth_per_s.is_finite()
                || shrink.after_shrink_growth_per_s < 0.0
            {
                return Err(invalid(path, "zone growth must be non-negative"));
            }
            if shrink.damage_targets != "shield_first" {
                return Err(invalid(path, "zone.damage_targets must be shield_first"));
            }
            Ok(Self {
                mode,
                charge: Some(charge),
                shrink: Some(shrink.clone()),
                radius_m: shrink.start_radius_m,
                damage_per_s: 0.0,
            })
        } else {
            Ok(Self {
                mode,
                charge,
                shrink,
                radius_m: 0.0,
                damage_per_s: 0.0,
            })
        }
    }

    pub(crate) fn reset(&mut self) {
        self.radius_m = self
            .shrink
            .as_ref()
            .map_or(0.0, |shrink| shrink.start_radius_m);
        self.damage_per_s = 0.0;
    }

    pub(crate) fn mode(&self) -> VictoryMode {
        self.mode
    }

    pub(crate) fn radius_m(&self) -> f64 {
        self.radius_m
    }

    pub(crate) fn active(&self, time: f64) -> bool {
        self.mode == VictoryMode::ChargeZoneShrink
            && self
                .shrink
                .as_ref()
                .is_some_and(|shrink| time >= shrink.start_after_s)
    }

    pub(crate) fn charge_radius_m(&self) -> f64 {
        self.charge.map_or(0.0, |charge| charge.radius_m)
    }

    pub(crate) fn charge_cap(&self) -> f64 {
        self.charge.map_or(0.0, |charge| charge.cap)
    }
}

fn invalid(path: &Path, reason: &str) -> ConfigError {
    ConfigError::Invalid {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

impl Match {
    pub(crate) fn advance_zone(&mut self, dt: f64) {
        if self.zone.mode != VictoryMode::ChargeZoneShrink {
            return;
        }
        let Some(shrink) = self.zone.shrink.clone() else {
            return;
        };
        let Some(charge) = self.zone.charge else {
            return;
        };
        let time = self.time;
        let active = time >= shrink.start_after_s;
        if active {
            let (radius, damage_per_s) = zone_phase(&shrink, time);
            self.zone.radius_m = radius;
            self.zone.damage_per_s = damage_per_s;
            let damage = damage_per_s * dt;
            for index in 0..self.agents.len() {
                if !self.agents[index].alive {
                    continue;
                }
                if radius <= 0.0 || self.agents[index].pos.distance(self.point) > radius {
                    self.apply_zone_damage(index, damage);
                }
            }
        }
        for team in 0..2 {
            let eligible: Vec<usize> = (0..self.agents.len())
                .filter(|index| {
                    let agent = &self.agents[*index];
                    agent.alive
                        && agent.team == team
                        && agent.pos.distance(self.point) <= charge.radius_m
                        && agent.shield >= charge.min_shield
                })
                .collect();
            if eligible.is_empty() {
                continue;
            }
            let rate = if charge.split_among_full {
                charge.per_s / eligible.len() as f64
            } else {
                charge.per_s
            };
            for index in eligible {
                let agent = &mut self.agents[index];
                agent.shield = (agent.shield + rate * dt).min(charge.cap);
            }
        }
    }

    fn apply_zone_damage(&mut self, index: usize, damage: f64) {
        let regen_delay = self.rules.regen_delay_s.max(0.0);
        let (total, dead) = {
            let agent = &mut self.agents[index];
            let breakdown = crate::damage::apply(agent, damage, 1.0);
            (breakdown.total, agent.hp <= 0.0 && agent.alive)
        };
        if total > 0.0 {
            self.agents[index].shield_regen_delay = regen_delay;
            self.push_event(EventKind::ZoneDamage {
                id: index,
                damage: total,
            });
        }
        if dead {
            self.shutdown(index);
            self.push_event(EventKind::Death {
                id: index,
                killer: index,
            });
        }
    }
}

fn zone_phase(shrink: &ShrinkConfig, time: f64) -> (f64, f64) {
    let start = shrink.start_after_s;
    let end = start + shrink.shrink_time_s;
    if time < start {
        (shrink.start_radius_m, 0.0)
    } else if time < end {
        let progress = (time - start) / shrink.shrink_time_s;
        let radius =
            shrink.start_radius_m + (shrink.end_radius_m - shrink.start_radius_m) * progress;
        let damage =
            shrink.damage_per_s[0] + (shrink.damage_per_s[1] - shrink.damage_per_s[0]) * progress;
        (radius, damage)
    } else {
        let damage = shrink.damage_per_s[1] + shrink.after_shrink_growth_per_s * (time - end);
        (shrink.end_radius_m, damage)
    }
}
