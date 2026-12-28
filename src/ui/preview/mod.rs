mod app;
mod load;
mod view;

use super::stage::{Stage, View};
use super::{Answer, App, Dialog, Msg, ans1, muted, theme};
use crate::model::{self, Files, Model, Motion};
use eframe::egui::{self, Align, Layout, PointerButton, RichText, Sense, Stroke, Ui, vec2};
use eframe::egui_glow::CallbackFn;
use glam::{Mat4, Vec3, camera};
pub  use load::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
pub use view::*;

const ANGLE: f32 = 0.6;

pub struct Open {
    pub(super) request: u64,
    name: String,
    state: Option<Answer<Loaded>>,
    model_asked: bool,
    covered: bool,
}

pub struct Loaded {
    files: Arc<Files>,
    models: Arc<Vec<String>>,
    titles: Vec<String>,
    shown: usize,
    model: Arc<Model>,
    stage: Arc<Mutex<Stage>>,
    clips: Option<Vec<Clip>>,
    filter: String,
    chosen: Option<String>,
    motion: Option<Motion>,
    problem: Option<String>,
    skipped: Option<String>,
    time: f32,
    paused: bool,
    camera: Camera,
    fit: bool,
    reveal: bool,
}

pub struct Clip {
    file: String,
    name: String,
}

pub struct Camera {
    turn: f32,
    tilt: f32,
    zoom: f32,
    shift: Vec3,
    center: Vec3,
    radius: f32,
}

impl Default for Camera {
    // later
    fn default() -> Self {
        Self { turn: 0.5, tilt: 0.12, zoom: 0.95, shift: Vec3::ZERO, center: Vec3::ZERO, radius: 50.0 }
    }
}

impl Camera {
    fn axs(&self) -> [Vec3; 3] {
        let (sin, the_cos)  = self.turn.sin_cos();
        let b = Vec3::new(the_cos * self.tilt.cos(), sin * self.tilt.cos(), self.tilt.sin());
        let rght = Vec3::new(-sin, the_cos, 0.0);
        [b, rght, b.cross(rght)]
    }

    fn view(&self, wd: f32) -> (Mat4, Vec3) {
        let rch = self.radius / (ANGLE / 2.0).sin() / wd.min(1.0);
        let a = rch * self.zoom;
        let target1 = self.center + self.shift;
        let eye = target1 + self.axs()[0] * a;
        let fr = a + self.radius * 20.0;
        let near = (a - self.radius * 3.0).max(self.radius * 0.02);
        let l  = camera::rh::proj::opengl::perspective(ANGLE, wd, near, fr);
        (l * camera::rh::view::look_at_mat4(eye, target1, Vec3::Z), eye)
    }
}
