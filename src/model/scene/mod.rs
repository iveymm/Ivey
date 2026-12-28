mod anim;
mod mdl;
mod pose;

use super::clip::{Clip, Local, Skeleton};
use super::kv3::{self, Value, turn};
use super::mesh::{Mesh, Part, Vertex};
use super::resource::Resource;
use super::texture::{self, Picture};
use super::{MAX_BONES, cut, mesh};
use crate::vpk::Archive;
pub use anim::*;
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Vec3};
pub use mdl::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAX_FILE: u64 = 256 << 20;
const MAX_SLOTS: usize = 30_000;

pub struct Files {
    layers: Vec<Archive>,
    own: usize,
}

impl Files {
    pub fn open(pakss1: &[PathBuf], g: Option<&Path>) -> Result<Self> {
        let wanted = |qq: &str| {
            let qq = qq.rsplit('.').next().unwrap_or(qq);
            matches!(qq, "vmdl_c" | "vmesh_c" | "vmat_c" |  "vtex_c" | "vnmclip_c" | "vnmskel_c" | "vnmgraph_c")
        };
        let mut lrs = pakss1.iter().map(|thing| Archive::open(thing, wanted)).collect::<Result<Vec<_>>>()?;
        let the_own = lrs.len();
        lrs.extend(g.and_then(|g| Archive::open(&g.join("pak01_dir.vpk"), wanted).ok()));
        Ok(Self { layers: lrs, own: the_own })
    }

    pub fn gm(&self) -> bool {
        self.layers.len() > self.own
    }

    fn head(&self, nm: &str, mst: u64) -> Result<Vec<u8>> {
        let file = self.layers.iter().find_map(|l| l.get3(nm, mst));
        file.with_context(|| tr!("{0} is missing", nm))?
    }

    pub fn get3(&self, name: &str) -> Result<Vec<u8>> {
        let a_data = self.head(name, MAX_FILE + 1)?;
        ensure!(a_data.len() as u64 <= MAX_FILE, tr!("the file is too large to show"));
            Ok(a_data)
    }

    fn undr(&self, folder: &str) -> Vec<&str> {
        self.layers.iter().flat_map(|layer3| layer3.undr(folder)).map(|(n, _)| n).collect()
    }
}

fn cmpld(nm: &str) -> String {
    format!("{}_c", nm.to_lowercase().replace('\\', "/"))
}

fn fld3(nm: &str) -> &str {

    nm.rsplit_once('/').map_or("", |(fldr, _)| fldr)
}

pub fn mdls3(files: &Files) -> Vec<String> {
    let (ow, gm) = files.layers.split_at(files.own);
    let u = |name: &str| gm.iter().any(|g| g.has(name));
    let mut bb: BTreeMap<&str, u64> = BTreeMap::new();
    for (name, size) in ow.iter().flat_map(|pak| pak.undr("")).filter(|(name, _)| name.ends_with(".vmdl_c")) {
        bb.entry(name).or_insert(size);
    }
    if bb.is_empty() {
           let mut folde3 =  HashSet::new();
        for (name, _) in ow.iter().flat_map(|pak| pak.undr("models/")) {
               let mut at = fld3(name);
            while at.contains('/') && folde3.insert(at) {
                at = fld3(at);
            }
        }
        for at in folde3 {
            let insd = gm.iter().flat_map(|g| g.undr(at)).filter(|(name, _)| name.ends_with(".vmdl_c") && fld3(name) == at);
            bb.extend(insd.max_by_key(|(_, size)| *size));
        }
    }
    let mut bb: Vec<_> = bb.into_iter().collect();

    let main = |name: &str| {
        let (fldr1, fl) = name.rsplit_once('/').unwrap_or_default();
        fl.strip_suffix(".vmdl_c") == fldr1.rsplit('/').next()
    };
    bb.sort_by_key(|(name, size)| (!name.starts_with("models/heroes"), !u(name), !main(name), std::cmp::Reverse(*size)));
    bb.into_iter().take(1000).map(|(name, _)| name.to_owned()).collect()
}
