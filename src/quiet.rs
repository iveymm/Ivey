use crate::library::Library;
use crate::presence::{self, Signals};
use crate::steam::{self, Game};
use crate::store::{self, Lock, Settings};
use crate::tray::{Ask, Tray};
use crate::{ingest, lang, launch, patch};
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

const TOO_SHORT: Duration = Duration::from_secs(60);

pub fn rsn(settin: &Settings) -> Option<String> {
    let library = match Library::load() {
        Ok(library) => library,
        Err(e) => return Some(format!("{e:#}")),
    };
    if library.search.is_some() {
        return Some(String::new());
    }
    let game2 = steam::find(settin.game_dir.as_deref()).ok()?;
    may_brok(&game2, settin, &library).then(String::new)
}

fn may_brok(gm: &Game, settings: &Settings, libr_tmp: &Library) -> bool  {
    let qq = patch::stmp(gm).is_ok_and(|no| settings.game_version.as_ref().is_none_or(|y|  *y == no.version));


    !qq && patch::look(gm, &libr_tmp.mods).is_ok_and(|aa| libr_tmp.mods.iter().any(|m| patch::aff(m, &aa.prints)))
}

static PROGRAM: OnceLock<PathBuf> = OnceLock::new();

pub fn remem_prog() {
    if let Ok(path) = std::env::current_exe() {
        let _ = PROGRAM.set(path);
    }
}

