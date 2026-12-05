//! Content loading and the public match/range loaders.
use super::runtime::{
    body_for_manifest, create_provider, default_registry, provider_for, provider_for_range,
    provider_for_with_registry, sample_pose, validate_provider_pose,
};
use sim_contract::{HitBodySpec, HitPose, MotionProvider};
use sim_core::config::{
    read_json, resolve, validate_hit_body_spec, CharacterCatalog, CharacterManifest,
};
use sim_core::game::Match;
use sim_motion::ProviderRegistry;
use std::path::Path;

pub fn validate_characters(root: &Path) -> Result<Vec<String>, String> {
    let catalog: CharacterCatalog =
        read_json(&resolve(root, "content/characters.json")).map_err(|error| error.to_string())?;
    let registry = default_registry();
    let mut ids = Vec::new();
    for (id, manifest_rel) in &catalog {
        let manifest_path = resolve(root, manifest_rel);
        let manifest: CharacterManifest =
            read_json(&manifest_path).map_err(|error| error.to_string())?;
        let body = body_for_manifest(root, &manifest)?;
        let provider = create_provider(root, id, &manifest, &body, &registry)?;
        let spec = provider.hit_body_spec();
        validate_hit_body_spec(&spec, &manifest_path).map_err(|error| error.to_string())?;
        validate_provider_pose(provider.as_ref(), id)?;
        ids.push(id.clone());
    }
    Ok(ids)
}

pub fn provider_for_character(
    root: &Path,
    character: &str,
) -> Result<Box<dyn MotionProvider>, String> {
    let catalog: CharacterCatalog =
        read_json(&resolve(root, "content/characters.json")).map_err(|error| error.to_string())?;
    let manifest_rel = catalog
        .get(character)
        .ok_or_else(|| format!("unknown character {character}"))?;
    let manifest_path = resolve(root, manifest_rel);
    let manifest: CharacterManifest =
        read_json(&manifest_path).map_err(|error| error.to_string())?;
    let body = body_for_manifest(root, &manifest)?;
    create_provider(root, character, &manifest, &body, &default_registry())
}

pub fn hit_body_for(root: &Path, character: &str) -> Result<HitBodySpec, String> {
    Ok(provider_for_character(root, character)?.hit_body_spec())
}

pub fn rest_hit(
    root: &Path,
    character: &str,
    pos: glam::DVec3,
    yaw_deg: f64,
) -> Result<HitPose, String> {
    let provider = provider_for_character(root, character)?;
    sample_pose(provider.as_ref(), pos, yaw_deg)
}

/// Load a shooting range with the default provider registry.
pub fn load_range(root: &Path, scenario: &str) -> Result<sim_core::range::Range, String> {
    let provider = provider_for_range(root, scenario)?;
    sim_core::range::Range::load(root, scenario, provider).map_err(|error| error.to_string())
}

/// Load a match with the default provider registry.
pub fn load_match(root: &Path, scenario: &str) -> Result<Match, String> {
    load_match_with_registry(root, scenario, default_registry())
}

pub fn load_match_with_registry(
    root: &Path,
    scenario: &str,
    registry: ProviderRegistry,
) -> Result<Match, String> {
    let provider = provider_for_with_registry(root, scenario, registry)?;
    Match::load(root, scenario, provider).map_err(|error| error.to_string())
}

pub fn verify_replay(
    replay: &sim_core::replay::Replay,
    root: &Path,
) -> Result<sim_core::replay::VerifyReport, sim_core::replay::ReplayError> {
    let provider = provider_for(root, &replay.meta.config_path)
        .map_err(sim_core::replay::ReplayError::Malformed)?;
    replay.verify(root, provider)
}
