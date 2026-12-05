# Game rules

Rules reference. Numbers live in `server/core/configs` and scenario files; this
document explains meaning, boundaries and invariants only.

## Movement

Input: `forward`, `right`, `sprint`, `sneak`, `crouch`, `ads`.

| Mode | Meaning |
|---|---|
| walk forward | normal speed |
| strafe | slower than walking |
| backward | slower still |
| sprint | forward only, no ADS, no strafe, stands up |
| sneak | slow and silent, incompatible with sprint |
| crouch | shorter silhouette, slower and quieter, stacks with sneak |
| ADS | reduces speed |

Rules:

- diagonals are normalized;
- acceleration and braking are non-linear;
- sprint is not allowed backward, sideways or diagonally;
- ADS is not allowed while sprinting;
- leaning reduces speed;
- hands busy with a heal block sprint;
- movement is relative to the current camera, not to the focus.

Crouch is a held flag. It interpolates over the stance timing, lowers the body,
keeps the feet planted and requires headroom to stand. Collision height comes
from the body contract; camera and hitbox pose come from the provider. Sprint stands
the agent up. Lean works while crouched and reduces sway.

Gait, foot plants, body yaw and the pose are provider concerns, not core rules.
Config: `server/core/configs/movement.json`.

## ADS

ADS changes several things at once:

- reduces movement speed;
- does not add intrinsic dispersion; weapons have none;
- reduces mechanical aim error;
- stiffens weapon follow so the barrel locks to the camera;
- reduces sway and recoil using weapon and sight multipliers;
- raises the weapon and aligns the camera over the sight during ADS;
- tilts the head and neck to the stock and pulls the hands to the grips;
- narrows the camera FOV by the sight's `fov_scale`; the drone feed keeps the base
  FOV.

Core FOV comes from `rules.json`; the FPS viewer camera has its own setting.
`ads_amount` is written to the snapshot and drives camera, weapon and FOV
interpolation. A shot in ADS starts from the `muzzle` of the ADS pose; the barrel
check does not use `cam`.

## Sights

Sights are per-weapon attachments in `server/core/configs/sights.json`. Each has
a zoom/FOV scale, ADS time, sway and recoil multipliers. The scenario selects one
sight, and the choice is part of the config hash. `SelfView.zoom` feeds
zoom-aware turn in the mechanical layer. ADS is an action, not just aiming with
the mouse.

## Lean

Lean tilts the camera and the barrel to the side.

State: side, entry progress and exit progress.

Rules:

- entry and exit take time;
- the upper chain, legs and feet are posed by the animation provider;
- the camera uses `HitPose.cam`; a shot starts from `HitPose.muzzle`;
- a head is an ordinary part with `damage_class: "head"`;
- lean changes camera height, head position, visibility and silhouette;
- firing while leaning is allowed;
- the viewer applies its own camera roll; that is presentation only.

## Shooting

Fire is a manual controller action: `fire`.

Shot order:

1. Check cooldown, ammo, reload, busy hands and drone feed.
2. Take the weapon direction: camera follow plus sway and recoil.
3. Cast a ray from the muzzle along that direction.
4. Find the nearest body on the line.
5. Classify the hit part and its damage class.
6. Apply damage, shield, burst and HP.
7. Add the next recoil step for the following shots.
8. Record the event and the shot in the replay.

Rules:

- fire only with a live weapon;
- firing in the drone feed is blocked when the config says so;
- an empty magazine starts a reload;
- a teammate on the line takes damage and blocks the enemy;
- friendly fire is always on; there is no point-blank exception.

## Weapons and recoil

Shared parameters: base damage, damage-class multipliers with a default fallback,
RPM, magazine, reload, falloff, sway scale, recoil pattern, recovery and the ADS
recoil multiplier. Weapon types are AR, SMG and pistol; the exact set lives in
`weapons.json`.

- there is no intrinsic dispersion;
- weapon aim is camera follow plus sway and recoil; the shot ray starts at the
  muzzle;
- follow lags the camera in hip and stiffens in ADS;
- sway is seeded slow breathing plus fast tremor, scaled by weapon, ADS and
  movement; standing still still has sway;
