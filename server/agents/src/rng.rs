//! Independent deterministic random streams for agent layers.
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

const AGENT_SALT: u64 = 0x9E37_79B9_7F4A_7C15;
const STREAM_SALT: u64 = 0xD1B5_4A32_D192_ED03;

pub(crate) fn stream(seed: u64, agent: usize, stream: u64) -> ChaCha8Rng {
    let agent = (agent as u64 + 1).wrapping_mul(AGENT_SALT);
    let stream = stream.wrapping_mul(STREAM_SALT);
    ChaCha8Rng::seed_from_u64(seed ^ agent ^ stream)
}

pub(crate) fn gaussian(rng: &mut ChaCha8Rng) -> f64 {
    let first: f64 = rng.random::<f64>().max(1e-12);
    let second: f64 = rng.random::<f64>();
    (-2.0 * first.ln()).sqrt() * (std::f64::consts::TAU * second).cos()
}
