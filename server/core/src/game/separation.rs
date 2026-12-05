//! Body-vs-body separation for living agents.
use crate::game::Match;
use crate::geom::body_contact;
use crate::movement::try_move;

impl Match {
    pub(crate) fn separate_bodies(&mut self) {
        for _ in 0..4 {
            let mut moved = false;
            for i in 0..self.agents.len() {
                if !self.agents[i].alive {
                    continue;
                }
                for j in (i + 1)..self.agents.len() {
                    if !self.agents[j].alive {
                        continue;
                    }
                    let a = self.agents[i].pos;
                    let b = self.agents[j].pos;
                    let a_body = self.body_at(i);
                    let b_body = self.body_at(j);
                    let Some((normal, penetration)) = body_contact(a, b, a_body, b_body) else {
                        continue;
                    };
                    if normal.length_squared() < 1e-9 {
                        continue;
                    }
                    let a_height =
                        crate::stance::collision_height(a_body, self.agents[i].crouch_amount);
                    let b_height =
                        crate::stance::collision_height(b_body, self.agents[j].crouch_amount);
                    let push = normal * (penetration * 0.5);
                    let a_new = try_move(a, -push, &self.walls, a_body, a_height);
                    let b_new = try_move(b, push, &self.walls, b_body, b_height);
                    if a_new != a || b_new != b {
                        self.agents[i].pos = a_new;
                        self.agents[j].pos = b_new;
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }
}
