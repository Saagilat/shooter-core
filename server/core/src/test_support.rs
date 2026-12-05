//! Minimal match loader for core unit tests. It mirrors the bootstrap wiring
//! without depending on `sim-bootstrap`, which would create a test cycle.
use crate::config::{
    read_json, resolve, ArenaConfig, BodyContract, CharacterCatalog, CharacterManifest, WorldConfig,
};
use crate::game::Match;
use sim_animation_placeholder::PlaceholderFactory;
use sim_motion::{MotionProviderFactory, ProviderRequest};
use std::collections::BTreeMap;
use std::path::Path;

pub fn load_match(root: &Path, scenario: &str) -> Result<Match, String> {
    let config: ArenaConfig =
        read_json(&resolve(root, scenario)).map_err(|error| error.to_string())?;
    let world: WorldConfig =
        read_json(&resolve(root, &config.world)).map_err(|error| error.to_string())?;
    let catalog: CharacterCatalog =
        read_json(&resolve(root, &world.characters)).map_err(|error| error.to_string())?;
    let factory = PlaceholderFactory;
    let mut providers = BTreeMap::new();
    for (id, manifest_rel) in &catalog {
        let manifest_path = resolve(root, manifest_rel);
        let manifest: CharacterManifest =
            read_json(&manifest_path).map_err(|error| error.to_string())?;
        let body: BodyContract =
            read_json(&resolve(root, &manifest.body)).map_err(|error| error.to_string())?;
        let package_dir = resolve(root, &manifest.motion.package);
        let config = manifest
            .motion
            .config
            .as_ref()
            .map(|path| package_dir.join(path));
        let provider = factory
            .create(&ProviderRequest {
                character: id.clone(),
                package_dir: &package_dir,
                config: config.as_deref(),
                body: body.collision,
            })
            .map_err(|error| error.to_string())?;
        providers.insert(id.clone(), provider);
    }
    Match::load(root, scenario, providers).map_err(|error| error.to_string())
}
