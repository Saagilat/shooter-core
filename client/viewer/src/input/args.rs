//! Command-line arguments for the viewer.
use std::path::PathBuf;
use std::process::exit;

pub struct Options {
    pub root: PathBuf,
    pub replay: Option<PathBuf>,
    pub diag: Option<PathBuf>,
    pub quit_after_s: Option<f32>,
    pub present_mode: Option<String>,
    pub camera: Option<String>,
    pub speed: Option<f32>,
    pub fps_cap: Option<f32>,
    pub sim_cli: Option<PathBuf>,
    pub no_traces: bool,
    pub no_indicators: bool,
    pub no_labels: bool,
    pub no_hitboxes: bool,
    pub no_zone: bool,
}

pub fn parse_args() -> Result<Options, String> {
    const USAGE: &str = "usage: sim-viewer [<replay>] [--root PATH] [--diag PATH] [--quit-after SEC] [--present-mode auto|immediate|nosync|fifo] [--camera top|fps|free] [--speed X] [--fps-cap FPS] [--sim-cli PATH] [--no-traces] [--no-indicators] [--no-labels] [--no-hitboxes] [--no-zone]";
    let mut root = PathBuf::from(".");
    let mut replay = None;
    let mut diag = None;
    let mut quit_after_s = None;
    let mut present_mode = None;
    let mut camera = None;
    let mut speed = None;
    let mut fps_cap = None;
    let mut sim_cli = None;
    let mut no_traces = false;
    let mut no_indicators = false;
    let mut no_labels = false;
    let mut no_hitboxes = false;
    let mut no_zone = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                root = PathBuf::from(args.next().ok_or("--root requires a path")?);
            }
            "--diag" => {
                diag = Some(PathBuf::from(args.next().ok_or("--diag requires a path")?));
            }
            "--quit-after" => {
                quit_after_s = Some(
                    args.next()
                        .ok_or("--quit-after requires seconds")?
                        .parse()
                        .map_err(|_| "--quit-after requires a number".to_string())?,
                );
            }
            "--present-mode" => {
                present_mode = Some(args.next().ok_or("--present-mode requires a value")?);
            }
            "--camera" => {
                camera = Some(args.next().ok_or("--camera requires a value")?);
            }
            "--speed" => {
                speed = Some(
                    args.next()
                        .ok_or("--speed requires a value")?
                        .parse()
                        .map_err(|_| "--speed requires a number".to_string())?,
                );
            }
            "--fps-cap" => {
                fps_cap = Some(
                    args.next()
                        .ok_or("--fps-cap requires a number")?
                        .parse()
                        .map_err(|_| "--fps-cap requires a number".to_string())?,
                );
            }
            "--sim-cli" => {
                sim_cli = Some(PathBuf::from(
                    args.next().ok_or("--sim-cli requires a path")?,
                ));
            }
            "--no-traces" => no_traces = true,
            "--no-indicators" => no_indicators = true,
            "--no-labels" => no_labels = true,
            "--no-hitboxes" => no_hitboxes = true,
            "--no-zone" => no_zone = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                exit(0);
            }
            other if replay.is_none() && !other.starts_with("--") => {
                replay = Some(PathBuf::from(other));
            }
            other => return Err(format!("unexpected argument: {other}\n{USAGE}")),
        }
    }
    Ok(Options {
        root,
        replay,
        diag,
        quit_after_s,
        present_mode,
        camera,
        speed,
        fps_cap,
        sim_cli,
        no_traces,
        no_indicators,
        no_labels,
        no_hitboxes,
        no_zone,
    })
}
