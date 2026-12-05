//! Deterministic motion-provider check with a fixed generic input script.
mod hash;
mod script;

use hash::*;
use script::{events_for, input_for};
use sim_bootstrap::FlatWorld;
use sim_contract::HitBodySpec;
use sim_contract::MotionProvider;
use sim_core::config::validate_pose;
use std::path::Path;

pub fn run(root: &Path, args: &[String]) -> Result<(), String> {
    let character = args.get(2).ok_or_else(|| {
        "usage: sim-cli motion-check <character> [--ticks N] [--expect HEX]".to_string()
    })?;
    let mut ticks = 240usize;
    let mut expect = None;
    let mut index = 3;
    while index < args.len() {
        match args[index].as_str() {
            "--ticks" => {
                index += 1;
                ticks = args
                    .get(index)
                    .ok_or_else(|| "--ticks needs a value".to_string())?
                    .parse()
                    .map_err(|error| format!("invalid --ticks: {error}"))?;
            }
            "--expect" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "--expect needs a value".to_string())?;
                expect = Some(
                    u64::from_str_radix(value.trim_start_matches("0x"), 16)
                        .map_err(|error| format!("invalid --expect: {error}"))?,
                );
            }
            other => return Err(format!("unknown motion-check option {other}")),
        }
        index += 1;
    }

    let provider = sim_bootstrap::provider_for_character(root, character)?;
    let spec = sim_bootstrap::hit_body_for(root, character)?;
    let parts = spec;

    let first = run_once(provider.as_ref(), character, &parts, ticks)?;
    let second = run_once(provider.as_ref(), character, &parts, ticks)?;
    if first != second {
        return Err(format!(
            "motion is not deterministic: {first:016x} != {second:016x}"
        ));
    }
    if let Some(expected) = expect {
        if expected != first {
            return Err(format!(
                "motion hash {first:016x} != expected {expected:016x}"
            ));
        }
    }
    println!("motion-check: {character}, ticks {ticks}, hash {first:016x}");
    Ok(())
}

fn run_once(
    provider: &dyn MotionProvider,
    id: &str,
    parts: &HitBodySpec,
    ticks: usize,
) -> Result<u64, String> {
    let mut state = provider.initial(&input_for(0));
    let world = FlatWorld;
    let mut hash = FNV_OFFSET;
    hash_u32(&mut hash, sim_contract::POSE_VERSION);
    hash_str(&mut hash, id);
    for tick in 0..ticks {
        let input = input_for(tick);
        let events = events_for(tick);
        let ctx = sim_contract::AdvanceContext {
            input: &input,
            events: &events,
            world: &world,
        };
        provider.advance(&mut state, &ctx);
        let frame = provider.pose(&state);
        validate_pose(&frame, parts).map_err(|error| format!("tick {tick}: {error}"))?;
        hash_bytes(&mut hash, &state.bytes);
        hash_frame(&mut hash, &frame);
        hash_u64(&mut hash, tick as u64);
    }
    Ok(hash)
}
