//! Replay-derived balance metrics. No simulation is run here.
use sim_core::protocol::EventKind;
use sim_core::replay::Replay;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, serde::Serialize)]
pub struct Report {
    pub meta: MetaReport,
    pub round: RoundReport,
    pub combat: CombatReport,
    pub timing: TimingReport,
    pub teams: Vec<TeamReport>,
    pub kills: Vec<KillReport>,
}

#[derive(Debug, serde::Serialize)]
pub struct MetaReport {
    pub name: String,
    pub seed: u64,
    pub map: String,
    pub config_path: String,
    pub config_hash: String,
    pub replay_version: u32,
    pub core_version: String,
    pub tick_hz: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct RoundReport {
    pub winner: Option<u8>,
    pub reason: Option<String>,
    pub ticks: u64,
    pub duration_s: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct CombatReport {
    pub shots: u32,
    pub hits: u32,
    pub hit_rate: f64,
    pub headshots: u32,
    pub headshot_share: f64,
    pub damage: f64,
    pub deaths: u32,
    pub average_ttk_s: Option<f64>,
    pub median_ttk_s: Option<f64>,
    pub min_ttk_s: Option<f64>,
    pub max_ttk_s: Option<f64>,
}

#[derive(Debug, serde::Serialize)]
pub struct TimingReport {
    pub first_shot_s: Option<f64>,
    pub first_hit_s: Option<f64>,
    pub first_death_s: Option<f64>,
}

#[derive(Debug, serde::Serialize)]
pub struct TeamReport {
    pub team: u8,
    pub shots: u32,
    pub hits: u32,
    pub hit_rate: f64,
    pub headshots: u32,
    pub damage: f64,
    pub deaths: u32,
}

#[derive(Debug, serde::Serialize)]
pub struct KillReport {
    pub victim: usize,
    pub killer: usize,
    pub tick: u64,
    pub time_s: f64,
    pub ttk_s: Option<f64>,
    pub distance_m: Option<f64>,
}

pub fn compute(replay: &Replay, root: &Path) -> Report {
    let tick_hz = replay.meta.tick_hz.max(1.0);
    let victim_characters: Vec<&str> = replay
        .snapshots
        .first()
        .map(|snapshot| {
            snapshot
                .agents
                .iter()
                .map(|agent| agent.character.as_str())
                .collect()
        })
        .unwrap_or_default();
    let mut hit_bodies = HashMap::new();
    for character in &victim_characters {
        if !hit_bodies.contains_key(*character) {
            if let Ok(spec) = sim_bootstrap::hit_body_for(root, character) {
                hit_bodies.insert(character.to_string(), spec);
            }
        }
    }
    let mut shots = 0;
    let mut hits = 0;
    let mut headshots = 0;
    let mut damage = 0.0;
    let mut deaths = 0;
    let mut first_shot = None;
    let mut first_hit = None;
    let mut first_death = None;
    let mut winner = None;
    let mut reason = None;
    let mut first_hit_tick: HashMap<usize, u64> = HashMap::new();
    let mut kills = Vec::new();
    let mut teams = vec![TeamReport::new(0), TeamReport::new(1)];
    let mut ttk_values = Vec::new();

    for event in &replay.events {
        let time = event.tick as f64 / tick_hz;
        match &event.kind {
            EventKind::Shot { from } => {
                shots += 1;
                first_shot = Some(first_shot.map_or(time, |value: f64| value.min(time)));
                if let Some(team) = teams.get_mut(team_index(replay, *from)) {
                    team.shots += 1;
                }
            }
            EventKind::Hit {
                from,
                to,
                part,
                damage: dealt,
            } => {
                hits += 1;
                damage += dealt;
                first_hit = Some(first_hit.map_or(time, |value: f64| value.min(time)));
                first_hit_tick.entry(*to).or_insert(event.tick);
                let headshot = victim_characters
                    .get(*to)
                    .and_then(|character| hit_bodies.get(*character))
                    .is_some_and(|body| body.damage_class(part) == "head");
                if headshot {
                    headshots += 1;
                }
                if let Some(team) = teams.get_mut(team_index(replay, *from)) {
                    team.hits += 1;
                    team.damage += dealt;
                    if headshot {
                        team.headshots += 1;
                    }
                }
            }
            EventKind::Death { id, killer } => {
                deaths += 1;
                first_death = Some(first_death.map_or(time, |value: f64| value.min(time)));
                if let Some(team) = teams.get_mut(team_index(replay, *id)) {
                    team.deaths += 1;
                }
                let start = first_hit_tick.get(id).copied();
                let ttk = start.map(|start| (event.tick.saturating_sub(start)) as f64 / tick_hz);
                if let Some(value) = ttk {
                    ttk_values.push(value);
                }
                kills.push(KillReport {
                    victim: *id,
                    killer: *killer,
                    tick: event.tick,
                    time_s: time,
                    ttk_s: ttk,
                    distance_m: start.and_then(|tick| distance_at(replay, tick, *killer, *id)),
                });
            }
            EventKind::RoundEnd {
                winner: event_winner,
                reason: event_reason,
            } => {
                winner = *event_winner;
                reason = Some(event_reason.clone());
            }
            _ => {}
        }
    }

    let last = replay.snapshots.last();
    let ticks = last.map_or_else(
        || {
            replay
                .events
                .iter()
                .map(|event| event.tick)
                .max()
                .unwrap_or(0)
        },
        |snapshot| snapshot.tick,
    );
    let duration_s = last.map_or(ticks as f64 / tick_hz, |snapshot| snapshot.time);
    ttk_values.sort_by(f64::total_cmp);

    Report {
        meta: MetaReport {
            name: replay.meta.name.clone(),
            seed: replay.meta.seed,
            map: replay.meta.map_name.clone(),
            config_path: replay.meta.config_path.clone(),
            config_hash: replay.meta.config_hash.clone(),
            replay_version: replay.meta.version,
            core_version: replay.meta.core_version.clone(),
            tick_hz,
        },
        round: RoundReport {
            winner,
            reason,
            ticks,
            duration_s,
        },
        combat: CombatReport {
            shots,
            hits,
            hit_rate: ratio(hits, shots),
            headshots,
            headshot_share: ratio(headshots, hits),
            damage,
            deaths,
            average_ttk_s: mean(&ttk_values),
            median_ttk_s: median(&ttk_values),
            min_ttk_s: ttk_values.first().copied(),
            max_ttk_s: ttk_values.last().copied(),
        },
        timing: TimingReport {
            first_shot_s: first_shot,
            first_hit_s: first_hit,
            first_death_s: first_death,
        },
        teams: teams.drain(..).map(TeamReport::finish).collect(),
        kills,
    }
}

impl TeamReport {
    fn new(team: u8) -> Self {
        Self {
            team,
            shots: 0,
            hits: 0,
            hit_rate: 0.0,
            headshots: 0,
            damage: 0.0,
            deaths: 0,
        }
    }

    fn finish(mut self) -> Self {
        self.hit_rate = ratio(self.hits, self.shots);
        self
    }
}

fn team_index(replay: &Replay, agent: usize) -> usize {
    replay
        .snapshots
        .first()
        .and_then(|snapshot| snapshot.agents.get(agent))
        .map(|agent| agent.state.team as usize)
        .unwrap_or(0)
        .min(1)
}

fn distance_at(replay: &Replay, tick: u64, from: usize, to: usize) -> Option<f64> {
    let snapshot = replay.snapshot(tick)?;
    let a = snapshot.agents.get(from)?;
    let b = snapshot.agents.get(to)?;
    let dx = a.state.pos[0] - b.state.pos[0];
    let dy = a.state.pos[1] - b.state.pos[1];
    let dz = a.state.pos[2] - b.state.pos[2];
    Some((dx * dx + dy * dy + dz * dz).sqrt())
}

fn ratio(part: u32, total: u32) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 / total as f64
    }
}

fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        Some((values[middle - 1] + values[middle]) * 0.5)
    } else {
        Some(values[middle])
    }
}

pub fn save(report: &Report, path: &Path) -> Result<(), String> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create metrics dir: {error}"))?;
    }
    let text = serde_json::to_string_pretty(report)
        .map_err(|error| format!("cannot encode metrics: {error}"))?;
    std::fs::write(path, text).map_err(|error| format!("cannot write metrics: {error}"))
}
