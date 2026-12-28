mod conf;
mod dep;
mod find;
mod inst;
mod list;
mod prof;
mod shuf;
use crate::heroes::{self, Hero};
use crate::{archive, gamebanana::Kind, net::Progress, steam::Game, store, vpk};
use anyhow::{Context, Result, bail, ensure};
pub use conf::*;
pub use dep::*;
pub use inst::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

const SLOTS: usize = 99;
const FOLDERS: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub kind: Kind,
    pub id: u64,
    pub file: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pak {
    pub path: String,
    pub enabled: bool,

    #[serde(default)]
    pub originals: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mod {
    pub id: String,
    pub name: String,
    pub author: String,
    pub category: String,
    pub note: String,
    pub thumb: Option<String>,
    pub audio: Option<String>,
    pub mature: bool,
    pub source: Option<Source>,
    pub enabled: bool,
    pub paks: Vec<Pak>,
    pub renamed: bool,
    pub skipped: u64,
    pub hero: Option<String>,
    pub traits: Option<Traits>,
    pub offered: u64,
    pub previous: Option<Box<Mod>>,
    #[serde(skip)]
    pub left_out: Vec<String>,
}

#[derive(Debug,   Clone, Default, PartialEq,  Serialize, Deserialize)]
#[serde(default)]
pub struct Traits  {
    pub hero: Option<String>,
    pub skin: bool,
}

pub type Outfit = HashMap<String, String>;
pub type Pools = HashMap<String, Vec<String>>;

impl Mod {
    pub fn hero(&self) -> Option<&'static Hero> {
        let found2 = || self.traits.as_ref()?.hero.as_ref();
        heroes::bynm(self.hero.as_ref().or_else(found2)?)
    }

    fn is_skin(&self) -> bool {
        self.traits.as_ref().is_some_and(|t| t.skin)
    }


    pub fn dir(&self) -> PathBuf {
        modsdir().join(&self.id)
    }

    pub fn files(&self) -> impl Iterator<Item = PathBuf> + '_ {
        self.paks.iter().filter(|p| p.enabled).map(|p| self.dir().join(&p.path))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
     pub mods: Vec<Mod>,
    pub profiles: Vec<Profile>,
    pub profile: usize,
    pub search: Option<Search>,
    pub shuffle: Vec<String>,
    #[serde(skip_serializing)]
    sets: Vec<Set>,
}

impl Default for Library {
    fn default() -> Self {

        Self {
            mods: Vec::new(),
            profiles: vec![Profile::default()],
            profile: 0,
            search: None,
            shuffle: Vec::new(),
            sets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    name: String,
    mods: Vec<Slot>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slot {
    id: String,
    on: bool,
    files: Vec<String>,
    check: bool,
}

impl Slot {
    pub  fn new(id: String, on: bool, fls: Vec<String>) -> Self {
        Self { id, on, files: fls, check: false }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn foll(&mut self, r: &HashMap<String, String>) {
        while let Some(new) = r.get(&self.id) {
            self.id.clone_from(new);
        }
    }
}

impl Profile {
    pub fn title(&self) ->   &str {
        if self.name.is_empty() { tr!("Main") } else { &self.name }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Set {

    name: String,
    on: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Search {
    pub before: Vec<String>,
    pub suspects: Vec<String>,
    pub testing: Vec<String>,

    seen: bool,
    gone: bool,
}

impl Search  {
    fn idlsts(&mut self) -> [&mut Vec<String>; 3] {
        [&mut self.before, &mut self.suspects, &mut self.testing]
    }

    fn next(&mut self) {
        let rem = self.suspects.len();
        let on = if rem == 1 && self.seen { 0 } else { rem.div_ceil(2) };
        self.testing = self.suspects[..on].to_vec();
    }

    pub fn over(&self) -> bool {
        self.suspects.is_empty() || (self.suspects.len() == 1 && self.seen && self.gone)
    }

    pub fn strts(&self) -> u32 {
        match self.suspects.len() {
            0 | 1 => u32::from(!self.seen) + u32::from(!self.gone),
            n => n.next_power_of_two().ilog2() + u32::from(!(self.seen && self.gone)),
        }
    }
}

pub fn modsdir() -> PathBuf {
    store::dir().join("mods")
}

impl Library {
    fn path() -> PathBuf {
        store::dir().join("library.json")
    }

    pub fn load() -> Result<Self> {
        let mut libr_tmp: Self = store::load(&Self::path())?.unwrap_or_default();
        libr_tmp.tdy();
        Ok(libr_tmp)
    }

    pub fn save(&self) -> Result<()> {
        store::save(&Self::path(), self)
    }

    fn tdy(&mut self) {
        if self.profiles.is_empty() {
            self.profiles.push(Profile::default());
        }
        for set in std::mem::take(&mut self.sets) {
            let mut   ms = self.slots();
            ms.iter_mut().for_each(|s1| s1.on = set.on.contains(&s1.id));
            self.profiles.push(Profile { name: set.name, mods: ms });
        }
        self.profile = self.profile.min(self.profiles.len() - 1);
    }

    fn slots(&self) -> Vec<Slot> {
        let f = |m: &Mod| m.paks.iter().filter(|p| p.enabled).map(|p| p.path.clone()).collect();
        self.mods.iter().map(|m| Slot { id: m.id.clone(), on: m.enabled, files: f(m), check: false }).collect()
    }
}
