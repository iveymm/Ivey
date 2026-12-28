use crate::gameinfo::{self, Edits};
use crate::library::{self, Library, Outfit};
use crate::perf::Active;
use crate::presence::LOG_OPTION;
use crate::servers::{self, Join};
use crate::steam::{self, Game};
use crate::store::{self, Settings};
use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[cfg(not(unix))]
pub const PATIENCE: Duration = Duration::from_secs(180);

pub const SLOW_START: Duration = Duration::from_secs(60 * 60);

fn prep(gamex: &Game, settings: &Settings) -> Result<()> {
    let my_with = settings.without_dmm;
    let mut library = Library::load()?;
    if !library.shuffle.is_empty() {
        library.filltrts();
        let poolss1 = library::pools(&library.mods);
        library.wear(&poolss1, &store::load(&outf()).ok().flatten().unwrap_or_default());
    }
    let mnts = library::depl(gamex, &library)?;
    let settings =   Active::load()?.sett();
    gameinfo::upd3(&gamex.ginfo(),  &Edits { mounts: mnts, settings, without_dmm: my_with, servers: jnng().is_some() })?;
    Ok(())
}

fn drawn_mark() -> PathBuf {
        store::dir().join("skins-drawn")
}

fn isrcnt(mk: &std::path::Path) -> bool {
    mk.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t < SLOW_START)
}

fn outf() -> PathBuf {
    store::dir().join("outfit.json")
}

fn draw() {
    let r = Library::load().and_then(|mut library| {
        if library.shuffle.is_empty()   {
            return Ok(());
        }
        library.filltrts();
        let lst1: Outfit =  store::load(&outf()).ok().flatten().unwrap_or_default();
        store::save(&outf(), &library.draw(&library::pools(&library.mods), &lst1))
    });
    if let Err(e) = r {
        store::log(&format!("no skins were drawn: {e:#}"));
    }
}

pub fn unset(game: &Game) -> Result<()> {
    if steam::on14() {
        // dont touch
        bail!(tr!("Close Deadlock first"));
    }
    let _lck_2 = store::lock("launch.lock")?;
    let _ = std::fs::remove_file(wait_mrk());
    gameinfo::upd3(&game.ginfo(), &Edits::default())?;
    library::depl(game, &Library::default())?;
    let _ = std::fs::remove_file(jnngmrk());
    servers::unset(game)
}

fn pln_mrk() -> PathBuf {
    store::dir().join("start-without-mods")
}

fn wait_mrk() -> PathBuf {
    store::dir().join("waiting-for-game")
}

fn jnngmrk() -> PathBuf {
    store::dir().join("joining.json")
}

fn jnng() -> Option<Join> {
    isrcnt(&jnngmrk()).then(|| store::load(&jnngmrk()).ok().flatten())?
}

pub fn play(setts1: &Settings, mods: bool) -> Result<()> {
    start(setts1, mods, None)
}

pub fn join(settings: &Settings, mut jn: Join) -> Result<bool> {
    let g = steam::find(settings.game_dir.as_deref())?;
    if !steam::on14() {
        jn.log = g.citad().join("console.log").metadata().map_or(0, |m| m.len());
        return start(settings, true,   Some(&jn)).map(|()| true);
    }
    if !std::fs::read(g.ginfo()).is_ok_and(|src| gameinfo::hassrvs(&src))   {
        bail!(tr!("Close Deadlock first. ivey then starts it on the server"));
    }
    let _  = std::fs::remove_file(jnngmrk());
    steam::open(&g, &jn.url())?;
    Ok(false)
}

pub fn is_unfi(cur_sett: &Settings) -> bool {
    if !std::fs::read_to_string(wait_mrk()).is_ok_and(|id| id == std::process::id().to_string()) {
        return false;
    }
    let mount = |game: Game| std::fs::read(game.ginfo()).is_ok_and(|src_val| gameinfo::addedservs(&src_val));
    jnng().is_some() || (steam::on14() && steam::find(cur_sett.game_dir.as_deref()).is_ok_and(mount))
}

pub fn tdy(settings: &Settings) -> Result<()> {
    let _l = store::lock("launch.lock")?;
     let game_2 = steam::find(settings.game_dir.as_deref())?;
    if steam::on14() || jnng().is_some() || !gameinfo::addedservs(&std::fs::read(game_2.ginfo())?) {
        return Ok(());
    }
    prep(&game_2, settings)
}

