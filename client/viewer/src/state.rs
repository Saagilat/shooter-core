//! Viewer resources and config.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

impl Resource for crate::scene::Scene {}

#[derive(Debug, Clone, Deserialize, Serialize, Resource, PartialEq)]
pub struct ViewerConfig {
    #[serde(default = "default_roll")]
    pub camera_roll_deg: f32,
    #[serde(default)]
    pub start_paused: bool,
    #[serde(default = "default_speed")]
    pub default_speed: f32,
    #[serde(default = "default_fps_fov")]
    pub fps_fov_deg: f32,
    #[serde(default = "default_map_fov")]
    pub map_fov_deg: f32,
    #[serde(default = "default_start_camera")]
    pub start_camera: String,
    #[serde(default = "default_present_mode")]
    pub present_mode: String,
    #[serde(default = "default_fps_cap")]
    pub fps_cap: f32,
    #[serde(default = "default_show_hitboxes")]
    pub default_hitboxes: bool,
    #[serde(default = "default_true")]
    pub default_traces: bool,
    #[serde(default = "default_true")]
    pub default_zone: bool,
    #[serde(default = "default_true")]
    pub default_labels: bool,
    #[serde(default = "default_true")]
    pub default_lean: bool,
    #[serde(default = "default_true")]
    pub default_indicators: bool,
    /// Optional explicit path to the `sim-cli` binary used for generation.
    #[serde(default)]
    pub sim_cli: String,
}

fn default_roll() -> f32 {
    14.0
}

fn default_speed() -> f32 {
    1.0
}

fn default_fps_fov() -> f32 {
    90.0
}

fn default_map_fov() -> f32 {
    45.0
}

fn default_start_camera() -> String {
    "top".to_string()
}

fn default_present_mode() -> String {
    "immediate".to_string()
}

fn default_fps_cap() -> f32 {
    60.0
}

fn default_show_hitboxes() -> bool {
    false
}

fn default_true() -> bool {
    true
}

impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            camera_roll_deg: default_roll(),
            start_paused: false,
            default_speed: default_speed(),
            fps_fov_deg: default_fps_fov(),
            map_fov_deg: default_map_fov(),
            start_camera: default_start_camera(),
            present_mode: default_present_mode(),
            fps_cap: default_fps_cap(),
            default_hitboxes: default_show_hitboxes(),
            default_traces: default_true(),
            default_zone: default_true(),
            default_labels: default_true(),
            default_lean: default_true(),
            default_indicators: default_true(),
            sim_cli: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    Fps,
    Top,
    Free,
}

impl CameraMode {
    pub fn next(self) -> Self {
        match self {
            CameraMode::Fps => CameraMode::Top,
            CameraMode::Top => CameraMode::Free,
            CameraMode::Free => CameraMode::Fps,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            CameraMode::Fps => "FPS",
            CameraMode::Top => "Top",
            CameraMode::Free => "Free",
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "fps" => CameraMode::Fps,
            "free" => CameraMode::Free,
            _ => CameraMode::Top,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    World,
    Observation,
}

impl ViewMode {
    pub fn next(self) -> Self {
        match self {
            ViewMode::World => ViewMode::Observation,
            ViewMode::Observation => ViewMode::World,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ViewMode::World => "world",
            ViewMode::Observation => "observation",
        }
    }
}

#[derive(Resource)]
pub struct Playback {
    pub index: usize,
    pub playing: bool,
    pub speed: f32,
    pub selected: usize,
    pub acc: f32,
    /// Snapshots advanced by the last playback step.
    pub last_step: usize,
}

impl Playback {
    pub fn alpha(&self) -> f32 {
        if self.playing {
            self.acc.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn new(config: &ViewerConfig) -> Self {
        Self {
            index: 0,
            playing: !config.start_paused,
            speed: config.default_speed.clamp(0.25, 2.0),
            selected: 0,
            acc: 0.0,
            last_step: 0,
        }
    }

    pub fn step_back(&mut self) {
        self.playing = false;
        self.index = self.index.saturating_sub(1);
        self.last_step = 0;
    }

    pub fn step_forward(&mut self, count: usize) {
        self.playing = false;
        if count > 0 {
            self.index = (self.index + 1).min(count - 1);
        }
        self.last_step = 0;
    }

    pub fn cycle_speed(&mut self) {
        self.speed = match self.speed {
            s if s < 0.4 => 0.5,
            s if s < 0.8 => 1.0,
            s if s < 1.5 => 2.0,
            _ => 0.25,
        };
    }
}

#[derive(Resource)]
pub struct ViewerState {
    pub camera: CameraMode,
    pub view: ViewMode,
    pub show_hitboxes: bool,
    pub show_traces: bool,
    pub show_zone: bool,
    pub show_labels: bool,
    pub show_lean: bool,
    pub show_indicators: bool,
    pub free_yaw: f32,
    pub free_pitch: f32,
    pub free_pos: Vec3,
    pub top: Vec3,
    pub top_height: f32,
    pub roll_deg: f32,
}

impl ViewerState {
    pub fn new(config: &ViewerConfig, center: Vec3, top_height: f32) -> Self {
        Self {
            camera: CameraMode::from_name(&config.start_camera),
            view: ViewMode::World,
            show_hitboxes: config.default_hitboxes,
            show_traces: config.default_traces,
            show_zone: config.default_zone,
            show_labels: config.default_labels,
            show_lean: config.default_lean,
            show_indicators: config.default_indicators,
            free_yaw: 0.0,
            free_pitch: -0.35,
            free_pos: center,
            top: center,
            top_height,
            roll_deg: config.camera_roll_deg,
        }
    }
}
