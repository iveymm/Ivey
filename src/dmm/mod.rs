mod find;
mod imp;
mod prof;
mod share;
use crate::gamebanana::{Kind, Link};
use crate::library::{self,  Mod, Slot, Source};
use crate::net::{self, Progress};
use crate::steam::Game;
use crate::{store, vpk};
use anyhow::{Context, Result, bail};
pub use find::*;
pub use imp::*;
use md5::{Digest, Md5};
pub use prof::*;
use serde_json::Value;
pub use share::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;

const APP: &str = "dev.stormix.deadlock-mod-manager";
const API: &str = "https://api.deadlockmods.app/api/v2/profiles";
const LISTING: &str = ".dmm.json";
const FOLDERS: u64 = 10;
const MAX_STATE: u64 = 256 << 20;

#[derive(Debug, Clone, Default)]
pub struct Found {
    pub profiles: Vec<Profile>,
    about: HashMap<String, Value>,
}

#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub name: String,
    pub active: bool,
    uses: Vec<Use>,
    lost: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Use {
    id: Option<String>,
    from: From,
    on: bool,

    files: Vec<(PathBuf, String, bool)>,
    order: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum From {
    #[default]
    Unknown,
    One {
        file: u64,
        note: String,
    },
    Unclear,
}

impl Profile {
    pub fn mods(&self) -> usize {
        self.uses.len()
    }

    pub fn on(&self) -> usize {
        self.uses.iter().filter(|u| u.on).count()
    }

    pub fn size(&self) -> u64 {
        self.uses.iter().flat_map(|u| &u.files).map(|(pth, ..)| size(pth)).sum()
    }
}
