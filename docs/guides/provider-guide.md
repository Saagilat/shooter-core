# Provider guide

How to implement a motion provider. The contract itself is
`docs/architecture/contracts/motion-provider.md`; this guide is the practical
walkthrough.

## What you write

One crate under `server/animation-providers/<name>/` with:

- a factory (`MotionProviderFactory`);
- a concrete provider implementing `PoseDecoder` and `MotionProvider`;
- the provider package data under
  `server/animation-providers/<name>/content/<id>/`.

The provider owns hit-body animation: IK, gait, foot plants, lean, crouch, ADS and
hands pose. It does not own effects, audio, fingers, face or cloth; those belong to
the client `OverlayAnimator`. One provider instance is created per character; all
agents of that character share it.

The provider also owns weapon presentation: grip, hands and `muzzle`.
`MotionInput.weapon` selects the weapon; core owns only its balance values. The
provider may keep per-weapon data in its own package, but the contract does not
dictate that layout.

The provider currently lives in this repository. It can move to a separate crate
later without changing the contract.

## Minimal shape

```rust
use sim_contract::{
    AdvanceContext, HitBodySpec, HitPose, MotionInput, MotionProvider, MotionProviderFactory,
    MotionState, PoseDecoder, ProviderRequest,
};

pub struct MyFactory;

impl MotionProviderFactory for MyFactory {
    fn id(&self) -> &'static str { "my-provider" }
    fn version(&self) -> u32 { 1 }
    fn create(&self, request: &ProviderRequest<'_>) -> Result<Box<dyn MotionProvider>, String> {
        Ok(Box::new(MyProvider::load(request)?))
    }
}

struct MyProvider { /* immutable rig/assets */ }

impl PoseDecoder for MyProvider {
    fn pose(&self, state: &MotionState) -> HitPose { /* decode only */ }
    fn hit_body_spec(&self) -> HitBodySpec {
        /* static schema */
    }
}

impl MotionProvider for MyProvider {
    fn initial(&self, input: &MotionInput) -> MotionState { /* new state */ }
    fn advance(&self, state: &mut MotionState, ctx: &AdvanceContext<'_>) {
        /* IK, gait, stance, world queries; write everything pose needs */
    }
}
```

## State checklist

`pose` gets only `MotionState`. It has no input, events or world. Put in state:

- root position and orientation;
- aim and weapon angles;
- lean, crouch, ADS, hands state;
- gait phase, foot plants, clip/IK state;
- any world-dependent IK result.

Write a state struct, serialize it into `MotionState.bytes`, and keep
`MotionState.character` set to the character id.

## World queries

`AdvanceContext.world` is a shared read-only interface:

- `ground(at)` — floor sample under a point; O(1) on the flat maps;
- `cast(origin, direction, max_distance, radius_m)` — first hit along a ray
  (`radius_m = 0.0`) or swept sphere (`radius_m > 0.0`).

Use `ground(foot_target)` for foot IK. Use `cast` only when walls matter; it scans
the wall set.

## Package and manifest

```text
content/characters/<id>/character.json
server/animation-providers/<name>/content/<id>/
  hitboxes3d.json
  ...your files...
```

In `character.json`:

```json
"motion": {
  "provider": "my-provider",
  "version": 1,
  "package": "server/animation-providers/my-provider/content/humanoid",
  "config": "config.json"
}
```

`package` is resolved from the repository root. `config` is optional and relative
to `package`. The factory version must match `motion.version`.

## Registration

Add the crate to the root workspace and its dependency to `sim-bootstrap`.
Register the factory in `sim-bootstrap`'s `default_registry()`.

## Acceptance

```bash
sim-cli character validate
sim-cli motion-check <character>
sim-cli demo --script content/demos/basic.json
sim-cli replay var/replays/demo.replay --verify
tools/viewer-smoke.sh
```

`motion-check` uses a flat world. Use a demo and the viewer for map-dependent foot
IK and visual checks.

## Common mistakes

- `pose` reads input/world: it cannot; bake everything into `MotionState`.
- state misses root/aim/stance: pose will be wrong or stale.
- pose misses a part or renames it: `validate_pose` rejects it.
- head is special-cased: it is an ordinary `damage_class: "head"` part.
- effects/fingers/face in the provider: they belong to the client overlay.
- provider version differs from the manifest: bootstrap rejects it.
- random or wall-clock animation: determinism breaks.
