//! Menu transitions through the real click system, without a window.
use super::*;
use crate::launcher::{Launcher, WorkspaceRoot};
use crate::state::ViewerConfig;
use bevy::app::AppExit;

fn app() -> App {
    let mut app = App::new();
    app.add_event::<AppExit>()
        .insert_resource(WorkspaceRoot(crate::scene::workspace_root()))
        .insert_resource(Launcher::new(&crate::scene::workspace_root()))
        .insert_resource(ViewerConfig::default())
        .add_systems(Update, apply_clicks);
    app
}

fn click(app: &mut App, action: MenuAction) {
    app.world_mut().spawn((Interaction::Pressed, action));
    app.update();
}

#[test]
fn buttons_switch_panels_and_return_to_menu() {
    let mut app = app();
    click(&mut app, MenuAction::Generate);
    assert_eq!(app.world().resource::<Launcher>().mode, Mode::Generate);
    click(&mut app, MenuAction::Back);
    assert_eq!(app.world().resource::<Launcher>().mode, Mode::Menu);
    click(&mut app, MenuAction::Browser);
    assert_eq!(app.world().resource::<Launcher>().mode, Mode::Browser);
    click(&mut app, MenuAction::Back);
    assert_eq!(app.world().resource::<Launcher>().mode, Mode::Menu);
}

#[test]
fn form_buttons_update_the_launcher_state() {
    let mut app = app();
    click(&mut app, MenuAction::Generate);
    let before = app.world().resource::<Launcher>().form.seed;
    click(&mut app, MenuAction::Seed(10));
    assert_eq!(app.world().resource::<Launcher>().form.seed, before + 10);
    let scenario = app.world().resource::<Launcher>().form.scenario;
    click(&mut app, MenuAction::Scenario);
    assert_ne!(app.world().resource::<Launcher>().form.scenario, scenario);
    assert!(!app.world().resource::<Launcher>().demo_name().is_empty());
    let source = app.world().resource::<Launcher>().form.source;
    click(&mut app, MenuAction::Source);
    assert_ne!(app.world().resource::<Launcher>().form.source, source);
}

#[test]
fn open_replay_queues_the_selected_file() {
    let mut app = app();
    click(&mut app, MenuAction::Browser);
    let index = {
        let mut launcher = app.world_mut().resource_mut::<Launcher>();
        launcher.replays.push(crate::scene::lists::ReplayEntry {
            path: std::path::PathBuf::from("/tmp/queued.replay"),
            name: "queued".to_string(),
            seed: 1,
            duration_s: 1.0,
            winner: None,
            error: None,
        });
        launcher.replays.len() - 1
    };
    click(&mut app, MenuAction::SelectReplay(index));
    click(&mut app, MenuAction::OpenReplay);
    let launcher = app.world().resource::<Launcher>();
    assert_eq!(
        launcher.pending_open,
        Some(std::path::PathBuf::from("/tmp/queued.replay"))
    );
}
