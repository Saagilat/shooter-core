//! Canonical hashing for motion-check.
use glam::{DQuat, DVec3};
use sim_contract::HitPose;

pub(super) const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub(super) fn hash_bytes(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash ^= u64::from(*byte);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

pub(super) fn hash_u32(hash: &mut u64, value: u32) {
    hash_bytes(hash, &value.to_le_bytes());
}

pub(super) fn hash_u64(hash: &mut u64, value: u64) {
    hash_bytes(hash, &value.to_le_bytes());
}

fn hash_f64(hash: &mut u64, value: f64) {
    hash_u64(hash, value.to_bits());
}

pub(super) fn hash_str(hash: &mut u64, value: &str) {
    hash_u64(hash, value.len() as u64);
    hash_bytes(hash, value.as_bytes());
}

fn hash_vec(hash: &mut u64, value: DVec3) {
    hash_f64(hash, value.x);
    hash_f64(hash, value.y);
    hash_f64(hash, value.z);
}

fn hash_quat(hash: &mut u64, value: DQuat) {
    hash_f64(hash, value.x);
    hash_f64(hash, value.y);
    hash_f64(hash, value.z);
    hash_f64(hash, value.w);
}

pub(super) fn hash_frame(hash: &mut u64, frame: &HitPose) {
    hash_vec(hash, frame.cam);
    hash_vec(hash, frame.muzzle);
    let mut parts: Vec<_> = frame.parts.iter().collect();
    parts.sort_by(|a, b| a.part_name.cmp(&b.part_name));
    for part in parts {
        hash_str(hash, &part.part_name);
        match part.shape {
            sim_contract::PartPose::Capsule(capsule) => {
                hash_u32(hash, 0);
                hash_vec(hash, capsule.a);
                hash_vec(hash, capsule.b);
                hash_f64(hash, capsule.radius_m);
            }
            sim_contract::PartPose::RoundBox(round_box) => {
                hash_u32(hash, 1);
                hash_vec(hash, round_box.center);
                hash_quat(hash, round_box.rotation);
                hash_vec(hash, round_box.half);
                hash_f64(hash, round_box.radius_m);
            }
            sim_contract::PartPose::Sphere(sphere) => {
                hash_u32(hash, 2);
                hash_vec(hash, sphere.center);
                hash_f64(hash, sphere.radius_m);
            }
        }
    }
}
