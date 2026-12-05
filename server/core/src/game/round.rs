//! Round end conditions: elimination, point hold, timer score and zone shrink.
use super::Match;
use crate::config::VictoryMode;
use crate::protocol::EventKind;

impl Match {
    pub(crate) fn check_end(&mut self) {
        let alive_a = self.alive_count(0);
        let alive_b = self.alive_count(1);
        let victory = if alive_a == 0 && alive_b == 0 {
            (None, "draw")
        } else if alive_a == 0 {
            (Some(1), "elimination")
        } else if alive_b == 0 {
            (Some(0), "elimination")
        } else if self.zone.mode() == VictoryMode::ChargeZoneShrink {
            if self.time >= self.round_time_s {
                (self.survivor_winner(), "timer")
            } else {
                return;
            }
        } else {
            let dt = self.dt();
            let inside_a = self.inside_point(0);
            let inside_b = self.inside_point(1);
            if inside_a && !inside_b {
                self.hold[0] += dt;
                self.hold[1] = 0.0;
            } else if inside_b && !inside_a {
                self.hold[1] += dt;
                self.hold[0] = 0.0;
            } else {
                self.hold = [0.0, 0.0];
            }
            if self.hold[0] >= self.hold_time_s {
                (Some(0), "point")
            } else if self.hold[1] >= self.hold_time_s {
                (Some(1), "point")
            } else if self.time >= self.round_time_s {
                (self.timer_winner(), "timer")
            } else {
                return;
            }
        };
        self.winner = victory.0;
        self.reason = victory.1;
        self.finished = true;
        self.push_event(EventKind::RoundEnd {
            winner: self.winner,
            reason: self.reason.to_string(),
        });
    }

    pub(crate) fn survivor_winner(&self) -> Option<u8> {
        let alive_a = self.alive_count(0);
        let alive_b = self.alive_count(1);
        if alive_a == alive_b {
            None
        } else if alive_a > alive_b {
            Some(0)
        } else {
            Some(1)
        }
    }

    fn timer_winner(&self) -> Option<u8> {
        let alive_a = self.alive_count(0);
        let alive_b = self.alive_count(1);
        if alive_a != alive_b {
            return if alive_a > alive_b { Some(0) } else { Some(1) };
        }
        let a = self.total_pool(0);
        let b = self.total_pool(1);
        if (a - b).abs() < 1e-9 {
            None
        } else if a > b {
            Some(0)
        } else {
            Some(1)
        }
    }

    fn inside_point(&self, team: u8) -> bool {
        self.agents.iter().any(|agent| {
            agent.alive
                && agent.team == team
                && agent.pos.distance(self.point) <= self.point_radius_m
        })
    }

    fn total_pool(&self, team: u8) -> f64 {
        self.agents
            .iter()
            .filter(|agent| agent.alive && agent.team == team)
            .map(|agent| agent.hp + agent.shield)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn charge_game() -> Match {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("sim-core is inside the workspace");
        crate::test_support::load_match(root, "content/scenarios/charge_zone3v3.json")
            .expect("charge match loads")
    }

    #[test]
    fn timer_uses_survivors_only() {
        let mut game = charge_game();
        game.time = game.round_time_s;
        game.agents[0].alive = false;
        game.check_end();
        assert_eq!(game.winner, Some(1));
        assert!(game.finished);
    }

    #[test]
    fn equal_survivors_at_timer_is_draw() {
        let mut game = charge_game();
        game.time = game.round_time_s;
        game.agents[0].alive = false;
        game.agents[3].alive = false;
        game.check_end();
        assert_eq!(game.winner, None);
        assert!(game.finished);
    }
}
