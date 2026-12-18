//! Menu transition tests that do not need a Bevy app.
use super::*;

fn launcher() -> Launcher {
    Launcher::new(&crate::scene::workspace_root())
}

#[test]
fn starts_in_menu_and_returns_to_it() {
    let mut launcher = launcher();
    assert_eq!(launcher.mode, Mode::Menu);
    assert!(launcher.mode.is_menu());
    launcher.mode = Mode::Browser;
    launcher.back();
    assert_eq!(launcher.mode, Mode::Menu);
    launcher.mode = Mode::Viewing;
    assert!(!launcher.mode.is_menu());
}

#[test]
fn form_cycles_wrap_and_keep_names_visible() {
    let mut launcher = launcher();
    let scenarios = launcher.scenarios.len();
    assert!(scenarios > 0);
    launcher.form.scenario = 0;
    launcher.cycle_scenario(-1);
    assert_eq!(launcher.form.scenario, scenarios - 1);
    launcher.cycle_scenario(1);
    assert_eq!(launcher.form.scenario, 0);
    let demos = launcher.demos.len();
    assert!(demos > 0);
    launcher.form.demo = 0;
    launcher.cycle_demo(-1);
    assert_eq!(launcher.form.demo, demos - 1);
    launcher.cycle_demo(1);
    assert_eq!(launcher.form.demo, 0);
}

#[test]
fn seed_steps_saturate() {
    let mut launcher = launcher();
    launcher.form.seed = 1;
    launcher.seed_delta(-10);
    assert_eq!(launcher.form.seed, 0);
    launcher.seed_delta(5);
    assert_eq!(launcher.form.seed, 5);
}

#[test]
fn build_request_matches_the_form() {
    let root = crate::scene::workspace_root();
    let mut launcher = Launcher::new(&root);
    launcher.form.seed = 77;
    let request = launcher.build_request(&root).expect("request builds");
    let GenerateRequest::Demo {
        scenario,
        demo,
        seed,
        out,
    } = request
    else {
        panic!("default source must generate a demo");
    };
    assert_eq!(seed, 77);
    assert!(out.to_string_lossy().ends_with(".replay"));
    assert_eq!(scenario, launcher.scenario_name());
    assert_eq!(demo, launcher.demo_name());
}

#[test]
fn source_toggle_builds_a_scripted_bots_request() {
    let root = crate::scene::workspace_root();
    let mut launcher = Launcher::new(&root);
    launcher.form.seed = 5;
    launcher.cycle_source();
    assert_eq!(launcher.form.source, GenerateSource::Bots);
    let request = launcher.build_request(&root).expect("request builds");
    let GenerateRequest::Bots {
        scenario,
        seed,
        out,
    } = request
    else {
        panic!("bots source must generate a bots replay");
    };
    assert_eq!(seed, 5);
    assert_eq!(scenario, launcher.scenario_name());
    assert!(out.to_string_lossy().contains("bots-5"));
}

#[test]
fn open_selected_queues_a_healthy_replay_only() {
    let mut launcher = launcher();
    launcher.replays = vec![ReplayEntry {
        path: PathBuf::from("/tmp/example.replay"),
        name: "example".to_string(),
        seed: 3,
        duration_s: 12.5,
        winner: Some(1),
        error: None,
    }];
    launcher.open_selected();
    assert_eq!(
        launcher.pending_open,
        Some(PathBuf::from("/tmp/example.replay"))
    );
    launcher.pending_open = None;
    launcher.replays[0].error = Some("broken".to_string());
    launcher.open_selected();
    assert!(launcher.pending_open.is_none());
    assert!(launcher.status.contains("broken"));
}

#[test]
fn entry_label_shows_seed_duration_and_winner() {
    let entry = ReplayEntry {
        path: PathBuf::from("var/replays/a.replay"),
        name: "corridors".to_string(),
        seed: 9,
        duration_s: 31.5,
        winner: Some(0),
        error: None,
    };
    let label = entry.label();
    assert!(label.contains("corridors"));
    assert!(label.contains("seed 9"));
    assert!(label.contains("31.5s"));
    assert!(label.ends_with("A"));
}
