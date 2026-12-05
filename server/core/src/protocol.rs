//! Wire-format structs shared by the core, controllers and future clients.
pub use sim_contract::gameplay::*;

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub winner: Option<u8>,
    pub reason: &'static str,
    pub duration: f64,
    pub ticks: u64,
    pub events: Vec<Event>,
    pub shots: u32,
    pub hits: u32,
    pub deaths: u32,
}
