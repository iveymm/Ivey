mod code;
mod file;
mod web;

use crate::steam::{APP_ID, Game, accid};
use crate::{gameinfo, net, store};
use anyhow::{Context, Result,  bail, ensure};
use base64::Engine as _;
pub use code::*;
pub use file::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Read as _;
use std::ops::{Range, RangeInclusive};
use std::path::{Path, PathBuf};
pub use web::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crosshair {
    pub themed: bool,
    pub still: bool,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub opacity: f32,
    pub border: f32,
    pub border_gap: f32,
    pub border_opacity: f32,
    pub dot: f32,
    pub dot_opacity: f32,
    pub dot_border: f32,
    pub dot_border_gap: f32,
    pub dot_border_opacity: f32,
    pub color: [u8; 3],
    pub border_color: [u8; 3],
}

impl Default for Crosshair {
    fn default() -> Self {


        Self {
            themed: false,
            still: false,
            width: 2.0,
            height: 16.0,
            gap: 4.0,
            opacity: 0.5,
            border: 1.0,
            border_gap: 0.0,
            border_opacity: 0.7,
            dot: 4.0,
            dot_opacity: 0.7,
            dot_border: 2.0,
            dot_border_gap: 0.0,
            dot_border_opacity: 0.7,
            color: [255; 3],
            border_color: [0; 3],
        }
    }
}

pub const LENGTH: RangeInclusive<f32> = 0.0..=50.0;
pub const GAP: RangeInclusive<f32> = -40.0..=50.0;
pub const DOT: RangeInclusive<f32> = 0.0..=100.0;
pub const BORDER: RangeInclusive<f32> = 0.0..=20.0;
pub const PART: RangeInclusive<f32> = 0.0..=1.0;

pub enum Field<'a> {
    Switch(&'a mut bool),
    Number(&'a mut f32, RangeInclusive<f32>),
    Whole(&'a mut f32, RangeInclusive<f32>),
    Color(&'a mut u8),
}

const NAMES: [(&str,  u32); 20] = [
    ("themed", 0x28c6_c9a2),
    ("pip_gap_static", 0x6f5d_fc46),
    ("pip_width", 0x64da_8fed),
    ("pip_height", 0xce75_a234),
    ("pip_gap", 0x7d34_524b),
    ("pip_opacity", 0x4a46_6ee5),
    ("pip_outline_border", 0x36c9_c3f3),
    ("pip_outline_gap", 0x5415_38f7),
    ("pip_outline_opacity", 0xc7d7_60d6),
    ("dot_size", 0x9e12_6112),
    ("dot_opacity", 0x0f21_f2d5),
    ("dot_outline_border", 0xfefe_9d1d),
    ("dot_outline_gap", 0xfa09_b05c),
    ("dot_outline_opacity", 0x8521_5959),
    ("color_r", 0x10df_609c),
    ("color_g", 0x7320_0401),
    ("color_b", 0x4c7c_8d33),
    ("outline_color_r", 0x7ef4_d419),
    ("outline_color_g", 0x3438_285b),
    ("outline_color_b", 0x5d02_e7ec),
];

impl Crosshair {
    fn fld1(&mut self, i: usize) -> Field<'_> {
        match i {
            0 => Field::Switch(&mut self.themed),
            1 => Field::Switch(&mut self.still),
            2 => Field::Number(&mut self.width, LENGTH),
            3 => Field::Number(&mut self.height, LENGTH),
            4 => Field::Whole(&mut self.gap, GAP),
            5 => Field::Number(&mut self.opacity, PART),
            6 => Field::Whole(&mut self.border, BORDER),
            7 => Field::Number(&mut self.border_gap, GAP),
            8 => Field::Number(&mut self.border_opacity, PART),
            9 => Field::Number(&mut self.dot, DOT),
            10 => Field::Number(&mut self.dot_opacity, PART),
            11 => Field::Whole(&mut self.dot_border, BORDER),
            12 => Field::Number(&mut self.dot_border_gap, GAP),
            13 => Field::Number(&mut self.dot_border_opacity, PART),
            14..=16 => Field::Color(&mut self.color[i - 14]),
            _ => Field::Color(&mut self.border_color[(i - 17).min(2)]),
        }
    }


    fn set(&mut self, i: usize, text: &str) -> bool {
           let text = text.trim();

        let nmbr = || text.parse::<f32>().ok().filter(|n| n.is_finite());
        match self.fld1(i)  {
            Field::Switch(on) => match text.to_ascii_lowercase().as_str() {
                "true" | "1" => *on = true,
                "false" | "0" => *on = false,
                _ => return false,
            },
            Field::Number(value, r) => {
                let Some(nmbr) = nmbr() else { return false };
                *value = (nmbr.clamp(*r.start(), *r.end()) * 100.0).round() / 100.0;
            }
            Field::Whole(value, r) => {
                let Some(nmbr) = nmbr() else { return false };
                *value = nmbr.clamp(*r.start(), *r.end()).round();
            }
            Field::Color(value) => {
                let Some(nmbr) = nmbr() else { return false };
                *value = nmbr.clamp(0.0, 255.0).round() as u8;
            }
        }
        true
    }

    fn txt1(mut self, i: usize) -> String {
        match self.fld1(i) {
            Field::Switch(on) => on.to_string(),
            Field::Number(value, _) | Field::Whole(value, _) => (*value + 0.0).to_string(),
            Field::Color(value)  => value.to_string(),
        }
    }

    pub fn pln4(self) -> Self {
        Self { themed: false, ..self }
    }

    pub fn code(self) -> String {
        let mut list2 = Vec::new();
        for (i, (_, hs)) in NAMES.iter().enumerate() {
            let mut entry = vec![1];
            let mut nmbr =  Vec::new();
            vint(&mut nmbr, *hs);
            pc1(&mut entry, &nmbr);

            entry.push(2);
            pc1(&mut entry, self.pln4().txt1(i).as_bytes());
            list2.push(2);
            pc1(&mut list2, &entry);
        }
        let mut pay = vec![1];
        let mut vrsn = Vec::new();
        vint(&mut vrsn, CODE_VERSION);
        pc1(&mut pay, &vrsn);
        pay.push(2);

        pc1(&mut pay, &list2);

        let mut ot  = vec![1, 1];
        ot.extend(crc32fast::hash(&pay).to_le_bytes());
        ot.extend(strd(&pay));
        format!("{CODE}{}", eng().encode(ot))
    }


}
