//! Match lifecycle: reset, side swap, results and shutdown.
use super::Match;
use crate::protocol::{EventKind, MatchResult};
use glam::DVec3;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use sim_contract::MotionInput;

impl Match {
    pub fn reset(&mut self, seed: u64) {
        self.seed = seed;
        self.agents = self.initial_agents.clone();
        for (index, agent) in self.agents.iter_mut().enumerate() {
            agent.rng = ChaCha8Rng::seed_from_u64(seed ^ super::agent_salt(index));
        }
        self.events.clear();
        self.motion_events = vec![Vec::new(); self.agents.len()];
        self.hold = [0.0, 0.0];
        self.zone.reset();
        self.time = 0.0;
        self.tick = 0;
        self.event_seq = 0;
        self.shots = 0;
        self.hits = 0;
        self.deaths = 0;
        self.winner = None;
        self.reason = "timer";
        self.finished = false;
        self.recorder = Default::default();
        self.push_event(EventKind::RoundStart);
    }

    /// Reset and optionally swap team roles/spawns so the learner always sees team 0.
    pub fn reset_swapped(&mut self, seed: u64, swap: bool) {
        self.reset(seed);
        if swap {
            self.swap_sides();
        }
    }

    fn swap_sides(&mut self) {
        let half = self.agents.len() / 2;
        for index in 0..half {
            let other = index + half;
            let (left, right) = self.agents.split_at_mut(other);
            let a = &mut left[index];
            let b = &mut right[0];
            std::mem::swap(&mut a.team, &mut b.team);
            std::mem::swap(&mut a.pos, &mut b.pos);
            std::mem::swap(&mut a.yaw, &mut b.yaw);
            std::mem::swap(&mut a.pitch, &mut b.pitch);
            std::mem::swap(&mut a.character, &mut b.character);
        }
        for agent in &mut self.agents {
            let input = MotionInput::at_spawn(
                agent.pos,
                agent.yaw,
                agent.crouch_amount,
                agent.ads_amount,
                self.weapon_name.clone(),
            );
            agent.motion = self
                .characters
                .get(&agent.character)
                .expect("agent character was validated")
                .provider
                .initial(&input);
        }
    }

    pub fn result(&self) -> MatchResult {
        MatchResult {
            winner: self.winner,
            reason: self.reason,
            duration: self.time,
            ticks: self.tick,
            events: self.events.clone(),
            shots: self.shots,
            hits: self.hits,
            deaths: self.deaths,
        }
    }

    pub fn alive_count(&self, team: u8) -> usize {
        self.agents
            .iter()
            .filter(|agent| agent.alive && agent.team == team)
            .count()
    }

    pub(crate) fn shutdown(&mut self, index: usize) {
        crate::hands::cancel(&mut self.agents[index]);
        self.agents[index].alive = false;
        self.agents[index].vel = DVec3::ZERO;
        self.agents[index].hp = 0.0;
        self.agents[index].sprinting = false;
        self.agents[index].ads = false;
        self.agents[index].sneak = false;
        self.agents[index].crouch = false;
        self.agents[index].crouch_amount = 0.0;
        self.deaths += 1;
    }
}
