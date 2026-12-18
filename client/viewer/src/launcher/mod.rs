//! Launcher state: menu, replay browser, settings and demo generation.
pub mod generate_panel;
pub mod panels;
pub mod settings;
pub mod ui;
pub mod widgets;

use crate::scene::generate::{self, GenerateRequest};
use crate::scene::lists::{self, ReplayEntry};
use bevy::prelude::*;
use std::path::{Path, PathBuf};

#[derive(Debug, Resource, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Menu,
    Browser,
    Settings,
    Generate,
    Viewing,
}

impl Mode {
    pub fn is_menu(self) -> bool {
        self != Mode::Viewing
    }

    pub fn title(self) -> &'static str {
        match self {
            Mode::Menu => "sim-viewer",
            Mode::Browser => "Replays",
            Mode::Settings => "Settings",
            Mode::Generate => "Generate replay",
            Mode::Viewing => "sim-viewer",
        }
    }
}

#[derive(Resource, Clone)]
pub struct WorkspaceRoot(pub PathBuf);

#[derive(Resource, Default)]
pub struct SceneSerial(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerateSource {
    Demo,
    Bots,
}

impl GenerateSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Demo => "Demo script",
            Self::Bots => "Scripted bots",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Demo => Self::Bots,
            Self::Bots => Self::Demo,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenerateForm {
    pub source: GenerateSource,
    pub scenario: usize,
    pub demo: usize,
    pub seed: u64,
}

impl Default for GenerateForm {
    fn default() -> Self {
        Self {
            source: GenerateSource::Demo,
            scenario: 0,
            demo: 0,
            seed: 1,
        }
    }
}

#[derive(Resource)]
pub struct Launcher {
    pub mode: Mode,
    pub status: String,
    pub replays: Vec<ReplayEntry>,
    pub selected_replay: usize,
    pub scenarios: Vec<String>,
    pub demos: Vec<String>,
    pub form: GenerateForm,
    pub dirty: bool,
    pub pending_open: Option<PathBuf>,
    pub pending_generate: bool,
    pub generating: bool,
}

impl Launcher {
    pub fn new(root: &Path) -> Self {
        let mut launcher = Self {
            mode: Mode::Menu,
            status: String::new(),
            replays: Vec::new(),
            selected_replay: 0,
            scenarios: lists::scan_scenarios(root),
            demos: lists::scan_demos(root),
            form: GenerateForm::default(),
            dirty: true,
            pending_open: None,
            pending_generate: false,
            generating: false,
        };
        launcher.clamp_form();
        launcher.replays = lists::scan_replays(root);
        launcher
    }

    pub fn refresh(&mut self, root: &Path) {
        self.replays = lists::scan_replays(root);
        self.selected_replay = self
            .selected_replay
            .min(self.replays.len().saturating_sub(1));
        self.status = format!("{} replay(s)", self.replays.len());
        self.dirty = true;
    }

    pub fn back(&mut self) {
        self.mode = Mode::Menu;
        self.dirty = true;
    }

    pub fn selected_replay(&self) -> Option<&ReplayEntry> {
        self.replays.get(self.selected_replay)
    }

    pub fn open_selected(&mut self) {
        if let Some(entry) = self.selected_replay() {
            let path = entry.path.clone();
            if entry.error.is_none() {
                self.status = format!("opening {}", path.display());
                self.pending_open = Some(path);
            } else {
                self.status = format!("cannot open {}: broken replay", path.display());
            }
        } else {
            self.status = "no replay selected".to_string();
        }
        self.dirty = true;
    }

    pub fn cycle_scenario(&mut self, delta: isize) {
        cycle_index(&mut self.form.scenario, self.scenarios.len(), delta);
        self.dirty = true;
    }

    pub fn cycle_demo(&mut self, delta: isize) {
        cycle_index(&mut self.form.demo, self.demos.len(), delta);
        self.dirty = true;
    }

    pub fn seed_delta(&mut self, delta: i64) {
        self.form.seed = self.form.seed.saturating_add_signed(delta);
        self.dirty = true;
    }

    pub fn scenario_name(&self) -> &str {
        self.scenarios
            .get(self.form.scenario)
            .map(String::as_str)
            .unwrap_or("-")
    }

    pub fn demo_name(&self) -> &str {
        self.demos
            .get(self.form.demo)
            .map(String::as_str)
            .unwrap_or("-")
    }

    pub fn source_label(&self) -> &'static str {
        self.form.source.label()
    }

    pub fn cycle_source(&mut self) {
        self.form.source = self.form.source.cycle();
        self.dirty = true;
    }

    pub fn build_request(&self, root: &Path) -> Result<GenerateRequest, String> {
        if self.scenarios.is_empty() {
            return Err("no scenarios under content/scenarios".to_string());
        }
        let scenario = self.scenario_name().to_string();
        let seed = self.form.seed;
        match self.form.source {
            GenerateSource::Demo => {
                if self.demos.is_empty() {
                    return Err("no demo scripts under content/demos".to_string());
                }
                let demo = self.demo_name().to_string();
                let out = generate::output_path(root, &scenario, Some(&demo), seed);
                Ok(GenerateRequest::Demo {
                    scenario,
                    demo,
                    seed,
                    out,
                })
            }
            GenerateSource::Bots => {
                let out = generate::output_path(root, &scenario, None, seed);
                Ok(GenerateRequest::Bots {
                    scenario,
                    seed,
                    out,
                })
            }
        }
    }

    pub fn request_generate(&mut self) {
        if self.generating {
            return;
        }
        self.pending_generate = true;
        self.status = "starting generation...".to_string();
        self.dirty = true;
    }

    fn clamp_form(&mut self) {
        if !self.scenarios.is_empty() {
            self.form.scenario = self.form.scenario.min(self.scenarios.len() - 1);
        }
        if !self.demos.is_empty() {
            self.form.demo = self.form.demo.min(self.demos.len() - 1);
        }
    }
}

fn cycle_index(index: &mut usize, len: usize, delta: isize) {
    if len == 0 {
        *index = 0;
        return;
    }
    *index = ((*index as isize + delta).rem_euclid(len as isize)) as usize;
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
