//! Fixed generic input script for determinism checks.
use glam::DVec3;
use sim_contract::{HandsState, MotionEvent, MotionEventKind, MotionInput};

pub(super) fn input_for(tick: usize) -> MotionInput {
    let cycle = tick % 240;
    let moving = (cycle / 40).is_multiple_of(2);
    let sprint = moving && (cycle / 80).is_multiple_of(3);
    let crouch = (cycle / 60) % 2 == 1;
    let ads = (cycle / 50).is_multiple_of(2);
    let lean_side = match (cycle / 35) % 3 {
        1 => 1,
        2 => -1,
        _ => 0,
    };
    let lean_amount = if lean_side == 0 { 0.0 } else { 1.0 };
    let aim_yaw = (tick % 360) as f64;
    let aim_pitch = ((tick % 40) as f64 - 20.0) * 0.5;
    let velocity = if moving {
        DVec3::new(0.0, 0.0, if sprint { 5.0 } else { 2.0 })
    } else {
        DVec3::ZERO
    };
    let travelled_m = if moving {
        velocity.length() / 128.0
    } else {
        0.0
    };
    let hands = match (cycle / 20) % 12 {
        5 => HandsState::Reloading { progress: 0.5 },
        7 => HandsState::Healing { progress: 0.5 },
        9 => HandsState::Drone { phase: 1.0 },
        _ => HandsState::Idle,
    };
    MotionInput {
        pos: DVec3::new(0.0, 0.0, (tick as f64) * 0.02),
        velocity,
        aim_yaw_deg: aim_yaw,
        aim_pitch_deg: aim_pitch,
        weapon_yaw_deg: aim_yaw + 2.0,
        weapon_pitch_deg: aim_pitch - 1.0,
        lean_side,
        lean_amount,
        ads_amount: if ads { 1.0 } else { 0.0 },
        crouch_amount: if crouch { 1.0 } else { 0.0 },
        sprinting: sprint,
        ads,
        crouch,
        sneak: crouch && !sprint,
        wants_move: moving,
        travelled_m,
        dt: 1.0 / 128.0,
        alive: true,
        weapon: "ar".to_string(),
        hands,
    }
}

pub(super) fn events_for(tick: usize) -> Vec<MotionEvent> {
    let mut events = Vec::new();
    if tick.is_multiple_of(32) {
        events.push(MotionEvent {
            seq: tick as u64,
            kind: MotionEventKind::Fired,
        });
    }
    if tick.is_multiple_of(180) {
        events.push(MotionEvent {
            seq: tick as u64,
            kind: MotionEventKind::Hit {
                part: "chest".to_string(),
                direction: DVec3::Z,
            },
        });
    }
    events
}
