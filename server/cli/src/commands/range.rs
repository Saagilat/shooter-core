//! `sim-cli range`: one shot at a target.
use crate::util::workspace_root;

pub fn run(args: &[String]) {
    let root = workspace_root();
    let config = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| "content/ranges/basic.json".to_string());
    let mut range = sim_bootstrap::load_range(&root, &config).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let yaw = parse_angle(args.get(3), range.shooter.yaw);
    let pitch = parse_angle(args.get(4), range.shooter.pitch);
    let outcome = range.shoot(yaw, pitch);

    println!("range: {}", range.name);
    println!("shot: yaw {:.1}, pitch {:.1}", yaw, pitch);
    println!("shot: {}", outcome.kind.as_str());
    if let Some(class) = &outcome.damage_class {
        println!("class: {class}");
    }
    println!("distance: {:.2} m", outcome.distance);
    println!("damage: {:.1}", outcome.damage);
    println!(
        "target: shield {:.1}, hp {:.1}{}",
        outcome.shield_after,
        outcome.hp_after,
        if outcome.killed { " (killed)" } else { "" }
    );
}

fn parse_angle(value: Option<&String>, default: f64) -> f64 {
    value
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(default)
}
