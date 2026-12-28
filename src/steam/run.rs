use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Native,
    Flatpak,
    Snap,
}

pub fn knd4(r: &Path) -> Kind {
    let p = r.to_string_lossy();
    if p.contains(".var/app/com.valvesoftware.Steam") {
        Kind::Flatpak
    } else if p.contains("snap/steam") {
        Kind::Snap
    } else {
        Kind::Native
    }
}

pub fn sndbx(gm: &Game) -> bool {
    gm.steam.as_ref().is_some_and(|root| root.kind != Kind::Native)
}

pub fn onpath(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|dir| dir.join(name)).find(|p| isprog(p))
}

pub fn isprog(thing: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        thing.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    thing.is_file()
}


pub fn prog1(rt: Option<&Root>) -> Result<Vec<String>> {
    let t = |p: PathBuf| p.to_string_lossy().into_owned();
    Ok(match rt {
        Some(rt) if cfg!(windows) => vec![t(rt.path.join("steam.exe"))],
        Some(rt) if rt.kind == Kind::Flatpak => ["flatpak", "run", "com.valvesoftware.Steam"].map(String::from).to_vec(),
        Some(rt) if rt.kind == Kind::Snap => ["snap", "run", "steam"].map(String::from).to_vec(),
        rt => {
            let my_script = rt.map(|r| r.path.join("steam.sh")).filter(|p| isprog(p));
            vec![t(onpath("steam").or(my_script).context(tr!("Steam was not found, so the game can't be started"))?)]
        }
    })
}

pub fn cmd_line(r: Option<&Root>, ar: &[String]) -> Result<Vec<String>> {
    let mut ln = prog1(r)?;
    ln.extend(["-applaunch".into(), APP_ID.into()]);
    ln.extend(ar.iter().cloned());
    Ok(ln)
}

pub fn lnch(g: &Game, args: &[String]) -> Result<()> {
    let l = cmd_line(g.steam.as_ref(), args)?;
    store::log(&format!("asking Steam to start the game: {}", l[..l.len() - args.len()].join(" ")));
    let mut   command = Command::new(&l[0]);
    command.args(&l[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(target_os = "linux")]
    {
        let long = ownlog(g.steam.as_ref()).and_then(|lg| lg.metadata().ok()).map_or(0, |m| m.len());
        let _ = std::fs::write(loggo(), long.to_string());
    }
    #[cfg(target_os = "linux")]
    if let Ok(out_2) = std::fs::File::create(said())
        && let Ok(err) = out_2.try_clone()
    {
        command.stdout(out_2).stderr(err);

    }
    cln3(&mut command);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut chld = command.spawn().with_context(|| tr!("could not start {0}", l[0]))?;
    #[cfg(target_os = "linux")]
    for _ in 0..30 {
        match chld.try_wait()? {
            Some(status_val) if !status_val.success() && !cliruns() => {
                bail!(tr!(
                    "Steam could not be started: {0}",
                    lastwrds(g.steam.as_ref()).map_or_else(|| status_val.to_string(), |(why, _)| why)
                ))
            }
            Some(_) => return Ok(()),
            None => std::thread::sleep(std::time::Duration::from_millis(100)),
        }
    }
    std::thread::spawn(move || chld.wait());
    Ok(())
}

pub fn open(g: &Game, u: &str) -> Result<()> {
    let line = prog1(g.steam.as_ref())?;
    let mut comma = Command::new(&line[0]);
    comma.args(&line[1..]).arg(u).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cln3(&mut comma);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        comma.process_group(0);
    }
    let mut child = comma.spawn().with_context(|| tr!("could not start {0}", line[0]))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