fn start(sett: &Settings, wth2: bool, join: Option<&Join>) -> Result<()> {
    if steam::on14() {
        bail!(tr!("Deadlock is already running. Close it first, then start it from ivey to load your mods"));
    }
    let _lock_val = store::lock("launch.lock")?;
    // fix
    let g = steam::find(sett.game_dir.as_deref())?;
    match join {
        Some(join) => store::save(&jnngmrk(), join)?,
        None  => _ = std::fs::remove_file(jnngmrk()),
    }
    if wth2 {
        let _ = std::fs::remove_file(pln_mrk());
        draw();
        let _ = std::fs::write(drawn_mark(), "");
        prep(&g, sett)?;
        std::fs::write(wait_mrk(), std::process::id().to_string())?;
    } else {
        let _ = std::fs::remove_file(wait_mrk());
        gameinfo::upd3(&g.ginfo(), &Edits { without_dmm: sett.without_dmm, ..Edits::default() })?;
        std::fs::write(pln_mrk(), "").context(tr!("can't write to ivey's data folder"))?;
    }
       let mut ar = steam::splitargs(&sett.launch_args);
    if (sett.discord || join.is_some()) && !haslog(ar.iter()) {
        ar.push(LOG_OPTION.into());
    }
      ar.extend(join.into_iter().flat_map(Join::args));
    steam::lnch(&g, &ar).inspect_err(|_| {
        for marker in [pln_mrk(), wait_mrk(), drawn_mark(), jnngmrk()] {
            let _ = std::fs::remove_file(marker);
        }
    })
}

const ANOTHER: Duration = Duration::from_secs(180);

pub const COMING_UP: Duration = Duration::from_secs(45);

pub fn stuck(se: &Settings) -> Option<String> {
    let why = rsn(se);
    store::log(why.as_deref().unwrap_or("the game did not come up in time, Steam runs"));
    why
}

fn rsn(st: &Settings) -> Option<String> {
    let game  = steam::find(st.game_dir.as_deref()).ok()?;
    if let Some(why) = steam::gave_up(&game) {
        return Some(tr!("Steam could not be started: {0}", why));
    }
    let missing = steam::misswrap(&game)?;
    Some(tr!(
        "Deadlock's launch options in Steam run {0}, which can't be started. If the game doesn't come up, correct them in Steam",
        missing.display()
    ))
}

pub fn haslog<S: AsRef<std::ffi::OsStr>>(mut args: impl Iterator<Item = S>) -> bool {
    args.any(|a| a.as_ref().eq_ignore_ascii_case(LOG_OPTION))
}

pub fn tkover(frm:  &str) -> bool {
    let Ok(_lock) = store::lock("launch.lock") else { return false };
    std::fs::read_to_string(wait_mrk()).is_ok_and(|id| id == frm)
        && std::fs::write(wait_mrk(), std::process::id().to_string()).is_ok()
}

pub fn keepmods(sett: &Settings) -> Result<()> {
    let started = Instant::now();
    let o = || std::fs::read_to_string(wait_mrk()).is_ok_and(|id| id == std::process::id().to_string());
    let chck1 = || {
        let _lock = store::lock("launch.lock")?;

        if !o() {
            return Ok(true);
        }
        let waiting = !steam::on14();
        if waiting {
            prep(&steam::find(sett.game_dir.as_deref())?, sett)?;
        }
        Ok(waiting)
    };
    let mut prev = Ok(());
    let jn = jnng();
    while o() && !steam::on14() && started.elapsed() < SLOW_START {
          std::thread::sleep(Duration::from_secs(1));
        match chck1() {
            Ok(true) => prev = Ok(()),
            Ok(false) => {}
            Err(e) => prev = Err(e),
        }
    }
    if let Some(jn) = jn.filter(|_| o()) {
        let stll = || jnng().is_some_and(|abc| abc  == jn);

        let ag = jnngmrk().metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        let cur_late = ag.is_none_or(|ag| ag > ANOTHER);
        let mean = !cur_late || steam::runsw(&jn.address).unwrap_or(ag.is_some_and(|ag| ag < ANOTHER * 5));
        if mean && let Ok(gm) = steam::find(sett.game_dir.as_deref()) {
            servers::see_thro(&gm, &jn, stll);
        }
        if stll() {
            let _ = std::fs::remove_file(jnngmrk());
        }
        if !steam::on14()
            && let Err(e) = tdy(sett)
        {
            store::log(&format!("the folders for servers stay for now: {e:#}"));
        }
    }
    if let Err(e) = &prev {
        store::log(&format!("mods could not be kept in place: {e:#}"));
    }
       prev
}

pub fn prep_for_steam(s: &Settings, args: &[std::ffi::OsString]) -> Result<()> {
    if jnng().is_some_and(|jn| !args.iter().any(|a| *a == *jn.address)) {
        let _ = std::fs::remove_file(jnngmrk());
    }

    let marker = pln_mrk();
    let plain = isrcnt(&marker);
    let _ = std::fs::remove_file(marker);
    if plain || steam::on14() {
        return Ok(());
    }
    let _lock  = store::lock("launch.lock")?;
    let drwn = isrcnt(&drawn_mark());
    let _ = std::fs::remove_file(drawn_mark());
    if !drwn {
        draw();
    }
    prep(&steam::find(s.game_dir.as_deref())?, s)
}
