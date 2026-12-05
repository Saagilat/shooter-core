//! Machine-readable playback diagnostics for automated viewer runs.
use crate::scene::Scene;
use crate::state::{Playback, ViewerState};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use serde_json::json;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const WINDOW_FRAMES: usize = 240;

#[derive(Resource)]
pub struct FrameCap {
    interval: Option<Duration>,
    last: Instant,
}

impl FrameCap {
    pub fn new(fps_cap: Option<f32>) -> Self {
        Self {
            interval: interval_for(fps_cap),
            last: Instant::now(),
        }
    }

    pub fn set_cap(&mut self, fps_cap: f32) {
        self.interval = interval_for(Some(fps_cap));
    }
}

fn interval_for(fps_cap: Option<f32>) -> Option<Duration> {
    fps_cap
        .filter(|fps| *fps > 0.0)
        .map(|fps| Duration::from_secs_f32(1.0 / fps))
}

pub fn cap_frames(mut cap: ResMut<FrameCap>) {
    let Some(interval) = cap.interval else {
        return;
    };
    let elapsed = cap.last.elapsed();
    if elapsed < interval {
        std::thread::sleep(interval - elapsed);
    }
    cap.last = Instant::now();
}

#[derive(Resource, Default)]
pub struct Diag {
    writer: Option<BufWriter<File>>,
    path: Option<PathBuf>,
    quit_after_s: Option<f32>,
    next_log_s: f32,
    frames: VecDeque<f32>,
    steps: VecDeque<u8>,
}

impl Diag {
    pub fn new(path: Option<PathBuf>, quit_after_s: Option<f32>) -> Result<Self, String> {
        let writer = match &path {
            Some(path) => {
                if let Some(parent) = path
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                {
                    std::fs::create_dir_all(parent)
                        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
                }
                let file = File::create(path)
                    .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
                Some(BufWriter::new(file))
            }
            None => None,
        };
        Ok(Self {
            writer,
            path,
            quit_after_s,
            next_log_s: 0.0,
            frames: VecDeque::with_capacity(WINDOW_FRAMES),
            steps: VecDeque::with_capacity(WINDOW_FRAMES),
        })
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }
}

pub fn log_system(
    time: Res<Time>,
    mut diag: ResMut<Diag>,
    playback: Res<Playback>,
    state: Res<ViewerState>,
    scene: Option<Res<Scene>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut exit: EventWriter<AppExit>,
) {
    if diag
        .quit_after_s
        .is_some_and(|limit| time.elapsed_secs() >= limit)
    {
        exit.send(AppExit::Success);
    }
    let frame_ms = time.delta_secs() * 1000.0;
    push_capped(&mut diag.frames, frame_ms);
    push_capped(&mut diag.steps, playback.last_step.min(255) as u8);
    if time.elapsed_secs() < diag.next_log_s {
        return;
    }
    diag.next_log_s = time.elapsed_secs() + 1.0;
    let Some(window) = windows.iter().next() else {
        return;
    };
    let mut frames: Vec<f32> = diag.frames.iter().copied().collect();
    frames.sort_by(f32::total_cmp);
    let frame_avg = mean(&frames);
    let frame_p95 = percentile(&frames, 0.95);
    let frame_max = frames.last().copied().unwrap_or(0.0);
    let long20 = frames.iter().filter(|value| **value > 20.0).count();
    let long33 = frames.iter().filter(|value| **value > 33.0).count();
    let mut histogram = [0u32; 5];
    for step in &diag.steps {
        histogram[(*step as usize).min(4)] += 1;
    }
    let step_avg = if diag.steps.is_empty() {
        0.0
    } else {
        diag.steps.iter().map(|step| *step as f32).sum::<f32>() / diag.steps.len() as f32
    };
    let line = json!({
        "t_s": time.elapsed_secs(),
        "fps": if frame_avg > 0.0 { 1000.0 / frame_avg } else { 0.0 },
        "frame_ms": {
            "avg": frame_avg,
            "p95": frame_p95,
            "max": frame_max,
            "long20": long20,
            "long33": long33,
            "samples": frames.len(),
        },
        "ticks_per_frame": {
            "avg": step_avg,
            "histogram_0_1_2_3_4plus": histogram,
            "samples": diag.steps.len(),
        },
        "playback": {
            "index": playback.index,
            "alpha": playback.alpha(),
            "speed": playback.speed,
            "playing": playback.playing,
            "last_step": playback.last_step,
            "count": scene.as_ref().map_or(0, |scene| scene.snapshot_count()),
        },
        "window": {
            "width": window.resolution.width(),
            "height": window.resolution.height(),
            "present_mode": format!("{:?}", window.present_mode),
        },
        "camera": state.camera.name(),
        "view": state.view.name(),
        "toggles": {
            "hitboxes": state.show_hitboxes,
            "traces": state.show_traces,
            "labels": state.show_labels,
            "indicators": state.show_indicators,
        },
    });
    if let Some(writer) = diag.writer.as_mut() {
        if writeln!(writer, "{line}").is_ok() {
            let _ = writer.flush();
        }
    }
}

fn push_capped<T>(queue: &mut VecDeque<T>, value: T) {
    if queue.len() >= WINDOW_FRAMES {
        queue.pop_front();
    }
    queue.push_back(value);
}

fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f32>() / values.len() as f32
    }
}

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() as f32 - 1.0) * fraction).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}
