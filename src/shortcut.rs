use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Desktop,
    Menu,
}

fn prog1() -> Result<PathBuf> {
    std::env::current_exe().context(tr!("can't tell where ivey is installed"))
}

#[cfg(not(windows))]
fn cust_home() -> Result<Option<String>> {
    std::env::var_os("IVEY_HOME")
        .filter(|v| !v.is_empty())
        .map(|dir| Ok(std::path::absolute(dir)?.to_str().context(tr!("IVEY_HOME has an unusual name"))?.to_owned()))
        .transpose()
}

#[cfg(windows)]
pub fn lnchoptio() -> Result<String> {
    Ok(format!("\"{}\" run -- %command%", prog1()?.display()))
}

#[cfg(not(windows))]
pub fn lnchoptio() -> Result<String> {
    let path = wrap1();
    let path = path.to_str().context(tr!("ivey's folder has an unusual name"))?;
    // Steam expands %command% in a shell command; quote the host wrapper path.
    let path = path.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace('`', "\\`");
    Ok(format!("\"{path}\" %command%"))
}

#[cfg(not(windows))]
fn wrap1() -> PathBuf {
     std::path::absolute(crate::store::dir()).unwrap_or_else(|_| crate::store::dir().to_owned()).join("steam-run")
}

#[cfg(not(windows))]
fn wraptxt(thing: &str, home: Option<&str>, flatpak: bool) -> String {
    let quote1 = |txt: &str| format!("'{}'", txt.replace('\'', r"'\''"));
    let home = home.map(|new_dir| format!("IVEY_HOME={}; export IVEY_HOME\n", quote1(new_dir))).unwrap_or_default();
    if flatpak {
        return format!("#!/bin/sh\n# For Deadlock's launch options in Steam. ivey writes this file.\n{home}{}", include_str!("steam-run-flatpak.sh").trim_start_matches("#!/bin/sh\n"));
    }
    format!(
        "#!/bin/sh\n# For Deadlock's launch options in Steam. ivey writes this file.\n{home}ivey={}\n\"$ivey\" --version >/dev/null 2>&1 && exec \"$ivey\" run -- \"$@\"\nexec \"$@\"\n",
        quote1(thing)
    )
}

#[cfg(not(windows))]
pub fn keep2() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let text = wraptxt(prog1()?.to_str().context(tr!("ivey's folder has an unusual name"))?, cust_home()?.as_deref(), std::path::Path::new("/.flatpak-info").is_file());
    let pathx = wrap1();
    let rns = pathx.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0);
    if rns   && std::fs::read_to_string(&pathx).is_ok_and(|old2| old2 == text) {
        return   Ok(());
    }
    std::fs::create_dir_all(crate::store::dir())?;
    let x = pathx.with_extension("new");
    std::fs::write(&x, text)?;
    std::fs::set_permissions(&x, std::fs::Permissions::from_mode(0o755))?;

       Ok(std::fs::rename(x, pathx)?)
}

#[cfg(any(not(windows), test))]
fn exec_quo(bb: &str) -> String {
    // bare xdg-open chokes on quotes
    if bb.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-+=:,".contains(&b)) {
        return bb.to_owned();
    }
    let mut innr = String::new();
    for c in bb.chars() {
        match c {
            '"' | '`' | '$' | '\\' => innr.extend(['\\', c]),
            '%' => innr.push_str("%%"),
            c => innr.push(c),
        }
    }
    format!("\"{}\"", innr.replace('\\', "\\\\"))
}

#[cfg(not(windows))]
pub fn apps() -> Result<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    let data = data.or_else(|| Some(crate::store::home()?.join(".local/share")));
    Ok(data.context(tr!("your home folder was not found"))?.join("applications"))
}

#[cfg(not(windows))]
pub fn execln() -> Result<String> {
    let ex = exec_quo(prog1()?.to_str().context(tr!("ivey's folder has an unusual name"))?);
    Ok(match cust_home()? {
        Some(d) => format!("env {} {ex}", exec_quo(&format!("IVEY_HOME={d}"))),
        None => ex,
    })
}

