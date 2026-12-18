# Roadmap

Current work and next steps. No done history: code, tests and git history are the
evidence of what exists.

## In progress

- Motion provider handoff: the contract and provider guide are ready. The next
  step is a real provider implementation and pose checks.

## Planned

- Integrate the real provider and check gait, foot IK, lean, ADS, hands and weapon
  holds through demo replays in the viewer.
- Keep the viewer launcher and demo/scripted-bot generation GUI working.
- Run long bot batches and future training only on the freshly rebuilt release
  CLI.
- Exercise scripted synthetic-agent policies and profile compositions through
  repeatable batch metrics.
- Use own profile parameters and static map geometry in scripted tactics while
  keeping navigation policy-private.

## Parked

- Client-side `PoseDecoder` / `MotionState` transport.
- Client overlay animator and its event stream (`EventFrame`).
- NN and training for balance validation only; not product features.
- Networking and lag compensation.
- Human client loop.
- Replay comparison, heatmaps and tick links.
- More characters, vertical floors and maps.
