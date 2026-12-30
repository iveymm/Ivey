mod app;
mod audio;
mod bars;
mod browse;
mod crosshair;
mod dmm;
mod font;
mod gb;
mod health;
mod images;
mod ivy;
mod lists;
mod mods;
mod optimize;
mod preview;
mod profiles;
mod recv;
mod   servers;
mod settings;
mod show;
mod stage;
mod theme;
mod types;
mod util;
mod win;

use crate::gamebanana::{Details, Download, Item, Kind, Page};
use crate::library::{self, Library, Mod, Source};
use crate::perf::{Active, Preset};
use crate::steam::{self, Game};
use crate::store::{self, Settings};
use crate::{gamebanana, ingest, launch, net};
use anyhow::Result;
use eframe::egui::{self, Align, Color32, Context, Layout, RichText, Sense, Stroke, Ui, vec2};
pub use font::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};
pub use types::*;
pub use util::*;
pub use win::*;

pub type Answer<T> = Result<T, String>;
const COLUMN: f32 = 680.0;

pub struct App {
    ctx: Context,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
    online: bool,
    settings: Settings,
    library: Library,
    active: Active,
    game: Answer<Game>,
    view: View,
    images: images::Images,
    mature_toggled: HashSet<String>,
    running: bool,
    starting: bool,
    asked: Option<Instant>,
    notice: Option<Notice>,
    focused:  bool,
    jobs: Vec<Job>,
    queue: Option<lists::Queue>,
    audio: audio::State,
    dialog: Option<Dialog>,
    dialog_size: egui::Vec2,
    later: Option<(u64, preview::Ask)>,
    counter: u64,
    font_requested: bool,
    font_missing: bool,
    fonts: theme::Extra,
    leaving: bool,
    handed_over: bool,
    share: Arc<(AtomicBool, AtomicBool)>,
    mods: mods::State,
    browse: browse::State,
    optimize: optimize::State,
    crosshair: crosshair::State,
    servers: servers::State,
    prefs: settings::State,
    updater: settings::Updater,
    gb: gb::State,
}

fn ans1<T>(r: Result<T>) -> Answer<T> {
    r.map_err(|e| format!("{e:#}"))
}
