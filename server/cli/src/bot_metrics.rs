//! Aggregate metrics for deterministic synthetic-agent matches.
use crate::metrics::Report;
use std::path::Path;

#[derive(Debug, serde::Serialize)]
pub struct BatchReport {
    pub scenario: String,
    pub profile: String,
    pub first_seed: u64,
    pub rounds: u32,
    pub completed: u32,
    pub unfinished: u32,
    pub timeouts: u32,
    pub draws: u32,
    pub wins: [u32; 2],
    pub win_rate: [f64; 2],
    pub shots: u32,
    pub hits: u32,
    pub hit_rate: f64,
    pub headshots: u32,
    pub headshot_share: f64,
    pub damage: f64,
    pub deaths: u32,
    pub average_ttk_s: Option<f64>,
    pub median_ttk_s: Option<f64>,
    #[serde(skip)]
    ttk_values: Vec<f64>,
}

impl BatchReport {
    pub fn new(scenario: &str, profile: &str, first_seed: u64) -> Self {
        Self {
            scenario: scenario.to_string(),
            profile: profile.to_string(),
            first_seed,
            rounds: 0,
            completed: 0,
            unfinished: 0,
            timeouts: 0,
            draws: 0,
            wins: [0, 0],
            win_rate: [0.0, 0.0],
            shots: 0,
            hits: 0,
            hit_rate: 0.0,
            headshots: 0,
            headshot_share: 0.0,
            damage: 0.0,
            deaths: 0,
            average_ttk_s: None,
            median_ttk_s: None,
            ttk_values: Vec::new(),
        }
    }

    pub fn add(&mut self, report: &Report) {
        self.rounds += 1;
        if report.round.reason.is_some() {
            self.completed += 1;
            if report.round.reason.as_deref() == Some("timer") {
                self.timeouts += 1;
            }
            match report.round.winner {
                Some(0) => self.wins[0] += 1,
                Some(1) => self.wins[1] += 1,
                _ => self.draws += 1,
            }
        } else {
            self.unfinished += 1;
        }
        self.shots += report.combat.shots;
        self.hits += report.combat.hits;
        self.headshots += report.combat.headshots;
        self.damage += report.combat.damage;
        self.deaths += report.combat.deaths;
        self.ttk_values
            .extend(report.kills.iter().filter_map(|kill| kill.ttk_s));
    }

    pub fn finish(&mut self) {
        self.hit_rate = ratio(self.hits, self.shots);
        self.headshot_share = ratio(self.headshots, self.hits);
        if self.completed > 0 {
            self.win_rate = [
                self.wins[0] as f64 / self.completed as f64,
                self.wins[1] as f64 / self.completed as f64,
            ];
        }
        self.ttk_values.sort_by(f64::total_cmp);
        self.average_ttk_s = mean(&self.ttk_values);
        self.median_ttk_s = median(&self.ttk_values);
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| format!("cannot encode batch report: {error}"))?;
        std::fs::write(path, text)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }
}

fn ratio(part: u32, total: u32) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 / total as f64
    }
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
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
