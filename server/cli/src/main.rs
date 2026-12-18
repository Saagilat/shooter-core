//! CLI entry point for the headless core.
mod bot_metrics;
mod commands;
mod metrics;
mod motion_check;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("bots") => commands::bots::run(&args),
        Some("range") => commands::range::run(&args),
        Some("demo") => commands::demo::run(&args),
        Some("replay") => commands::replay::run(&args),
        Some("motion-check") => commands::motion_check::run(&args),
        Some("character") => commands::character::run(),
        _ => {
            eprintln!("usage: sim-cli bots [scenario] [--profile FILE] [--seed N] [--rounds N]");
            eprintln!("                 [--max-ticks N] [--replay FILE] [--report FILE]");
            eprintln!("       sim-cli range [config] [yaw_deg] [pitch_deg]");
            eprintln!("       sim-cli demo [scenario] [--script FILE] [--out FILE] [--seed N] [--duration SECONDS]");
            eprintln!("       sim-cli replay <replay_file> [--verify] [--metrics [file]]");
            eprintln!("       sim-cli motion-check <character> [--ticks N] [--expect HEX]");
            eprintln!("       sim-cli character validate");
            std::process::exit(2);
        }
    }
}
