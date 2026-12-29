use crate::gamebanana::{self, Link};
use crate::{oneclick, store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

// gamebanana asks for 5 minutes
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

// they hand each mod out once, so it goes to disk first
pub fn ask(p: &Pair) -> Result<Left> {
    let (status, v) = gamebanana::ask(&format!("RemoteInstall/{}/{}/{}", p.member, p.key, oneclick::ALIAS), &[])?;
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
    // Do not hold the lock over a network request. Recheck ownership after it:
    // an unlink or new pairing may have happened while the server replied.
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
    // Keep accepted downloads until a later library read confirms installation.
    // Queueing a task is not the same as successfully installing it.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_budget_drops_bad_or_unparseable_links_but_keeps_other_pending() {
        let bad = "https://gamebanana.com/mmdl/12,Mod,34".to_owned();
        let good = "https://gamebanana.com/mmdl/56,Mod,78".to_owned();
        let link = oneclick::entry(&bad).unwrap();
        assert_eq!(again(vec![(bad, TRIES - 1), (good.clone(), 0), ("malformed".into(), 0)], &[link]), vec![(good, 0)]);
    }

    #[test]
    fn pending_download_survives_until_installed() {
        let url = "https://gamebanana.com/mmdl/12,Mod,34".to_owned();
        let link = oneclick::entry(&url).unwrap();
        assert_eq!(again(vec![(url.clone(), 0)], &[]), vec![(url.clone(), 0)]);
        assert_eq!(again(vec![(url.clone(), 0)], &[link]), vec![(url, 1)]);
    }
}
