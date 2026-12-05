//! Hitscan shooting and damage application.
//!
//! All shots in a tick are resolved from the same pre-damage state, then applied
//! together. This prevents the first agent in spawn order from winning every
//! simultaneous exchange.
use crate::game::Match;
use crate::geom::{forward, resolve_targets, segment_blocked, ShotKind, TargetBody};
use crate::protocol::{ActionPacket, EventKind};

struct PendingShot {
    shooter: usize,
    victim: usize,
    part: String,
    base_damage: f64,
    multiplier: f64,
}

pub fn shoot_all(m: &mut Match, actions: &[ActionPacket]) {
    let targets: Vec<TargetBody> = m
        .agents
        .iter()
        .map(|agent| {
            let mut target = TargetBody::from_pose(m.hit_pose(agent));
            target.alive = agent.alive;
            target
        })
        .collect();
    let mut pending = Vec::new();

    for (index, action) in actions.iter().enumerate() {
        if !can_shoot(m, index, *action) {
            continue;
        }
        let pose = &targets[index].pose;
        let muzzle = pose.muzzle;
        let (weapon_yaw, weapon_pitch) = crate::aim::direction(&m.agents[index]);
        let aim = forward(weapon_yaw, weapon_pitch);
        let barrel_start = muzzle - aim * m.body_at(index).weapon_barrel_from_muzzle_m;
        let blocked = segment_blocked(barrel_start, muzzle, &m.walls);
        let direction = aim;
        crate::aim::add_recoil(&mut m.agents[index], &m.weapon, &m.sight);
        let result = if blocked.is_none() {
            let mut shot_targets = targets.clone();
            if let Some(target) = shot_targets.get_mut(index) {
                target.alive = false;
            }
            Some(resolve_targets(
                muzzle,
                direction,
                m.max_distance(),
                &m.walls,
                &shot_targets,
            ))
        } else {
            None
        };

        m.agents[index].ammo -= 1;
        m.agents[index].cooldown += 60.0 / m.weapon.rpm.max(1.0);
        m.shots += 1;
        m.push_event(EventKind::Shot { from: index });
        if let Some(point) = blocked {
            m.push_event(EventKind::ShotBlocked {
                from: index,
                at: [point.x, point.y, point.z],
            });
            reload_if_empty(m, index);
            continue;
        }
        let Some(result) = result else {
            reload_if_empty(m, index);
            continue;
        };

        let Some(victim) = result.victim else {
            reload_if_empty(m, index);
            continue;
        };
        if result.shot.kind != ShotKind::Hit {
            reload_if_empty(m, index);
            continue;
        }
        let friendly = m.agents[victim].team == m.agents[index].team;
        let scale = if friendly {
            m.rules.friendly_fire_multiplier
        } else {
            1.0
        };
        let falloff = m.weapon.falloff_multiplier(result.shot.distance);
        let part = result
            .shot
            .part
            .clone()
            .unwrap_or_else(|| "body".to_string());
        let damage_class = m.hit_parts_at(victim).damage_class(&part).to_string();
        let multiplier = m.weapon.damage_multiplier(&damage_class);
        pending.push(PendingShot {
            shooter: index,
            victim,
            part,
            base_damage: m.weapon.base_dmg * scale * falloff,
            multiplier,
        });
    }

    let mut killed = Vec::new();
    let regen_delay = m.rules.regen_delay_s.max(0.0);
    for shot in pending {
        let (damage, _shield_after, hp_after) = {
            let victim = &mut m.agents[shot.victim];
            let breakdown = crate::damage::apply(victim, shot.base_damage, shot.multiplier);
            if breakdown.total > 0.0 {
                victim.shield_regen_delay = regen_delay;
            }
            (breakdown.total, victim.shield, victim.hp)
        };
        m.hits += 1;
        m.push_event(EventKind::Hit {
            from: shot.shooter,
            to: shot.victim,
            part: shot.part,
            damage,
        });
        if hp_after <= 0.0 && !killed.iter().any(|(victim, _)| *victim == shot.victim) {
            killed.push((shot.victim, shot.shooter));
        }
    }

    for (victim, killer) in killed {
        if m.agents[victim].alive {
            m.shutdown(victim);
            m.push_event(EventKind::Death { id: victim, killer });
        }
    }
}

fn can_shoot(m: &Match, index: usize, action: ActionPacket) -> bool {
    let agent = &m.agents[index];
    if !action.fire || !agent.alive || agent.cooldown > 0.0 || agent.reload_left > 0.0 {
        return false;
    }
    if agent.hands.blocks_fire() {
        return false;
    }
    if agent.lean_amount > 0.0 && !m.movement.lean.can_shoot {
        return false;
    }
    if agent.drone_active && !m.drone.can_shoot_while_feed {
        return false;
    }
    agent.ammo > 0
}

fn reload_if_empty(m: &mut Match, index: usize) {
    if m.agents[index].ammo == 0 && m.agents[index].hands == crate::hands::HandsAction::Idle {
        crate::hands::start_reload(&mut m.agents[index], m.weapon.reload_s);
    }
}
