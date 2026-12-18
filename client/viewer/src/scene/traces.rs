//! Shot traces reconstructed from replay events.
use super::ShotTrace;
use sim_contract::MotionProvider;
use sim_core::geom::{forward, resolve_targets, vec3, ShotKind, TargetBody};
use sim_core::protocol::EventKind;
use sim_core::replay::Replay;
use std::collections::BTreeMap;

#[allow(clippy::too_many_arguments)]
pub(super) fn shot_traces(
    replay: &Replay,
    providers: &BTreeMap<String, Box<dyn MotionProvider>>,
    walls: &[sim_core::geom::Wall],
    max_distance_m: f64,
) -> Vec<ShotTrace> {
    let mut traces = Vec::new();
    for event in &replay.events {
        let EventKind::Shot { from } = &event.kind else {
            continue;
        };
        let Some(snapshot) = replay.snapshot(event.tick) else {
            continue;
        };
        let Some(frame) = replay.actions_at(event.tick) else {
            continue;
        };
        let Some(action) = frame.actions.get(*from) else {
            continue;
        };
        let Some(agent) = snapshot.agents.get(*from) else {
            continue;
        };
        let provider = providers
            .get(&agent.character)
            .expect("snapshot character was validated");
        let origin = provider.pose(&agent.motion).muzzle;
        let blocked = replay
            .events_at(event.tick)
            .find_map(|other| match &other.kind {
                EventKind::ShotBlocked { from: shooter, at } if shooter == from => Some(*at),
                _ => None,
            });
        if let Some(at) = blocked {
            traces.push(ShotTrace {
                tick: event.tick,
                agent: *from,
                from: origin,
                to: vec3(at),
                kind: ShotKind::Wall,
            });
            continue;
        }
        let hit_target = replay
            .events_at(event.tick)
            .find_map(|other| match &other.kind {
                EventKind::Hit {
                    from: shooter, to, ..
                } if shooter == from => Some(*to),
                _ => None,
            });
        let targets: Vec<TargetBody> = snapshot
            .agents
            .iter()
            .enumerate()
            .map(|(index, target)| {
                let provider = providers
                    .get(&target.character)
                    .expect("snapshot character was validated");
                let pose = provider.pose(&target.motion);
                let mut body = TargetBody::from_pose(pose);
                body.alive = index != *from && (target.state.alive || Some(index) == hit_target);
                body
            })
            .collect();
        let result = resolve_targets(
            origin,
            forward(action.aim_yaw, action.aim_pitch),
            max_distance_m,
            walls,
            &targets,
            Some(*from),
        );
        traces.push(ShotTrace {
            tick: event.tick,
            agent: *from,
            from: origin,
            to: result.shot.point,
            kind: result.shot.kind,
        });
    }
    traces
}
