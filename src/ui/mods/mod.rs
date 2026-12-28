mod act;
mod dlg;
mod home;
mod row;
mod util;

use super::lists::Task;
use super::{App, Dialog, Msg, View, col1, muted, prim, quiet,  theme};
use crate::gamebanana::{self, Download, Item, Kind, catnm};
use crate::heroes::{self, Hero};
use crate::library::Mod;
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, Align, CursorIcon, DragAndDrop, Layout, RichText, Sense, Stroke, Ui, vec2};
use std::collections::{HashMap, HashSet};
pub use  util::*;

#[derive(Default)]
pub struct State {
    pub filter: String,
    pub conflict_request: u64,
    pub conflicts: HashMap<String, Vec<String>>,
    pub pools: crate::library::Pools,
    pub incomplete: HashSet<String>,
    pub(super) visible: HashSet<String>,
    pub updates: HashMap<String, Vec<Download>>,
    pub outdated: HashSet<String>,
    pub gone: HashSet<String>,
    pub check: Check,
    pub look: Option<crate::patch::Look>,
    pub looking: bool,
    pub look_again: bool,
    pub renamed: HashMap<String, String>,
    pub(super) reveal: Option<String>,
    menu_open: bool,
    pub dmm: bool,
    pub(super) imported: Option<crate::dmm::Import>,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Check {
    #[default]
    Running,
    Done,
    Failed,
}

#[derive(Default)]
pub struct Online {
        pub updates: HashMap<String, Vec<Download>>,
    pub outdated: HashSet<String>,
    pub gone: HashSet<String>,
    pub error: Option<String>,
}

pub enum Action {
    Toggle(usize),
    Move(usize, usize),
    Files(usize),
    Remove(usize),
    Update(usize),
    Page(usize),
    Details(usize),
    Show(usize),
    Rename(usize),
    Skip(usize),
    Hero(usize),
    Earlier(usize),
    Folder(usize),
}

impl State {
    pub(super) fn went_bac(&mut self, id: String, earlier_2: String) {
        // temp
        self.renamed.remove(&earlier_2);
        self.renamed.insert(id, earlier_2);
    }
}

