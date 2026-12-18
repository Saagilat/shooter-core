//! Validated synthetic-agent profiles.
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentProfile {
    pub name: String,
    pub perception: PerceptionProfile,
    pub mechanical: MechanicalProfile,
    pub policy: PolicyProfile,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerceptionProfile {
    pub detection_delay_s: f64,
    pub miss_probability: f64,
    pub position_noise_m: f64,
    pub angle_noise_deg: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MechanicalProfile {
    pub decision_hz: f64,
    pub action_delay_s: f64,
    pub turn_speed_deg_s: f64,
    pub aim_error_deg: f64,
    pub fire_tolerance_deg: f64,
    pub weapon_compensation: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyProfile {
    pub engage_range_m: f64,
    pub objective_stop_radius_m: f64,
    pub fire: bool,
    pub ads: bool,
    pub sprint: bool,
}

impl AgentProfile {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read agent profile {}: {error}", path.display()))?;
        let profile: Self = serde_json::from_str(&text)
            .map_err(|error| format!("invalid agent profile {}: {error}", path.display()))?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("agent profile name must not be empty".to_string());
        }
        self.perception.validate()?;
        self.mechanical.validate()?;
        self.policy.validate()
    }
}

impl PerceptionProfile {
    pub fn validate(&self) -> Result<(), String> {
        non_negative("perception.detection_delay_s", self.detection_delay_s)?;
        probability("perception.miss_probability", self.miss_probability)?;
        non_negative("perception.position_noise_m", self.position_noise_m)?;
        non_negative("perception.angle_noise_deg", self.angle_noise_deg)
    }
}

impl MechanicalProfile {
    pub fn validate(&self) -> Result<(), String> {
        positive("mechanical.decision_hz", self.decision_hz)?;
        non_negative("mechanical.action_delay_s", self.action_delay_s)?;
        positive("mechanical.turn_speed_deg_s", self.turn_speed_deg_s)?;
        non_negative("mechanical.aim_error_deg", self.aim_error_deg)?;
        non_negative("mechanical.fire_tolerance_deg", self.fire_tolerance_deg)?;
        probability("mechanical.weapon_compensation", self.weapon_compensation)
    }
}

impl PolicyProfile {
    pub fn validate(&self) -> Result<(), String> {
        positive("policy.engage_range_m", self.engage_range_m)?;
        non_negative(
            "policy.objective_stop_radius_m",
            self.objective_stop_radius_m,
        )
    }
}

fn non_negative(name: &str, value: f64) -> Result<(), String> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be finite and non-negative"))
    }
}

fn positive(name: &str, value: f64) -> Result<(), String> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be finite and positive"))
    }
}

fn probability(name: &str, value: f64) -> Result<(), String> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(format!("{name} must be between 0 and 1"))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn invalid_probability_is_rejected() {
        let mut profile = crate::test_support::profile();
        profile.perception.miss_probability = 1.1;
        assert!(profile.validate().is_err());
    }

    #[test]
    fn non_finite_noise_is_rejected() {
        let mut profile = crate::test_support::profile();
        profile.perception.position_noise_m = f64::NAN;
        assert!(profile.validate().is_err());
    }
}
