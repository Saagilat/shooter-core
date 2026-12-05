//! Damage order shared by hitscan and zone damage: shield, then burst, then HP.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageBreakdown {
    pub shield: f64,
    pub burst: f64,
    pub hp: f64,
    pub total: f64,
}

/// Apply damage to an agent. `hp_multiplier` is the head multiplier; it applies
/// only to the overflow that reaches HP. Shield and burst always take base damage.
pub fn apply(
    agent: &mut crate::game::Agent,
    base_damage: f64,
    hp_multiplier: f64,
) -> DamageBreakdown {
    let (breakdown, shield, burst, hp) = split(
        agent.shield,
        agent.burst,
        agent.hp,
        base_damage,
        hp_multiplier,
    );
    agent.shield = shield;
    agent.burst = burst;
    agent.hp = hp;
    breakdown
}

fn split(
    shield: f64,
    burst: f64,
    hp: f64,
    base_damage: f64,
    hp_multiplier: f64,
) -> (DamageBreakdown, f64, f64, f64) {
    let base = base_damage.max(0.0);
    let shield_taken = shield.max(0.0).min(base);
    let after_shield = base - shield_taken;
    let burst_taken = burst.max(0.0).min(after_shield);
    let after_burst = after_shield - burst_taken;
    let hp_taken = (after_burst * hp_multiplier.max(0.0)).min(hp.max(0.0));
    let breakdown = DamageBreakdown {
        shield: shield_taken,
        burst: burst_taken,
        hp: hp_taken,
        total: shield_taken + burst_taken + hp_taken,
    };
    (
        breakdown,
        shield - shield_taken,
        burst - burst_taken,
        hp - hp_taken,
    )
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn shield_then_burst_then_hp() {
        let (damage, shield, burst, hp) = split(30.0, 50.0, 150.0, 100.0, 4.0);
        assert_eq!(damage.shield, 30.0);
        assert_eq!(damage.burst, 50.0);
        assert_eq!(damage.hp, 80.0);
        assert_eq!(damage.total, 160.0);
        assert_eq!((shield, burst, hp), (0.0, 0.0, 70.0));
    }

    #[test]
    fn head_multiplier_applies_only_to_hp() {
        let (damage, shield, burst, hp) = split(50.0, 50.0, 150.0, 40.0, 4.0);
        assert_eq!(damage.shield, 40.0);
        assert_eq!(damage.burst, 0.0);
        assert_eq!(damage.hp, 0.0);
        assert_eq!((shield, burst, hp), (10.0, 50.0, 150.0));
    }

    #[test]
    fn burst_absorbs_after_shield_is_gone() {
        let (damage, shield, burst, hp) = split(0.0, 50.0, 150.0, 25.0, 4.0);
        assert_eq!(damage.shield, 0.0);
        assert_eq!(damage.burst, 25.0);
        assert_eq!(damage.hp, 0.0);
        assert_eq!((shield, burst, hp), (0.0, 25.0, 150.0));
    }
}
