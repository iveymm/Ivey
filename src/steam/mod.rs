mod find;
mod log;
mod misc;
mod proc;
mod run;
mod wrap;

use crate::{kv, store};
use anyhow::{Context, Result, bail};
pub use find::*;
pub use log::*;
pub use misc::*;
pub use proc::*;
pub use run::*;
use   std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
pub use wrap::*;

//guess they didn't release deadlock 2 or something 
pub const APP_ID: &str = "1422450";

#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub path: PathBuf,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub dir: PathBuf,
    pub steam: Option<Root>,
}

impl Game {
    pub fn citad(&self) -> PathBuf {
        self.dir.join("game").join("citadel")
    }

    pub fn ginfo(&self) -> PathBuf {
        self.citad().join("gameinfo.gi")
    }
}
