# Bots and NN

The scripted synthetic-agent stack lives in `server/agents`; see the
[agent contract](../architecture/contracts/synthetic-agents.md) and
[`../guides/agent-guide.md`](../guides/agent-guide.md). The viewer launcher can
generate and open single-round bot replays. Encoder, NN and training
remain parked, with the old code archived on `archive/agents-training`. Bots and
NN validate balance only and are not product features.

`Controller` itself is thin: it turns a `MotorCommand` into an `ActionPacket`.
This document is about the stack around it — perception, policy decision,
mechanical execution, profiles and focus. The motion/provider contract is in
`docs/architecture/contracts/motion-provider.md`.

## Boundary

`WorldState` never leaves the core. A controller receives a player-legal
`Observation` and returns an `ActionPacket`. The packet is a request; the core
validates it and changes state.

Only `Observation` leaves the core for controllers and the future client.
Training-only data never enters the core or contract.

## Pipeline

```text
Observation (HUD, contacts, HitPose)
    -> PerceptionLayer (synthetic only)
    -> SyntheticObservation (+ own profile values by value) + static MapGeometry
       -> ScriptedPolicy ----------+
       -> Encoder -> NN Policy ---+-> Decision
    -> MechanicalLayer -> Controller -> ActionPacket -> core
```

The controller boundary is the same for bots, NN and humans. Humans bypass the
perception and mechanical layers: their own eyes and hands are the model.

## Mechanical layer

The mechanical layer is the synthetic controller's hands. It turns intent into a
motor command and stops a bot or network from playing perfectly.

The current mechanical profile covers decision rate, action delay, aim error,
correction and smoothing, observed weapon-offset compensation and trigger
discipline. Actions are held between decisions. The design also allows reaction,
lead error, drift, and separate sway/recoil compensation.

Excluded: memory, forgetting, callouts, messaging, damage, hitboxes and world
rules. It never changes the match; it only shapes the packet.

## Perception layer

`PerceptionLayer` is for synthetic controllers only. The current profile covers
detection delay, missed detections, and position/pose/angle noise. The design also
allows delivery delay, coarsened sound and velocity estimates from visible frames.

It may not add hidden enemies, enemy hp/ammo/cooldowns, memory or callouts, and it
does not change world rules. Velocity and pose are player-legal when visible;
perception skill decides how precisely the synthetic agent receives them.

## Profiles and compositions

Mechanical and perception settings share one named agent profile so controllers
can be compared under the same constraints. Layers own their active profiles;
pipeline assembly copies those values into `SyntheticObservation`. The policy sees
the configured error distributions, never the actual sampled aim bias, noise
offset or a missed-contact event. Controlled replacement is validated at runtime,
while file hot reload is not implicit. The CLI currently applies one selected
profile to every fighter and derives independent layer streams from the stable
roster index. Per-fighter compositions remain an extension: bind each profile to a
team slot so a side swap cannot hand it to the wrong fighter.

Policies also receive `MapGeometry`: the static map name, floor and walls loaded
from the same asset as core. It deliberately omits navmeshes, waypoints and cover
annotations. Scripted policies and NN own any pathfinding or spatial reasoning; the
shared interface does not prescribe a navigation model. Dynamic positions and
visibility still come only through synthetic observation.

The policy sees its own motor and perception parameters, never the opponent
profile.

## Focus

A policy does not send an exact camera angle. It returns a `Decision` containing a
perceived contact or world-point focus. The scripted policy selects the nearest
synthetic-observed enemy and its chest centroid, falling back to objective movement
without a target. Masked fixed focus candidates for NN remain a later extension.

The mechanical layer turns toward the focus and tracks its perceived point while
it moves. It does not auto-switch targets: only the policy changes focus. Movement
remains relative to the current camera.

## Why NN exists

NN and bots are balance-validation tools. They exercise the core on fixed seeds
and produce TTK, hitrate and winrate. They are not the product and must not shape
the core, contract or client API.

The future game client uses the same player-legal `Observation`; it is not a
training vector.