- recoil is a fixed yaw/pitch sequence per weapon; ADS scales it;
- recovery waits, then decays; the pattern resets after its reset time;
- falloff is piecewise linear by distance and scales base damage before shield;
- the damage-class multiplier applies to HP overflow after shield absorption.

Config: `server/core/configs/weapons.json` and `rules.json`.

## Hands

One hands slot covers reload, heal and drone cast.

- the latest valid request wins; a repeat is ignored, an invalid request does
  not cancel the current action;
- per-tick priority: heal, then reload, then drone;
- reload and drone allow ADS and sprint; healing blocks both but does not slow
  walk or strafe;
- instant and burst charges are spent on completion; stream spends its pool over
  time; drone cost is charged when the feed activates;
- damage does not interrupt; an active drone feed does not occupy the hands.

## Reload

Manual via `reload`, automatic on an empty magazine. It takes time, blocks fire
while running, and follows the hands priority.

## Shield

- shield absorbs base damage first; the head multiplier applies only to the
  overflow that reaches HP;
- shield regenerates after a delay without damage, up to the base value;
  overcharge above the base does not regenerate;
- burst is a separate temporary pool: damage order is shield, then burst, then
  HP; shield and burst take base damage.

Config: `server/core/configs/rules.json`, `heals.json`.

## Heals

Three types: instant, stream and shield burst.

- heals occupy the hands;
- instant and stream restore HP, up to maximum;
- burst grants a temporary separate pool and does not heal HP; a second burst
  replaces the layer and refreshes its timer;
- instant and burst charges are spent when the heal applies, not when it starts.

Config: `server/core/configs/heals.json`.

## Drone

- hovers around the fighter with an offset;
- has a charge pool;
- casting takes time and occupies the hands;
- the pool cost is charged when the feed activates;
- firing in the feed is blocked by config;
- gives a view from an offset point;
- is audible and visible.

The offset, height and view are three-dimensional. Config:
`server/core/configs/drone.json`.

## Sound and noise

Sound is 3D: azimuth sector, world-relative elevation, distance and through-wall
attenuation. Sneak is silent; crouch is quieter than walk. A cue is an estimate,
not an exact position. Perception delay, memory and forgetting belong to the
controller layer, not the core. Config: `server/core/configs/sound.json`.

## Hitboxes

Every hit part is an ordinary capsule, rounded box or sphere. A head is a sphere
part with `damage_class: "head"`, not a special core shape. Joint fillers are
ordinary sphere parts with `targetable: false`: they block shots but do not
appear in the observation or targeting. Part names, shapes, classes and
targetability come from the character package's hit-body data.

Rules:

- the hitbox does not depend on client animation frames; the provider returns
  posed parts and the core resolves against them;
- the core resolves a hit to a named part, maps it to the character's damage
  class and asks the weapon for that class multiplier;
- a headshot is a hit on a part whose damage class is `head`;
- partial cover hides part of the silhouette;
- a ray does not pass through a wall.

## Visibility and targeting

Each contact exposes its parts with a visible fraction and an aim point. A part
is visible when a sample passes FOV and line of sight; hidden parts have
fraction `0`. `head`/`body` are visible centroids; `auto` is the most visible
part. Peeking limbs are targetable. This is a controller-side projection over
the player-legal observation; the core observation stays lean.

## Round and objective

Active modes live in `content/scenarios/`.

- `charge_zone_shrink`: win by elimination or by holding a full shield inside a
  charge zone; the zone later shrinks and damages agents outside it. Values come
  from the scenario.
- `objective_timer`: win by point hold or timer; kept for tests and comparison.

A round ends by elimination, objective, timer or draw. Reward shaping is part of
`sim-env`, not a core rule.

## Invariants

The core must preserve these; tests cover them where implemented:

- a ray does not pass through a wall;
- aiming at the chest does not produce a headshot;
- aiming above the head does not hit;
- damage is never negative and shield never goes below zero;
- nobody can be killed through cover;
- a teammate on the line takes damage;
- a headshot does not kill through a full shield;
- TTK is never below the theoretical minimum.
