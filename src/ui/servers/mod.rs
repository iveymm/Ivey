mod dlg;
mod go;
mod load;
mod page;
mod row;

use super::{Answer, App, Dialog, Msg, col1, line, mb, muted, prim, quiet, theme};
use crate::net::Progress;
use crate::servers::{self, Join, Needs, Server};
use eframe::egui::{self, Align, Layout, RichText, Ui};
pub use row::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const FRESH: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct State {
    pub(super) list: Vec<Server>,
    pings: HashMap<String, u32>,
    loading: bool,
    error: Option<String>,
    asked: Option<Instant>,
    pub(super) filter: String,
    busy: bool,
    unnamed: bool,
}

pub struct Going {
    //???
    request: u64,
    server: Server,
    password: String,
    needs: Option<Answer<Needs>>,
    getting: Option<Arc<Progress>>,
    failed: Option<String>,
    others: Vec<String>,
}

impl Going {
    pub(super) fn is_getti(&self) -> bool {
        self.getting.is_some()
    }
}

impl Drop for  Going {
    fn drop(&mut self) {
        if let Some(progr) = &self.getting {
            progr.cancelled.store(true, Ordering::Relaxed);
        }
    }
}

pub enum Step {
    Ask,
    Get { any: bool },
    Go,
}
