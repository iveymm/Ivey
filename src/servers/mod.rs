mod ask;
mod file;
mod get;
mod join;
mod keep;
mod list;
mod need;
mod web;

use crate::net::{self, Progress};
use crate::steam::{self, Game};
use crate::store;
use anyhow::{Context, Result, bail, ensure};
pub use ask::*;
pub use file::*;
pub use get::*;
pub use join::*;
pub use keep::*;
pub use list::*;
pub use need::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, UNIX_EPOCH};
use ureq::unversioned::{resolver,  transport};
pub use web::*;

const LIST: &str = "https://api.deadlockmods.app/api/v2/servers?limit=500";
const BOOTSTRAP: &str = "https://api.deadworks.net/api/bootstrap";
const BOOTSTRAP_FILE: &str = "deadworks_mods/pak01_dir.vpk";
const LARGEST: u64 = 4 << 30;
const MOST: u64 = 16 << 30;
const DEFAULT_PORT: u16 = 27015;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct  Server {
    pub name: String,
    pub address: String,
    pub map: String,
    pub region: String,
    pub players: u32,
    pub most: u32,
    pub locked: bool,
}

impl Server {
    pub fn named(&self) -> bool {
        !self.name.is_empty() && !["deadlock", "deadworks server"].contains(&self.name.to_lowercase().as_str())
    }
}
