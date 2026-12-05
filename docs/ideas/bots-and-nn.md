# Bots and NN (design)

Status: design note. Not implemented in this branch; the code is archived on
`archive/agents-training`. Bots and NN validate balance only and are not product
features; see [`../roadmap.md#parked`](../roadmap.md#parked).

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
    -> PerceivedObservation -> Encoder -> Policy -> Decision
    -> MechanicalLayer -> Controller -> ActionPacket -> core
```

The controller boundary is the same for bots, NN and humans. Humans bypass the
perception and mechanical layers: their own eyes and hands are the model.

## Mechanical layer

The mechanical layer is the synthetic controller's hands. It turns intent into a
motor command and stops a bot or network from playing perfectly.

Included: reaction, aim error, lead error, drift, correction and smoothing, sway
and recoil compensation, trigger discipline and action delay.

Excluded: memory, forgetting, callouts, messaging, damage, hitboxes and world
rules. It never changes the match; it only shapes the packet.

## Perception layer

`PerceptionLayer` is for synthetic controllers only. It may delay delivery, add
recognition or detection delay, miss a detection, add noise to positions, pose
and angles, coarsen sound and estimate velocity from visible frames.

It may not add hidden enemies, enemy hp/ammo/cooldowns, memory or callouts, and it
does not change world rules. Velocity and pose are player-legal when visible;
perception skill decides how precisely the synthetic agent receives them.

## Profiles and compositions

Mechanical and perception profiles share names so controllers can be compared
under the same constraints. A profile is assigned per fighter and bound to a team
slot, so a side swap does not hand the learner profile to the wrong fighter.

One composition per episode is the main sampling mode; an independent profile per
fighter is an option. Capabilities expose the agent's own motor and perception
parameters, never the opponent profile.

## Focus

A policy does not send an exact camera angle. It selects one of a fixed set of
masked focus candidates built from the player-legal observation: hold, world
directions, visible enemy parts, sound cues and the objective.

The mechanical layer turns toward the focus, tracks a world point while it moves,
and keeps the last point when a focused part becomes hidden. It does not
auto-switch targets: only the policy changes focus. Movement remains relative to
the current camera.

## Why NN exists

NN and bots are balance-validation tools. They exercise the core on fixed seeds
and produce TTK, hitrate and winrate. They are not the product and must not shape
the core, contract or client API.

The future game client uses the same player-legal `Observation`; it is not a
training vector.
