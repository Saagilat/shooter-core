//! Shared fixtures for synthetic-agent unit tests.
use crate::{AgentProfile, MapGeometry, MechanicalProfile, PerceptionProfile, PolicyProfile};
use sim_contract::{
    CapsulePose, ContactView, HitPart, HitPose, ObjectiveView, PartPose, PrivateAgentState,
    SelfView,
};
use std::sync::Arc;

pub(crate) fn profile() -> AgentProfile {
    AgentProfile {
        name: "test".to_string(),
        perception: PerceptionProfile {
            detection_delay_s: 0.0,
            miss_probability: 0.0,
            position_noise_m: 0.0,
            angle_noise_deg: 0.0,
        },
        mechanical: MechanicalProfile {
            decision_hz: 100.0,
            action_delay_s: 0.0,
            turn_speed_deg_s: 720.0,
            aim_error_deg: 0.0,
            fire_tolerance_deg: 2.0,
            weapon_compensation: 0.0,
        },
        policy: PolicyProfile {
            engage_range_m: 30.0,
            objective_stop_radius_m: 1.0,
            fire: true,
            ads: true,
            sprint: false,
        },
    }
}

pub(crate) fn map() -> Arc<MapGeometry> {
    Arc::new(MapGeometry::new("test".to_string(), 0.0, Vec::new()).expect("test map"))
}

pub(crate) fn observation(distance: f64) -> sim_contract::Observation {
    let mut observation = observation_without_enemies();
    observation.enemies.push(ContactView {
        agent: 3,
        team: 1,
        pos: [0.0, 0.0, distance],
        yaw: 180.0,
        pitch: 0.0,
        alive: true,
        lean: 0.0,
        crouch: false,
        crouch_amount: 0.0,
        drone_active: false,
        drone_pos: [0.0, 0.0, distance],
        pose: pose([0.0, 0.0, distance]),
    });
    observation
}

pub(crate) fn observation_without_enemies() -> sim_contract::Observation {
    sim_contract::Observation {
        version: sim_contract::OBSERVATION_VERSION,
        tick: 0,
        me: SelfView {
            state: PrivateAgentState {
                team: 0,
                pos: [0.0, 0.0, 0.0],
                vel: [0.0, 0.0, 0.0],
                yaw: 0.0,
                pitch: 0.0,
                hp: 150.0,
                shield: 50.0,
                burst: 0.0,
                alive: true,
                ammo: 30,
                cooldown: 0.0,
                reload_left: 0.0,
                heals_instant: 0,
                heals_stream: 0,
                heals_burst: 0,
                stream_pool: 0.0,
                heal_kind: 0,
                heal_left: 0.0,
                heal_total: 0.0,
                drone_pool: 0.0,
                drone_cast_left: 0.0,
                drone_active: false,
                drone_pos: [0.0, 0.0, 0.0],
                lean: 0.0,
                lean_side: 0,
                ads: false,
                crouch: false,
                crouch_amount: 0.0,
                sneak: false,
                sprinting: false,
            },
            cam: [0.0, 1.6, 0.0],
            mag: 30,
            zoom: 1.0,
            weapon_offset: [0.0, 0.0],
            sway_offset: [0.0, 0.0],
            pose: pose([0.0, 0.0, 0.0]),
        },
        teammates: Vec::new(),
        enemies: Vec::new(),
        sounds: Vec::new(),
        objective: ObjectiveView {
            point: [0.0, 0.0, 10.0],
            radius_m: 3.0,
            hold: [0.0, 0.0],
            round_time_s: 30.0,
            round_time_left: 30.0,
            finished: false,
            winner: None,
            zone_radius_m: 0.0,
            zone_active: false,
            charge_radius_m: 0.0,
        },
    }
}

fn pose(pos: [f64; 3]) -> HitPose {
    let root = glam::DVec3::from_array(pos);
    HitPose {
        cam: root + glam::DVec3::new(0.0, 1.6, 0.0),
        muzzle: root + glam::DVec3::new(0.0, 1.4, 0.5),
        parts: vec![HitPart {
            part_name: sim_contract::PartId("chest".to_string()),
            shape: PartPose::Capsule(CapsulePose {
                a: root + glam::DVec3::new(0.0, 1.0, 0.0),
                b: root + glam::DVec3::new(0.0, 1.4, 0.0),
                radius_m: 0.2,
            }),
        }],
    }
}
