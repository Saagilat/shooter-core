//! Provider construction, body validation and load-time pose checks.
use sim_animation_placeholder::PlaceholderFactory;
use sim_contract::{HitPose, MotionInput, MotionProvider, MotionProviderFactory, ProviderRequest};
use sim_core::config::{
    read_json, resolve, validate_body, validate_pose, ArenaConfig, BodyContract, CharacterCatalog,
    CharacterManifest, RangeConfig, WorldConfig,
};
use sim_motion::ProviderRegistry;
use std::collections::BTreeMap;
use std::path::Path;

pub fn default_registry() -> ProviderRegistry {
    let mut registry = ProviderRegistry::default();
    registry.register(Box::new(PlaceholderFactory) as Box<dyn MotionProviderFactory>);
    registry
}

pub fn provider_for(
    root: &Path,
    scenario: &str,
) -> Result<BTreeMap<String, Box<dyn MotionProvider>>, String> {
    provider_for_with_registry(root, scenario, default_registry())
}

pub(super) fn sample_pose(
    provider: &dyn MotionProvider,
    pos: glam::DVec3,
    yaw_deg: f64,
) -> Result<HitPose, String> {
    let input = MotionInput {
        pos,
        velocity: glam::DVec3::ZERO,
        aim_yaw_deg: yaw_deg,
        aim_pitch_deg: 0.0,
        weapon_yaw_deg: yaw_deg,
        weapon_pitch_deg: 0.0,
        lean_side: 0,
        lean_amount: 0.0,
        ads_amount: 0.0,
        crouch_amount: 0.0,
        sprinting: false,
        ads: false,
        crouch: false,
        sneak: false,
        wants_move: false,
        travelled_m: 0.0,
        dt: 0.0,
        alive: true,
        weapon: "ar".to_string(),
        hands: sim_contract::HandsState::Idle,
    };
    let state = provider.initial(&input);
    Ok(provider.pose(&state))
}

pub(super) fn validate_provider_pose(
    provider: &dyn MotionProvider,
    character: &str,
) -> Result<(), String> {
    let parts = provider.hit_body_spec();
    let pose = sample_pose(provider, glam::DVec3::ZERO, 0.0)?;
    validate_pose(&pose, &parts).map_err(|error| format!("{character}: {error}"))
}

pub fn provider_for_with_registry(
    root: &Path,
    scenario: &str,
    registry: ProviderRegistry,
) -> Result<BTreeMap<String, Box<dyn MotionProvider>>, String> {
    let config: ArenaConfig =
        read_json(&resolve(root, scenario)).map_err(|error| error.to_string())?;
    let world: WorldConfig =
        read_json(&resolve(root, &config.world)).map_err(|error| error.to_string())?;
    let catalog: CharacterCatalog =
        read_json(&resolve(root, &world.characters)).map_err(|error| error.to_string())?;
    let mut providers = BTreeMap::new();
    for (id, manifest_rel) in &catalog {
        let manifest_path = resolve(root, manifest_rel);
        let manifest: CharacterManifest =
            read_json(&manifest_path).map_err(|error| error.to_string())?;
        let body = body_for_manifest(root, &manifest)?;
        let provider = create_provider(root, id, &manifest, &body, &registry)?;
        validate_provider_pose(provider.as_ref(), id)?;
        providers.insert(id.clone(), provider);
    }
    Ok(providers)
}

pub fn provider_for_range(root: &Path, scenario: &str) -> Result<Box<dyn MotionProvider>, String> {
    let config: RangeConfig =
        read_json(&resolve(root, scenario)).map_err(|error| error.to_string())?;
    let catalog: CharacterCatalog =
        read_json(&resolve(root, "content/characters.json")).map_err(|error| error.to_string())?;
    let manifest_rel = catalog
        .get(&config.character)
        .or_else(|| catalog.values().next())
        .ok_or_else(|| "character catalog is empty".to_string())?;
    let manifest_path = resolve(root, manifest_rel);
    let manifest: CharacterManifest =
        read_json(&manifest_path).map_err(|error| error.to_string())?;
    let body = body_for_manifest(root, &manifest)?;
    let provider = create_provider(
        root,
        &config.character,
        &manifest,
        &body,
        &default_registry(),
    )?;
    validate_provider_pose(provider.as_ref(), &config.character)?;
    Ok(provider)
}

pub(super) fn body_for_manifest(
    root: &Path,
    manifest: &CharacterManifest,
) -> Result<BodyContract, String> {
    let path = resolve(root, &manifest.body);
    let body: BodyContract = read_json(&path).map_err(|error| error.to_string())?;
    validate_body(&body, &path).map_err(|error| error.to_string())?;
    Ok(body)
}

pub(super) fn create_provider(
    root: &Path,
    character: &str,
    manifest: &CharacterManifest,
    body: &BodyContract,
    registry: &ProviderRegistry,
) -> Result<Box<dyn MotionProvider>, String> {
    let factory = registry
        .factory(&manifest.motion.identity.id)
        .ok_or_else(|| format!("unknown motion provider {}", manifest.motion.identity.id))?;
    if factory.version() != manifest.motion.identity.version {
        return Err(format!(
            "provider {} version {} != manifest version {}",
            manifest.motion.identity.id,
            factory.version(),
            manifest.motion.identity.version
        ));
    }
    let package_dir = resolve(root, &manifest.motion.package);
    if !package_dir.is_dir() {
        return Err(format!(
            "{}: missing provider package {}",
            character,
            package_dir.display()
        ));
    }
    let config = manifest
        .motion
        .config
        .as_ref()
        .map(|path| package_dir.join(path));
    if let Some(path) = &config {
        if !path.is_file() {
            return Err(format!(
                "{}: missing provider config {}",
                character,
                path.display()
            ));
        }
    }
    factory
        .create(&ProviderRequest {
            character: character.to_string(),
            package_dir: &package_dir,
            config: config.as_deref(),
            body: body.collision,
        })
        .map_err(|error| format!("{character}: {error}"))
}
