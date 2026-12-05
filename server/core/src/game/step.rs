//! The fixed tick loop.
use super::motion::{collect_motion_events, motion_input_for};
use super::Match;
use crate::mechanics::movement::{accelerate, target_velocity, try_move};
use crate::protocol::ActionPacket;
use sim_contract::AdvanceContext;

impl Match {
    pub fn step(&mut self, actions: &[ActionPacket]) {
        if self.finished {
            return;
        }
        let actions = crate::validation::sanitize(self, actions);
        let dt = self.dt();
        self.tick += 1;
        self.time += dt;
        self.event_seq = 0;
        if self.recording {
            self.recorder.record_actions(self.tick, &actions);
        }
        let before = self.statuses();
        let events_before = self.events.len();
        let tick_events = std::mem::take(&mut self.motion_events);

        let movement = &self.movement;
        let walls = &self.walls;
        let characters = &self.characters;
        let heals = &self.heals;
        let drone = &self.drone;
        let rules = &self.rules;
        let mag = self.weapon.mag;
        let reload_s = self.weapon.reload_s;
        let weapon = &self.weapon;
        let weapon_name = self.weapon_name.as_str();
        let sight = &self.sight;
        let world_view = &self.motion_world;
        for (index, agent) in self.agents.iter_mut().enumerate() {
            if !agent.alive {
                continue;
            }
            let character = characters
                .get(&agent.character)
                .expect("agent character was validated");
            let body = &character.body;
            let action = crate::capabilities::sanitize(actions[index], body.capabilities);
            agent.yaw = action.aim_yaw;
            let wants_move = action.input.forward.abs() > 1e-6 || action.input.right.abs() > 1e-6;
            agent.pitch = action.aim_pitch;
            agent.lean_dir = action.lean;
            crate::lean::advance(agent, dt, &movement.lean);
            crate::hands::transition(agent, &action, heals, drone, rules, mag, reload_s);
            let busy = crate::hands::HandsAction::blocks_ads_sprint(agent.hands);
            let mut input = action.input;
            if busy {
                input.sprint = false;
            }
            let ads = action.ads && !busy;
            agent.ads = ads;
            crate::lean::advance_ads(agent, dt, sight.ads_time_s);
            agent.sneak = input.sneak;
            agent.sprinting = input.sprint && !ads;
            let headroom = crate::stance::can_stand(agent.pos, walls, body);
            let wants_crouch = action.crouch && !agent.sprinting;
            crate::stance::advance(agent, wants_crouch, headroom, dt, &movement.stance);
            let target = target_velocity(
                input,
                agent.yaw,
                ads,
                agent.lean_amount,
                agent.crouch_amount,
                movement,
            );
            agent.vel = accelerate(agent.vel, target, movement, dt);
            let height = crate::stance::collision_height(body, agent.crouch_amount);
            let before_pos = agent.pos;
            agent.pos = try_move(agent.pos, agent.vel * dt, walls, body, height);
            let travelled = (agent.pos - before_pos).length();
            let motion = motion_input_for(
                agent,
                movement,
                weapon_name,
                reload_s,
                wants_move,
                travelled,
                dt,
            );
            let agent_events = tick_events
                .get(index)
                .map(|events| events.as_slice())
                .unwrap_or(&[]);
            let ctx = AdvanceContext {
                input: &motion,
                events: agent_events,
                world: world_view,
            };
            character.provider.advance(&mut agent.motion, &ctx);
            let speed = agent.vel.length();
            crate::aim::advance(agent, weapon, sight, rules, speed, dt);
            agent.cooldown = (agent.cooldown - dt).max(-dt);
            crate::heal::advance(agent, dt, heals, rules);
            if agent.shield_regen_delay > 0.0 {
                agent.shield_regen_delay = (agent.shield_regen_delay - dt).max(0.0);
            } else if agent.shield < rules.shield {
                agent.shield = (agent.shield + rules.regen_per_s.max(0.0) * dt).min(rules.shield);
            }
            crate::drone::advance(agent, dt, drone, movement);
            if agent.burst_left > 0.0 {
                agent.burst_left = (agent.burst_left - dt).max(0.0);
                if agent.burst_left <= 0.0 {
                    agent.burst = 0.0;
                }
            }
            if agent.reload_left > 0.0 {
                agent.reload_left -= dt;
                if agent.reload_left <= 0.0 {
                    agent.reload_left = 0.0;
                    agent.ammo = mag;
                }
            }
            crate::hands::sync(agent);
        }
        // Dead agents still advance their visual death phase. They never take
        // part in hit resolution or gameplay events.
        for (index, agent) in self.agents.iter_mut().enumerate() {
            if agent.alive {
                continue;
            }
            let motion = motion_input_for(agent, movement, weapon_name, reload_s, false, 0.0, dt);
            let agent_events = tick_events
                .get(index)
                .map(|events| events.as_slice())
                .unwrap_or(&[]);
            let ctx = AdvanceContext {
                input: &motion,
                events: agent_events,
                world: world_view,
            };
            characters
                .get(&agent.character)
                .expect("agent character was validated")
                .provider
                .advance(&mut agent.motion, &ctx);
        }
        self.separate_bodies();

        crate::combat::shoot_all(self, &actions);
        self.advance_zone(dt);
        self.push_status_events(&before);
        self.motion_events = collect_motion_events(self, events_before);
        self.check_end();
        if self.recording {
            self.recorder.record_snapshot(
                self.tick,
                self.time,
                &self.agents,
                self.hold,
                self.winner,
                self.finished,
            );
        }
    }
}
