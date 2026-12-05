# Motion provider contract

Audience: the author of a motion provider and anyone integrating poses.

A provider owns hit-relevant body animation: gait, foot planting, leg and arm IK,
lean, crouch, ADS, hands, and the resulting `HitPose`. Effects, audio, fingers,
face, cloth and other cosmetics belong to the client-side `OverlayAnimator`; the
core never knows about them.

The provider has a server half (`MotionProvider`) and a read-only half
(`PoseDecoder`). `MotionProvider: PoseDecoder`, so `pose` is implemented once.

## Traits

<!-- contract: shared/contract/src/motion/provider/pose_decoder.rs#PoseDecoder -->
```rust
/// Read-only pose view over a provider-defined `MotionState`.
///
/// This is the client-facing half of a provider. It is pure: the same state
/// must always produce the same pose, without events, dt or mutable caches.
pub trait PoseDecoder: Send + Sync {
    fn pose(&self, state: &MotionState) -> HitPose;
    /// Static hit-body schema for this provider's character. The core validates
    /// it and never reads the provider's package files.
    fn hit_body_spec(&self) -> HitBodySpec;
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/provider/motion_provider.rs#MotionProvider -->
```rust
/// Server-side motion transition service.
///
/// The provider is stateless. Per-agent state lives in `MotionState`, which the
/// core stores and passes to `advance`; one provider instance serves all agents
/// of its character.
/// `advance` is the only mutating operation, and `PoseDecoder::pose` reads the
/// resulting state.
pub trait MotionProvider: PoseDecoder {
    fn initial(&self, input: &MotionInput) -> MotionState;
    /// Advance provider state by one core tick. This is the only method that
    /// mutates `state`; call it once per tick before any `pose` query.
    fn advance(&self, state: &mut MotionState, ctx: &AdvanceContext<'_>);
}
```
<!-- /contract -->

The provider is stateless. The core owns one `MotionState` per agent and passes
it to `advance`; the provider defines the state format but does not store it. One
provider instance is created per character, and all agents of that character
share it. `PoseDecoder` is pure and client-facing. `pose` must return the same
pose for the same state, without events, input or mutable caches.

## State and input

<!-- contract: shared/contract/src/motion/state/motion_state.rs#MotionState -->
```rust
pub struct MotionState {
    pub bytes: Vec<u8>,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/state/motion_input.rs#MotionInput -->
```rust
pub struct MotionInput {
    pub pos: DVec3,
    pub velocity: DVec3,
    pub aim_yaw_deg: f64,
    pub aim_pitch_deg: f64,
    pub weapon_yaw_deg: f64,
    pub weapon_pitch_deg: f64,
    pub lean_side: i8,
    pub lean_amount: f64,
    pub ads_amount: f64,
    pub crouch_amount: f64,
    pub sprinting: bool,
    pub ads: bool,
    pub crouch: bool,
    pub sneak: bool,
    pub wants_move: bool,
    pub travelled_m: f64,
    pub dt: f64,
    pub alive: bool,
    pub weapon: String,
    pub hands: HandsState,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/state/advance_context.rs#AdvanceContext -->
```rust
/// Inputs for one advance call.
pub struct AdvanceContext<'a> {
    pub input: &'a MotionInput,
    pub events: &'a [MotionEvent],
    pub world: &'a dyn MotionWorld,
}
```
<!-- /contract -->

`MotionState` is self-contained: `pose` has no access to `MotionInput` or
`MotionWorld`, so `advance` must store everything needed for the hit pose in
state: root, aim, weapon, stance, hands, gait/foot phases and world-dependent IK
results. One `MotionState` belongs to one agent; the provider instance is shared.

`advance` is called once per agent. Its input and events are that agent's; the
world is shared. `MotionWorld` offers `ground(at)` and
`cast(origin, direction, max_distance, radius_m)`. Radius `0.0` is a ray cast;
a positive radius is a swept sphere. `ground` is O(1) on the current flat maps;
casts scan walls and should be limited.

## Hands



<!-- contract: shared/contract/src/motion/state/hands_state.rs#HandsState -->
```rust
pub enum HandsState {
    #[default]
    Idle,
    Reloading {
        progress: f64,
    },
    Healing {
        progress: f64,
    },
    Drone {
        phase: f64,
    },
}
```
<!-- /contract -->

## Pose

<!-- contract: shared/contract/src/motion/pose/geometry.rs#HitPose -->
```rust
pub struct HitPose {
    /// Camera anchor used for FOV, LOS and sound.
    pub cam: DVec3,
    /// Muzzle anchor where a shot starts.
    pub muzzle: DVec3,
    pub parts: Vec<HitPart>,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/pose/geometry.rs#HitPart -->
```rust
pub struct HitPart {
    pub part_name: PartId,
    pub shape: PartPose,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/pose/geometry.rs#PartPose -->
```rust
pub enum PartPose {
    Capsule(CapsulePose),
    RoundBox(RoundBoxPose),
    Sphere(SpherePose),
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/pose/geometry.rs#CapsulePose -->
```rust
pub struct CapsulePose {
    pub a: DVec3,
    pub b: DVec3,
    pub radius_m: f64,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/pose/geometry.rs#SpherePose -->
```rust
pub struct SpherePose {
    pub center: DVec3,
    pub radius_m: f64,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/pose/geometry.rs#RoundBoxPose -->
```rust
pub struct RoundBoxPose {
    pub center: DVec3,
    pub rotation: DQuat,
    pub half: DVec3,
    pub radius_m: f64,
}
```
<!-- /contract -->

`cam` drives FOV, line of sight and sound; `muzzle` is the shot origin. Pose
parts must match the static hit-body schema, have finite shapes and contain every
part exactly once.

## Hit body

<!-- contract: shared/contract/src/motion/hit_body/schema.rs#HitBodySpec -->
```rust
pub struct HitBodySpec {
    /// Hittable part id -> class and targeting flag. A head is an ordinary part.
    pub parts: BTreeMap<PartId, HitPartSpec>,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/hit_body/schema.rs#HitPartSpec -->
```rust
pub struct HitPartSpec {
    pub damage_class: String,
    /// Whether visibility and targeting expose this part. A joint filler may be
    /// hittable while remaining non-targetable.
    pub targetable: bool,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/hit_body/schema.rs#PartId -->
```rust
pub struct PartId(pub String);
```
<!-- /contract -->

`hit_body_spec` returns the static schema: part ids, damage classes and
`targetable` flags. A head is an ordinary part with `damage_class: "head"`.

## World queries

<!-- contract: shared/contract/src/motion/provider/world.rs#MotionWorld -->
```rust
/// Read-only world queries for ground and occlusion.
///
/// `ground` returns the floor sample under a point; `distance` is the vertical
/// distance to the floor. `cast` returns the first hit along a swept sphere.
/// Radius `0.0` means a plain ray cast.
///
/// For a swept sphere, `WorldHit::point` is the contact point on the surface and
/// `WorldHit::distance` is the centre travel distance before contact.
pub trait MotionWorld: Send + Sync {
    fn ground(&self, at: DVec3) -> WorldHit;
    fn cast(
        &self,
        origin: DVec3,
        direction: DVec3,
        max_distance: f64,
        radius_m: f64,
    ) -> Option<WorldHit>;
}
```
<!-- /contract -->


<!-- contract: shared/contract/src/motion/provider/world_data.rs#WorldHit -->
```rust
pub struct WorldHit {
    pub point: DVec3,
    pub normal: DVec3,
    pub distance: f64,
    pub surface: Surface,
}
```
<!-- /contract -->


<!-- contract: shared/contract/src/motion/provider/world_data.rs#Surface -->
```rust
pub enum Surface {
    Floor,
    Other,
}
```
<!-- /contract -->

## Provider identity and compatibility

<!-- contract: shared/contract/src/motion/provider_meta.rs#ProviderIdentity -->
```rust
pub struct ProviderIdentity {
    #[serde(alias = "provider")]
    pub id: String,
    pub version: u32,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/provider_meta.rs#ProviderCompatibility -->
```rust
pub struct ProviderCompatibility {
    pub protocol_version: u32,
    pub pose_version: u32,
    pub content_hash: String,
    pub providers: BTreeMap<String, ProviderIdentity>,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/provider_meta.rs#MotionProviderFactory -->
```rust
pub trait MotionProviderFactory: Send + Sync {
    fn id(&self) -> &'static str;
    fn version(&self) -> u32;
    fn create(&self, request: &ProviderRequest<'_>) -> Result<Box<dyn MotionProvider>, String>;
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/provider_meta.rs#ProviderRequest -->
```rust
/// Everything a provider may inspect while creating itself.
pub struct ProviderRequest<'a> {
    pub character: String,
    pub package_dir: &'a Path,
    /// Provider-private config path from `character.json.motion.config`,
    /// resolved inside `package_dir`.
    pub config: Option<&'a Path>,
    /// Read-only collision capsule from the core-owned body contract.
    pub body: BodyDimensions,
}
```
<!-- /contract -->

<!-- contract: shared/contract/src/motion/body.rs#BodyDimensions -->
```rust
pub struct BodyDimensions {
    pub radius_m: f64,
    pub height_m: f64,
    /// Collision height at a full crouch; absent for bodies without crouch.
    #[serde(default)]
    pub crouch_height_m: Option<f64>,
}
```
<!-- /contract -->

The provider identity and version are declared in the character manifest and the
factory. `POSE_VERSION`, provider version and content hash form the compatibility
check; a mismatch is an error, not an approximate fallback.

## Transport

`Observation` currently carries `HitPose` for the agent and visible contacts.
`MotionState` stays in the core, replay and snapshots. A future optimization can
send `MotionState` and run `PoseDecoder` on the client; the provider code does not
change, only the versioned transport.

See `docs/guides/provider-guide.md` for the integration checklist.
