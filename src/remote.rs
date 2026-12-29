use crate::gamebanana::{self, Link};
use crate::{oneclick, store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

pub const EVERY: Duration = Duration::from_secs(5 * 60);
const TRIES: u8 = 5;

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pair {
    pub member: u64,
    pub name: String,
    pub key: String,
}

fn path() -> PathBuf {
    store::dir().join("remote.json")
}

fn leftp() -> PathBuf {
    store::dir().join("remote-left.json")
}

pub fn load() -> Result<Option<Pair>> {
    store::load(&path())
}

pub fn save(p: &Pair) -> Result<()> {
    let _guard = store::lock("remote.lock")?;
    #[cfg(unix)]
    let mode = Some(std::os::unix::fs::PermissionsExt::from_mode(0o600));
    #[cfg(not(unix))]
    let mode = None;
    std::fs::create_dir_all(store::dir())?;
    Ok(crate::gameinfo::repl(&path(), &serde_json::to_vec_pretty(p)?, mode)?)
}

pub fn unpair() -> Result<()> {
    let _guard = store::lock("remote.lock")?;
    for p in [path(), leftp()] {
        match std::fs::remove_file(p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    Ok(())
}

pub type Left = Vec<(String, u8)>;

pub fn ask(p: &Pair) -> Result<Left> {
    let (status, v) = gamebanana::ask_remote(p.member, &p.key, oneclick::ALIAS)?;
    if let Some(code) = v["_sErrorCode"].as_str() {
        bail!(tr!("GameBanana refused the link to your account ({0}). Unlink it here, then pair again", code));
    }
    let v = gamebanana::acc1(status, v)?;
    let entries = v.as_array().context(tr!("GameBanana sent an unexpected answer"))?;
    ensure!(entries.len() <= 1000, tr!("GameBanana sent an unexpected answer"));
    let mut received = Vec::with_capacity(entries.len());
    for e in entries {
        let e = e.as_str().context(tr!("GameBanana sent an unexpected answer"))?;
        ensure!(e.len() <= 2048, tr!("GameBanana sent an unexpected answer"));
        received.push(e);
    }
    let _guard = store::lock("remote.lock")?;
    if load()?.as_ref() != Some(p) { return Ok(Vec::new()) }
    let mut left: Left = store::load(&leftp())?.unwrap_or_default();
    for e in received {
        if left.iter().all(|(o, _)| o != e) {
            left.push((e.to_owned(), 0));
        }
    }
    keep(&left)?;
    Ok(left)
}

pub fn keep_for(p: &Pair, left: &Left) -> Result<()> {
    let _guard = store::lock("remote.lock")?;
    if load()?.as_ref() == Some(p) { keep(left)? }
    Ok(())
}

pub fn keep(left: &Left) -> Result<()> {
    if left.is_empty() && !leftp().exists() {
        return Ok(());
    }
    store::save(&leftp(), left)
}

pub fn links(left: &Left) -> Vec<Link> {
    left.iter().filter_map(|(e, _)| oneclick::entry(e)).collect()
}

pub fn again(left: Left, bad: &[Link]) -> Left {
    let f = |(e, n): (String, u8)| {
        let link = oneclick::entry(&e)?;
        if bad.contains(&link) {
            let next = n.saturating_add(1);
            (next < TRIES).then_some((e, next))
        } else {
            Some((e, n))
        }
    };
    left.into_iter().filter_map(f).collect()
}
