mod det;
mod load;
mod page;
mod util;

use super::images::State as Shown;
use super::{Answer, App, Dialog, Msg, col1, line, mb, muted, ndsfallb, prim, theme, thous};
use crate::gamebanana::{self, Category, Details, Download, Item,   Kind, Page, Picture, Query, Sort, catnm};
use crate::heroes::{self, Hero};
use eframe::egui::{self, Align, Layout, RichText, Sense, Ui, vec2};
use std::collections::HashMap;
pub use util::*;

const SKINS: u64 = 33295;

pub struct State {
    searches: u64,
    pub(super) query: Query,
    top: Option<u64>,
    sub: Option<u64>,
    text: String,
    typed: Option<f64>,
    categories: HashMap<(Kind, Option<u64>), Vec<Category>>,
    pub items: Vec<Item>,
    total: u64,
    page: usize,
    last: bool,
    request: u64,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    All,
    Category(u64),
    Sounds,
}

impl Pick {
    fn id(self) -> Option<u64> {
        if let Self::Category(id) = self { Some(id) } else { None }
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            searches: 0,
            query: Query { kind: Kind::Mod, category: None, sort: Sort::Downloads, text: String::new() },
            top: None,
            sub: None,
            text: String::new(),
            typed: None,
            categories: HashMap::new(),
            items: Vec::new(),
            total: 0,
            page: 0,
            last: false,
            request: 0,
            loading: false,
            error: None,
        }
    }
}

pub struct Open {
    kind: Kind,
    id: u64,
    request: u64,
    details: Option<Answer<Details>>,
    replaces: Option<String>,
    direct: bool,
    picture: usize,
    large: bool,
}

impl Open {
    pub(super) fn big(&self) -> bool {
        self.large
    }

}