#[cfg(not(windows))]
pub fn  mk4(places1: Place) -> Result<PathBuf> {
    use crate::store;
    use std::os::unix::fs::PermissionsExt;

    let kek = store::home().context(tr!("your home folder was not found"))?;
    let d =  match places1 {
        Place::Menu => apps()?,
        Place::Desktop => std::process::Command::new("xdg-user-dir")
            .arg("DESKTOP")
            .output()
            .ok()
            .map(|ou| PathBuf::from(String::from_utf8_lossy(&ou.stdout).trim()))
            .filter(|p| p.is_absolute() && *p != kek)
            .unwrap_or_else(|| kek.join("Desktop")),
    };
    std::fs::create_dir_all(&d)?;
     std::fs::create_dir_all(store::dir())?;
    let icn = store::dir().join("icon.png");
    std::fs::write(&icn, include_bytes!("../assets/icon.png"))?;
    let ex = execln()?;
    let icn = icn.display().to_string().replace('\\', "\\\\");
    let text_x = format!(
        "[Desktop Entry]\nType=Application\nName=Deadlock (modded)\nComment={}\nExec={ex} play\nIcon={icn}\nTerminal=false\nStartupNotify=false\nCategories=Game;\n",
        tr!("Start Deadlock with your mods")
    );
    let path = d.join("ivey-play.desktop");
    std::fs::write(&path, text_x)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
    if places1 == Place::Desktop {
        let _ = std::process::Command::new("gio").args(["set"]).arg(&path).args(["metadata::trusted", "true"]).output();
    }
    Ok(path)
}

#[cfg(all(test, unix))]
mod tests {
    use super::wraptxt;

    #[test]
    fn native_wrapper_uses_native_executable() {
        let text = wraptxt("/opt/ivey/ivey", None, false);
        assert!(text.contains("ivey='/opt/ivey/ivey'"));
        assert!(text.contains("exec \"$ivey\" run -- \"$@\""));
        assert!(!text.contains("flatpak run"));
    }

    #[test]
    fn flatpak_wrapper_never_embeds_sandbox_executable() {
        let text = wraptxt("/app/bin/ivey", Some("/home/user/a'b"), true);
        assert!(text.contains("IVEY_HOME='/home/user/a'\\''b'; export IVEY_HOME"));
        assert!(text.contains("flatpak run"));
        assert!(text.contains("exec \"$@\""));
        assert!(!text.contains("/app/bin/ivey"));
    }
}

#[cfg(windows)]
pub fn mk4(place: Place) -> Result<PathBuf> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
        IPersistFile,
    };

    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink,
    };
    use windows::core::{HSTRING, Interface, w};

    let exe2 = prog1()?;

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let res = (|| -> Result<PathBuf> {
            let fold = if place == Place::Desktop { &FOLDERID_Desktop } else { &FOLDERID_Programs };
            let raw = SHGetKnownFolderPath(fold, KF_FLAG_DEFAULT, None)?;
            let my_dir = raw.to_string();
            CoTaskMemFree(Some(raw.0 as _));
            let pth = PathBuf::from(my_dir?).join("Deadlock (modded).lnk");
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&HSTRING::from(exe2.as_path()))?;
            l.SetArguments(w!("play"))?;
            if let Some(my_dir) = exe2.parent() {
                l.SetWorkingDirectory(&HSTRING::from(my_dir))?;
            }
            l.SetIconLocation(&HSTRING::from(exe2.as_path()), 0)?;
            l.SetDescription(&HSTRING::from(tr!("Start Deadlock with your mods")))?;
            l.cast::<IPersistFile>()?.Save(&HSTRING::from(pth.as_path()), true)?;
            Ok(pth)
        })();
        CoUninitialize();
        res
    }
}
