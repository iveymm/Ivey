mod clean;
mod mount;
mod save;
mod sets;
use crate::kv::{self, Node, Value};
use anyhow::{Context, Result, bail};
pub use clean::*;
pub use mount::*;
pub use save::*;
pub use sets::*;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::ops::Range;
use std::path::Path;

const MOUNT_START: &str = "// ivey - Start";
const MOUNT_END: &str   = "// ivey - End";

const SET_START: &str = "// ivey settings - Start";
const SET_END: &str = "// ivey settings - End";
const WAS: &str = "// ivey was\t";
const ADDED: &str = "// ivey added";
const OFF: &str = "// ivey off\t";
const OFF_FENCED: &str = "// ivey off (DMM)\t";
const PATH_SEP: &str = " > ";
pub type Setting = (Vec<String>, String);

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Edits {
    pub mounts: Vec<String>,
    pub settings: Vec<Setting>,
    pub without_dmm: bool,
    pub servers: bool,
}

const SERVERS: [(&str, &str); 2] = [("game", "citadel/deadworks_mods"), ("addonroot", "citadel/deadworks_addons")];

fn broken1() -> anyhow::Error   {
    anyhow::anyhow!(tr!(
        "ivey's lines in gameinfo.gi were changed by something else. In Steam, open Deadlock's Properties, Installed Files, and choose Verify integrity of game files"
    ))
}

fn lns1(src: &[u8]) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    src.split_inclusive(|b| *b == b'\n').map(move |line| {
        let strt = at;
        at += line.len();
        strt..at
    })
}

fn trimm<'a>(src: &'a [u8], line:   &Range<usize>) -> &'a [u8] {
    src[line.clone()].trim_ascii()
}
