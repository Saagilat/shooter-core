# Content

**Project rule: data lives with its owner.**

- `content/` — content packages and game data shared by tools;
- `server/core/configs` — world, rules and body contracts;
- `client/viewer/configs` — viewer settings;
- `server/animation-providers/<provider>/content` — provider-owned packages:
  hitboxes, rigs and provider configs.

Code stores no balance numbers. Changing a rule is a JSON edit without touching
code or rebuilding.

## `server/core/configs` — world and rules

| File | Configures |
|---|---|
| `world.json` | manifest of paths to the character catalog, rules/weapons/sights/movement/heals/drone/sound |
| `rules.json` | core FOV (`fov_deg`), HP, shield regen, burst, friendly fire, weapon follow, sway, recoil reset, movement-penalty and crouch-sway inputs |
| `weapons.json` | base damage, per-damage-class multipliers with a weapon-wide `default_multiplier`, RPM, magazine, reload, falloff, sway scale, recoil pattern, ADS recoil, compatible `sights` |
| `sights.json` | iron/1x/2x: `fov_scale`, `ads_time_s`, sway and recoil multipliers |
| `movement.json` | exponential acceleration, direction speeds, ADS speed, crouch `stance` timing and speed, idle speed and lean timing |
| `sound.json` | 16 azimuth sectors, 3 elevation bands, radii including crouch, attenuation through walls |
| `heals.json` | instant, stream and burst heals: charges, time, HP and shield |
| `drone.json` | drone cast, pool, regen, feed, carry |
| `bodies/<type>.json` | body contract: `capabilities`, collision (`height_m`, optional `crouch_height_m`) and barrel length |

## Content packages

| File | Configures |
|---|---|
| `content/characters.json` | catalog: character id to content package manifest |
| `content/characters/<id>/character.json` | manifest: `body` file and `motion.provider`/`version`/`package`/`config` |
| `server/animation-providers/<provider>/content/<id>/hitboxes3d.json` | provider-owned hit geometry: joint skeleton, parts with `damage_class`/`targetable`, joint balls and right-shoulder weapon |
| `content/maps/*.json` | `Map3d`: walls, spawns and slots |
| `content/scenarios/*.json` | match preset: map, world, weapon, sight, objective, victory, seed, `tick_hz` |
| `content/ranges/*.json` | shooting scenarios for `sim-cli range` |
| `content/demos/*.json` | scripted action timelines for `sim-cli demo` |

Validate every package with `sim-cli character validate`.

## Other layers

| File | Configures |
|---|---|
| `client/viewer/configs/viewer.json` | viewer window, camera, HUD and playback settings |
| `server/agents/configs/*.json` | synthetic-agent perception, policy and mechanical profiles |

## Editing rules

1. Numbers change only in the owning config. If code needs a number, it loads it.
2. Every new field is validated by the loader: a missing field is an error, not
   a silent default, and an unknown field is rejected.
3. A config contains data only, no logic. Docs do not duplicate numbers: the JSON
   is the source.
4. Animation-provider configs stay with the provider; the core never reads them.
