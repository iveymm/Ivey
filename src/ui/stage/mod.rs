mod card;
mod target;

use super::theme;
use crate::model::{Blend, Shape, Vertex};
pub use card::*;
use eframe::egui::{Color32, PaintCallbackInfo};
use eframe::egui_glow::{Painter, ShaderVersion};
use eframe::glow::{self, HasContext as _};
use glam::{Mat4, Vec3};
use std::sync::Arc;

const ACROSS:  usize = 340;

pub struct Stage {
    waiting: Option<Shape>,
    card: Option<Card>,
    pub failed: Option<String>,
}

pub struct View {
       pub camera: Mat4,
    pub eye: Vec3,
    pub bones: Vec<Mat4>,
}

impl Stage {
    pub fn new(shap: Shape) -> Self {
        Self { waiting: Some(shap), card: None, failed: None }
    }

    pub fn pnt(&mut self, inf:  &PaintCallbackInfo, pnt: &Painter, v: &View) {
        let gl = pnt.gl();
        if let Some(shp) = self.waiting.take() {
             match unsafe { Card::new(gl.clone(),  shp) } {
                Ok(card) => self.card = Some(card),
                Err(e) => self.failed = Some(e),
            }
        }
        let vwprt = inf.viewport_in_pixels();
        let cur_area = [vwprt.left_px, vwprt.from_bottom_px, vwprt.width_px, vwprt.height_px];
        if let Some(card) = self.card.as_mut().filter(|_| cur_area[2] > 0 && cur_area[3] > 0) {
            if let Err(e) = unsafe { card.pnt(cur_area, v) } {
                self.failed = Some(e);
                self.card  = None;
            }
        }
    }

}
