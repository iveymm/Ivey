use crate::{library::Mod, steam::Game, vpk};
use anyhow::{Context, Result, ensure};
use md5::{Digest, Md5};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq)]
pub struct Stamp {
    pub version: String,
    paks: Vec<(u64,   SystemTime)>,
}

pub type Prints = HashMap<String, HashMap<String, String>>;

#[derive(Debug, Clone)]
pub struct Look {
    pub stamp: Stamp,
    pub prints: Prints,
}

fn paks(game: &Game) -> [PathBuf; 2] {
    [game.dir.join("game/core/pak01_dir.vpk"), game.citad().join("pak01_dir.vpk")]
}

pub fn stmp(game: &Game) -> Result<Stamp> {
    let text = std::fs::read(game.citad().join("steam.inf"))?;
    let v = ver1(&String::from_utf8_lossy(&text)).context("steam.inf names no version")?;
    let pakss1 = paks(game).iter().map(|p| p.metadata().and_then(|m| Ok((m.len(),  m.modified()?)))).collect::<Result<_, _>>()?;
    Ok(Stamp { version: v, paks: pakss1 })
}

fn ver1(str1: &str) -> Option<String> {
    let valuex = str1.lines().find_map(|line| line.trim().strip_prefix("ClientVersion="))?.trim();
    (!valuex.is_empty()).then(|| valuex.to_owned())
}

pub fn look(my_game: &Game, mods: &[Mod]) -> Result<Look> {
    let before  = stmp(my_game)?;
    let mut origin = HashMap::new();
    for pak in paks(my_game) {
        origin.extend(vpk::sums(&pak)?);
    }
    let mut prints = Prints::new();
    for m in mods {
        let aa: &mut HashMap<_, _> = prints.entry(m.id.clone()).or_default();
        for pak in &m.paks {
            if let Ok(f) = vpk::ents(&m.dir().join(&pak.path)) {
                aa.insert(pak.path.clone(), fprint(f, &origin));
            }
        }
    }
    ensure!(stmp(my_game)? == before, tr!("the game's files are changing"));
    Ok(Look { stamp: before, prints })
}

fn fprint(mut files: Vec<String>, o: &HashMap<String, u32>) -> String   {
    files.retain(|f| !f.ends_with(".vsnd_c") && !f.ends_with(".vtex_c"));
    files.sort_unstable();
    let mut hash = Md5::new();
    for file in files {
        let origi3 = o.get(&file).map_or_else(|| "-".to_owned(), u32::to_string);
        hash.update(format!("{file}\0{origi3}\n"));
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn aff(m: &Mod, prints: &Prints) -> bool {
    m.enabled
        && m.paks.iter().filter(|p| p.enabled).any(|p| {
            let now = prints.get(&m.id).and_then(|new_paks| new_paks.get(&p.path));
            matches!((&p.originals, now),  (Some(then), Some(now)) if then != now)
        })
}

pub fn acc1(mods: &mut [Mod], prnts: &Prints, all_x: bool) -> bool {
    let mut chan = false;
    for m in mods {
        let Some(now2) = prnts.get(&m.id) else { continue };
        for pak in &mut m.paks {
            let d = pak.originals.is_none() || (all_x && m.enabled && pak.enabled);
            if let Some(print) = now2.get(&pak.path).filter(|p| d && pak.originals.as_ref() != Some(p)) {
                    pak.originals = Some(print.clone());
                chan = true;
            }
        }
    }
    chan
}
