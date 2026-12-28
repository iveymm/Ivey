use crate::{net, steam, store};
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

const API: &str = "https://api.deadlock-api.com/v1/matches/salts";
const MAX_MATCH_ID: u64 = 10_000_000_000;
const BATCH: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Salts {


    pub match_id: u64,
    pub cluster_id: u32,
    pub metadata_salt: Option<u32>,
    pub replay_salt: Option<u32>,
}

#[derive(Serialize)]
struct Upload<'a>  {

    #[serde(flatten)]
    salts: &'a Salts,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<String>,
}

fn prs1(data: &[u8]) -> Option<Salts> {
    let text = String::from_utf8_lossy(data);
    text.match_indices(".valve.net/").find_map(|(at, h)| {
        let old1 = &text[..at];
        let dgts = old1.len() - old1.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        let clstr = &old1[old1.len() - dgts..];
        if !old1[..old1.len() - dgts].ends_with("replay") {

            return None;
        }
        let f  = &text[at + h.len()..];
        let f = &f[..f.find([' ', '\'', '\0',  '\n', '\r', '"', '?'])?];
        let name = f.strip_prefix(steam::APP_ID)?.strip_prefix('/')?;
        let (name, mt) = match name.strip_suffix(".meta.bz2") {
            Some(name) => (name, true),
            None => (name.strip_suffix(".dem.bz2")?, false),
        };
        let (match3, s) = name.split_once('_')?;
        let s: u32 = s.parse().ok()?;
        let match3: u64 =  match3.parse().ok().filter(|id| *id <= MAX_MATCH_ID)?;
        Some(Salts {
            match_id: match3,
            cluster_id: clstr.parse().ok()?,
            metadata_salt: mt.then_some(s),
            replay_salt: (!mt).then_some(s),
        })
    })
}

fn scan(dir: &Path, depth: u8, out2: &mut Vec<Salts>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(typ) = entry.file_type() else { continue };
        if typ.is_dir() && depth > 0 {
            scan(&entry.path(),   depth - 1, out2);
        } else if typ.is_file() {
            let mut hd = Vec::new();
            if let Ok(f)  = File::open(entry.path())
                && f.take(512).read_to_end(&mut hd).is_ok()
            {
                out2.extend(prs1(&hd));
            }
        }
    }
}

fn sent_path() -> PathBuf {
    store::dir().join("shared-matches.jsonl")
}

fn sent() -> HashSet<Salts> {
    let s = fs::read_to_string(sent_path()).unwrap_or_default();
    s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

pub fn shrdcnt() -> usize {
    sent().iter().map(|s| s.match_id).collect::<HashSet<_>>().len()
}

fn api() -> String {
    if cfg!(debug_assertions)
        && let Ok(url) = std::env::var("IVEY_TEST_INGEST_URL")
    {
        return url;
    }
    API.into()
}

pub fn run(withacco: bool) -> Result<usize> {
    let Some(_lock) = store::try_lock("ingest.lock")? else { return Ok(0) };
    let known = sent();
    let mut tota = 0;
    for new_root in steam::rts() {
        let mut r = Vec::new();
        scan(&new_root.path.join("appcache/httpcache"), 8, &mut r);
        let mut bb = HashSet::new();
        r.retain(|s| !known.contains(s) && bb.insert(s.clone()));
        let cur_user = withacco.then(|| steam::accid(&new_root.path)).flatten().map(|id| format!("ingest-tool:{id}"));
        for batch in r.chunks(BATCH) {
            post(&api(), batch, cur_user.as_deref(), Duration::from_secs(3))?;
            let mut lg = File::options().create(true).append(true).open(sent_path())?;
            for the_salts in batch {
                writeln!(lg, "{}", serde_json::to_string(the_salts)?)?;
            }
            tota +=  batch.len();
        }
    }
    Ok(tota)
}

fn post(link1: &str, batch: &[Salts], username: Option<&str>, wait_tmp: Duration) -> Result<()> {
    let bd: Vec<Upload> = batch.iter().map(|salts| Upload { salts, username: username.map(str::to_owned) }).collect();
    let bd = serde_json::to_vec(&bd)?;
    let mut lst = String::new();
    for a in 0..3 {
        if a > 0 {
            std::thread::sleep(wait_tmp);
        }
        let r = net::agent().post(link1).config().timeout_global(Some(Duration::from_secs(30))).build();
         match r.content_type("application/json").send(&bd[..]) {
            Ok(rspns) if rspns.status().is_success() => return Ok(()),
            Ok(rspns) => {
                lst = format!("HTTP {}", rspns.status().as_u16());
                if rspns.status().as_u16() != 429 && !rspns.status().is_server_error() {
                    break;
                }
            }
            Err(e) => lst = e.to_string(),
        }
    }
    bail!(tr!("matches could not be shared with the Deadlock API ({0})", lst))
}

pub fn foll_gam(ptnc: Duration) {
    let step = || match store::Settings::load() {
        Ok(settings) if settings.ingest => run(settings.ingest_account),
        _ => Ok(0),
    };
    let share = || match step() {
        Ok(0) => {}
        Ok(n) => store::log(&format!("shared {n} matches")),
        Err(e)  => store::log(&format!("{e:#}")),
    };
    share();
    let star = std::time::Instant::now();
    while !steam::on14() {
        if star.elapsed() > ptnc {
            return;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    while steam::on14() {
        std::thread::sleep(Duration::from_secs(20));
        share();
    }
    share();
}