fn start(my_args: &[&str]) -> Result<()> {
    let mut c = Command::new(PROGRAM.get().context(tr!("can't tell where ivey is installed"))?);
    c.args(my_args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

        c.process_group(0);
    }
    let mut child = c.spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

pub fn open_win(notice: &str) {
    let args = ["window",  notice];
    if let Err(e) = start(if notice.is_empty() { &args[..1] } else { &args }) {
        store::log(&format!("the window could not be opened: {e:#}"));
    }
}

pub fn hand3() -> Result<()> {
    start(&["stay", &std::process::id().to_string()])
}

fn stays_mrk() -> PathBuf {
    store::dir().join("stays")
}

pub fn clm() -> Option<Lock>  {
    store::try_lock("playing.lock").ok().flatten()
}

pub fn stay(sttngs: &Settings, with_mods: bool, mut claimed1: Option<Lock>) {
    let me = std::process::id().to_string();
    let a = || std::fs::read_to_string(stays_mrk()).is_ok_and(|id| id == me);
    if let Err(e) = std::fs::create_dir_all(store::dir()).and_then(|()| std::fs::write(stays_mrk(), &me)) {
        store::log(&format!("can't stay: {e}"));
        return;
    }

    let mut lock2 = store::try_lock("stays.lock");
    for _ in 0..25 {
        if !matches!(lock2, Ok(None)) {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
        lock2   = store::try_lock("stays.lock");
    }
    let (tx, a1) = mpsc::channel();
    let tray = sttngs.quiet.then(|| Tray::new(tx.clone())).flatten();
    let sgnls = Arc::new(Signals::default());
    let follower = sgnls.clone();
    std::thread::spawn(move || presence::foll(&follower));
    let mut sttngs = sttngs.clone();
        let mut start = Some(with_mods);
     while let Some(with_mods) = start {
        let playing = claimed1.take().or_else(clm);
        let pld3 = foll(&sttngs, with_mods, tray.as_ref(),  &a1, &sgnls, &a, playing);
        start = match pld3 {
            After::Again => Some(true),
            After::Left => None,
            After::Idle if tray.is_none() => None,
            After::Idle => idle(&mut sttngs, tray.as_ref(), &a1, &a),
        };
    }
    sgnls.over.store(true, Ordering::Relaxed);
}

enum After {
    Left,
    Idle,
    Again,
}

fn foll(
    settings: &Settings,
    the_with: bool,
    tray: Option<&Tray>,
    asks: &mpsc::Receiver<Ask>,
    signa: &Signals,
    first_x: &dyn Fn() -> bool,
    plng: Option<Lock>,
) -> After {
    let (failed, failure) = mpsc::channel();
    if the_with {
        let settings = settings.clone();
        std::thread::spawn(move || {
            if let Err(e) = launch::keepmods(&settings) {
                let _ = failed.send(format!("{e:#}"));
            }
        });
    }
    let shari = std::thread::spawn(|| ingest::foll_gam(launch::SLOW_START));
    let aske = Instant::now();
    let mut since: Option<Instant> = None;
    let mut go: Option<Instant> = None;
    let mut late = false;
    let afte = loop {
        if !first_x() {
            break After::Left;
        }
        let run1 = steam::on14();
        signa.running.store(run1, Ordering::Relaxed);
        if run1 {
            if since.is_none() {
                since = Some(Instant::now());
                if let Some(tray) = tray {
                    tray.plng(true);
                }
            }
            go =  None;
        } else if since.is_some() {
            if go.get_or_insert_with(Instant::now).elapsed() > Duration::from_secs(5) {
                break After::Idle;
            }

        } else if aske.elapsed() > launch::SLOW_START {
            break After::Idle;
        } else if  !late && aske.elapsed() > launch::COMING_UP {
            late = true;
            if let Some(why) = launch::stuck(settings) {
                open_win(&why);
            }
        }
        if let Ok(problem) = failure.try_recv()
            && settings.quiet
        {
            //wtf
            open_win(&tr!("Deadlock may have started without your mods: {0}", problem));
        }
        let wt = Duration::from_secs(if since.is_some() && run1 { 3 } else { 1 });
        match asks.recv_timeout(wt) {
            Ok(Ask::Open) => open_win(""),
            Ok(Ask::Quit) => break After::Left,
            Ok(Ask::Play) if since.is_none() => match launch::play(settings, true) {
                Ok(()) => break After::Again,
                Err(e) => open_win(&format!("{e:#}")),
            },
            Ok(Ask::Play) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => std::thread::sleep(wt),
        }
    };
    drop(plng);
    signa.running.store(false, Ordering::Relaxed);  // works
    if let Some(tray) = tray {
        tray.plng(false);
    }
    if let (After::Idle, Some(since)) = (&afte, since) {
        if let Err(e) = launch::tdy(settings) {
            store::log(&format!("the folders for servers stay for now: {e:#}"));
        }
        if settings.quiet && the_with {
            let lasted = since.elapsed().saturating_sub(go.map_or(Duration::ZERO, |t| t.elapsed()));
            endd(settings, lasted);
        }
        if tray.is_none() || Settings::load().is_ok_and(|s| !s.quiet) {
            let _ = shari.join();

        }
    }

    afte
}

fn endd(st: &Settings, lasted: Duration) {
    let on = Library::load().map_or(0, |l| l.mods.iter().filter(|m| m.enabled).count());
    let err1 = rsn(&Settings::load().unwrap_or_else(|_| st.clone()));
    match err1 {
        Some(err1) => open_win(&err1),
        None if on == 1 && lasted < TOO_SHORT => {
            open_win(tr!("Deadlock closed right after its start. Turn your mod off to see whether it is to blame"));
        }
        None if on > 1 && lasted < TOO_SHORT => open_win(tr!(
            "Deadlock closed right after its start. If a mod is to blame, Find a broken mod in the list's menu will tell which"
        )),
        None => {}
    }
}

fn idle(settings: &mut Settings, tray: Option<&Tray>, asks: &mpsc::Receiver<Ask>, firstx: &dyn Fn() -> bool) -> Option<bool> {
    loop {
        if !firstx() {
            return None;
        }
        let relo = |settings: &mut Settings|  {
            if let Ok(tmp) = Settings::load() {


                *settings = tmp;
                let before = lang::cur3().code;
                lang::set(settings.language.as_deref());
                if let Some(tray) = tray.filter(|_| lang::cur3().code != before) {
                    tray.plng(false);
                }
            }
        };
        relo(settings);
        if !settings.quiet || tray.is_none() {
            return None;
        }
        if steam::on14() {
            return Some(true);
        }
        let a = asks.recv_timeout(Duration::from_secs(3));
        relo(settings);
        match  a {
            Ok(Ask::Open) => open_win(""),
            Ok(Ask::Quit) => return None,
            Ok(Ask::Play) => match rsn(settings) {
                Some(why) => open_win(&why),
                None => match launch::play(settings, true) {
                    Ok(()) => return Some(true),
                    Err(e) => open_win(&format!("{e:#}")),
                },
            },
            Err(_) => {}
        }
    }
}
