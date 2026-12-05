//! Objective zone geometry from the match config.
use sim_core::config::{ArenaConfig, VictoryMode};

#[derive(Debug, Clone, Copy, Default)]
pub struct ZoneInfo {
    pub mode: bool,
    pub point: [f64; 3],
    pub point_radius_m: f64,
    pub charge_radius_m: f64,
    pub start_after_s: f64,
    pub shrink_time_s: f64,
    pub start_radius_m: f64,
    pub end_radius_m: f64,
    pub damage_per_s: [f64; 2],
    pub growth_per_s: f64,
}

pub fn zone_radius(zone: &ZoneInfo, time: f64) -> f64 {
    if time < zone.start_after_s {
        return zone.start_radius_m.max(zone.charge_radius_m);
    }
    let shrink_end = zone.start_after_s + zone.shrink_time_s;
    if time <= shrink_end {
        let span = zone.shrink_time_s.max(1e-6);
        let t = ((time - zone.start_after_s) / span).clamp(0.0, 1.0);
        return zone.start_radius_m + (zone.end_radius_m - zone.start_radius_m) * t;
    }
    zone.end_radius_m + zone.growth_per_s * (time - shrink_end)
}

pub(super) fn zone_info(arena: &ArenaConfig) -> ZoneInfo {
    let mut info = ZoneInfo {
        point: arena.point,
        point_radius_m: arena.point_radius_m,
        ..ZoneInfo::default()
    };
    if arena.victory == VictoryMode::ChargeZoneShrink {
        if let (Some(charge), Some(shrink)) = (arena.charge.as_ref(), arena.shrink.as_ref()) {
            info.mode = true;
            info.charge_radius_m = charge.radius_m;
            info.start_after_s = shrink.start_after_s;
            info.shrink_time_s = shrink.shrink_time_s;
            info.start_radius_m = shrink.start_radius_m;
            info.end_radius_m = shrink.end_radius_m;
            info.damage_per_s = shrink.damage_per_s;
            info.growth_per_s = shrink.after_shrink_growth_per_s;
        }
    }
    info
}
