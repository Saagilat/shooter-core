# Content contract

Audience: anyone adding a character, map, scenario or provider package.

Content is data, not code. The schema types live in
the top-level `sim_contract` schema modules; the core validates loaded values. The catalog and
manifests select files. Config ownership is listed in `content/README.md`.

## Character catalog and manifest

`content/characters.json` maps a character id to its package manifest.

```json
{
  "humanoid": "content/characters/humanoid/character.json"
}
```

`content/characters/<id>/character.json` selects the body contract and motion
provider:

```json
{
  "body": "server/core/configs/bodies/humanoid.json",
  "motion": {
    "provider": "placeholder",
    "version": 1,
    "package": "server/animation-providers/placeholder/content/humanoid"
  }
}
```

`motion.package` is the provider package directory, resolved from the repository
root. `motion.config` is an optional provider-private path inside that package.
The provider version must match the factory version.

## Body contract

`server/core/configs/bodies/<type>.json` is core-owned. It defines capabilities,
collision height, optional crouch height and barrel length for a body type. A
character manifest references the file directly with `body`.

## Provider package

```text
server/animation-providers/<provider>/content/<id>/
  hitboxes3d.json
  ...provider-owned files...
```

The provider owns the hit-body schema and any provider-specific config. The core
never reads these files; it receives `HitBodySpec` and `HitPose` through the
motion contract. `character.json.motion.package` points at this directory.

## Scenario, range and demo

- `content/scenarios/*.json` selects map, world, weapon, sight, objective, seed
  and `tick_hz`;
- `content/ranges/*.json` selects a shooting range;
- `content/demos/*.json` is a scripted action timeline for `sim-cli demo`.

A demo applies its actions directly: run, strafe, lean, crouch, ADS, fire,
reload, heal, drone. There is no controller and no observation loop, so a demo is
a deterministic way to check the core and a motion provider.

```bash
sim-cli demo --script content/demos/basic.json --seed 1 --out var/replays/demo.replay
```

The viewer launcher's **Generate replay** page runs either this demo command or
single-round `sim-cli bots` generation, saves under `var/replays/` and opens the
result. Scripted bots observe, decide and execute through the synthetic-agent
pipeline; they are not demos.

All files are validated by the loaders. A missing field is an error, not a
silent default.
