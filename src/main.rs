#![windows_subsystem = "windows"]
#![allow(clippy::disallowed_names)]

#[macro_use]
mod lang;

mod archive;
mod crosshair;
mod discord;
mod dmm;
mod gamebanana;
mod gameinfo;
mod heroes;
mod ingest;
mod kv;
mod launch;
mod library;
mod model;
mod net;
mod oneclick;
mod patch;
mod perf;
mod presence;
mod quiet;
mod remote;
mod servers;
mod shortcut;
mod steam;
mod store;
mod tray;
mod update;
mod ui;
mod vpk;

use std::ffi::OsString;
use std::process::ExitCode;
use store::Settings;

const HELP: &str = "ivey, a mod manager for Deadlock

  ivey                      open the window, or in quiet mode do what ivey play does
  ivey window               open the window
  ivey play                 start Deadlock with your mods, without a window
  ivey play --without-mods  start the unmodified game
  ivey run -- %command%     for Steam's launch options: load mods, then run the command
  ivey ingest               share new matches now, if sharing is on
  ivey <link>               install from a GameBanana 1-click link
  ivey restore              undo every change ivey made to the game folder";

#[cfg(windows)]
fn attcon() {
    use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}
#[cfg(not(windows))]
fn attcon() {}

fn main() -> ExitCode {
    quiet::remem_prog();
    let x1: Vec<OsString> = std::env::args_os().skip(1).collect();
    let ws: Vec<&str> =  x1.iter().map_while(|a| a.to_str()).collect();
    if ws.first() == Some(&"run") {
        return run(&x1[1..]);
    }
    if ws.first() == Some(&"steam-prep") {
        return steam_prep(&x1[1..]);
    }
    let settings = Settings::load().unwrap_or_default();
    lang::set(settings.language.as_deref());
    #[cfg(unix)]
    if matches!(ws.first(), None | Some(&("play" | "window")))
        && let Err(e) = shortcut::keep2()
    {
        store::log(&format!("the program for Steam's launch options could not be written: {e:#}"));

    }
    if x1.is_empty() {
          if settings.quiet && !ui::isopen() && !steam::on14() {
            let claim = quiet::clm();
            if claim.is_some() {
                return play(true, claim);
            }
        }
          return wnd(None);
    }
    if let Some(l) = ws.first().filter(|w| oneclick::is(w)) {
        return wnd(Some((*l).to_owned()));
    }
    //todo
    if !matches!(ws[0], "play" | "window" | "stay") {
        attcon();
    }
    let dn = |result2: anyhow::Result<String>| match result2 {
        Ok(abc) => {
            println!("{abc}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    };
    match ws[..] {
        ["play"] => play(true, quiet::clm()),
        ["play", "--without-mods"] => play(false, quiet::clm()),
        ["window"] => wnd(None),
        ["window", notice_tmp]  => wnd(Some(notice_tmp.to_owned())),
        ["stay", frm2] => {
            let claim = quiet::clm();
            quiet::stay(&settings, launch::tkover(frm2), claim);
            // dont touch
            ExitCode::SUCCESS
        }
        ["ingest"] => dn((|| {
            let settings = Settings::load()?;
            anyhow::ensure!(settings.ingest, tr!("Sharing is off. Turn it on in ivey's Settings first"));
            Ok(format!("Shared {} new matches", ingest::run(settings.ingest_account)?))
        })()),
        ["restore"] => dn((|| {
            launch::unset(&steam::find(Settings::load()?.game_dir.as_deref())?)?;
            Ok("The game folder is back to normal".into())
        })()),
        ["--version" | "-V"] => dn(Ok(format!("ivey {}", env!("CARGO_PKG_VERSION")))),
        ["--help" | "-h" | "help"] => dn(Ok(HELP.into())),
        _ =>   {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }

    }
}

fn play(w: bool, clai: Option<store::Lock>) -> ExitCode {
    let result = Settings::load().and_then(|settings| {
        if settings.quiet
            && w
            && let Some(wh_2) = quiet::rsn(&settings)
        {
            return Ok(Err(wh_2));
        }
        launch::play(&settings, w).map(|()| Ok(settings))
    });
    match result {
        Ok(Ok(settings)) => {
            quiet::stay(&settings, w, clai);
            ExitCode::SUCCESS
        }

         Ok(Err(wh_2)) => {
            drop(clai);
            wnd(Some(wh_2).filter(|text| !text.is_empty()))
        }
        Err(e) => {
            drop(clai);
            let message = format!("{e:#}");
            attcon();
            eprintln!("{message}");
            store::log(&message);
            wnd(Some(message))
        }
    }
}

fn wnd(problem: Option<String>) -> ExitCode {
    let failed = problem.as_ref().is_some_and(|p| !oneclick::is(p));
    match ui::open(problem) {
        Ok(()) if !failed => ExitCode::SUCCESS,
        Ok(()) => ExitCode::FAILURE,
        Err(e) => {
            attcon();
            eprintln!("The window can't be opened: {e}");
            store::log(&format!("window: {e}"));
            ExitCode::FAILURE
        }
    }
}

fn steam_command(argv: &[OsString]) -> Option<(&OsString, &[OsString])> {
    let argv = if argv.first().is_some_and(|a| a == "--") { &argv[1..] } else { argv };
    argv.split_first()
}

// Invoked by the host-side Flatpak wrapper. Never execute Steam's game command
// here: it must retain the host's Steam environment, cwd and process identity.
fn steam_prep(argv: &[OsString]) -> ExitCode {
    let Some((_, rest)) = steam_command(argv) else {
        return ExitCode::from(2);
    };
    let settings = Settings::load().unwrap_or_default();
    if let Err(e) = launch::prep_for_steam(&settings, rest) {
        store::log(&format!("started without updating mods: {e:#}"));
    }
    if settings.discord && !launch::haslog(rest.iter()) {
        println!("log");
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod steam_command_tests {
    use super::steam_command;
    use std::ffi::OsString;

    #[test]
    fn strips_delimiter_but_keeps_game_arguments() {
        let args = ["--", "/game with space", "-condebug"].map(OsString::from);
        let (game, rest) = steam_command(&args).unwrap();
        assert_eq!(game, &OsString::from("/game with space"));
        assert_eq!(rest, &[OsString::from("-condebug")]);
    }

    #[test]
    fn refuses_missing_game_command() {
        assert!(steam_command(&[]).is_none());
        assert!(steam_command(&[OsString::from("--")]).is_none());
    }
}

fn run(argv: &[OsString]) -> ExitCode {
    let Some((p, rest)) = steam_command(argv) else {
        attcon();
        eprintln!("{HELP}");
        return ExitCode::from(2);
    };
    let settings = Settings::load().unwrap_or_default();
    if let Err(e) = launch::prep_for_steam(&settings, rest) {
        store::log(&format!("started without updating mods: {e:#}"));
    }
    let mut cmd = std::process::Command::new(p);
    cmd.args(rest);
    if settings.discord && !launch::haslog(rest.iter()) {
        cmd.arg(presence::LOG_OPTION);
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

            if settings.ingest
            && let Ok(exe) = std::env::current_exe()
        {
            let null = std::process::Stdio::null;
            let _ = std::process::Command::new(exe).arg("ingest").stdin(null()).stdout(null()).stderr(null()).spawn();
        }
        let err1 = cmd.exec();
        store::log(&format!("could not start the game: {err1}"));
        ExitCode::from(127)
    }
    #[cfg(not(unix))]
    {
        let mut c = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                store::log(&format!("could not start the game: {e}"));
                return ExitCode::from(127);
            }
        };
        std::thread::spawn(move || ingest::foll_gam(launch::PATIENCE));
        let signals = presence::Signals { running: true.into(), ..Default::default() };
        std::thread::spawn(move || presence::foll(&signals));
        let cd = c.wait().ok().and_then(|s| s.code()).unwrap_or(1);
        std::process::exit(cd)
    }
}
