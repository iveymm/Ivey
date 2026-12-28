use super::*;

pub fn is_gm_dir(dir: &Path) -> bool {
    dir.join("game/citadel/gameinfo.gi").is_file()
}

pub fn game_from(bb: &Path) -> Option<PathBuf> {
    bb.ancestors().take(4).find(|dr| is_gm_dir(dr)).map(Path::to_owned)
}

#[cfg(not(windows))]
pub fn cands() -> Vec<PathBuf> {
    let Some(hm) = store::home() else { return Vec::new() };
    let flatpak = ".var/app/com.valvesoftware.Steam";
    let mut o = Vec::new();
    if let Some(data) = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
        o.push(data.join("Steam"));  // hz
    }
       o.extend([".local/share/Steam", ".steam/steam", ".steam/root", ".steam/debian-installation"].map(|p| hm.join(p)));
    o.extend(["data/Steam", ".local/share/Steam", ".steam/steam", ".steam/root"].map(|p| hm.join(flatpak).join(p)));
    o.extend([".local/share/Steam", ".steam/steam"].map(|p| hm.join("snap/steam/common").join(p)));
    o
}

#[cfg(windows)]
pub fn cands() -> Vec<PathBuf> {
    use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::{HSTRING, PCWSTR};

    fn get3(root: HKEY, k: &str, value: &str) ->  Option<PathBuf> {
        let mut b = [0u16; 1024];
        let mut size = size_of_val(&b) as u32;
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(HSTRING::from(k).as_ptr()),
                PCWSTR(HSTRING::from(value).as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(b.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        status.is_ok().then(|| {
            let le = b.iter().position(|c| *c == 0).unwrap_or(b.len());
            PathBuf::from(String::from_utf16_lossy(&b[..le]))
        })
    }

    [
        get3(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        get3(HKEY_LOCAL_MACHINE, r"SOFTWARE\Wow6432Node\Valve\Steam", "InstallPath"),
        get3(HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
        std::env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Steam")),
    ]
    .into_iter()
    .flatten()
    .filter(|p| p.join("steam.exe").is_file())
    .collect()
}

pub fn last_used(p: &Path) -> Option<std::time::SystemTime> {
    let ch = |f| p.join("config").join(f).metadata().and_then(|m| m.modified()).ok();
    ch("config.vdf").max(ch("loginusers.vdf"))
}

pub fn rts() -> Vec<Root> {
    let mut out: Vec<Root> = Vec::new();
    for p in cands() {
        let found_val = knd4(&p);
        let Ok(p) = p.canonicalize() else  { continue };
        let p = plnpath(p);
        let t = match knd4(&p) {
            Kind::Native => found_val,
            sandbox1 => sandbox1,
        };
        if p.join("steamapps").is_dir() && out.iter().all(|r| r.path != p) {
            out.push(Root { path: p, kind: t });
        }
    }
    out.sort_by_cached_key(|root| std::cmp::Reverse(last_used(&root.path)));
    out
}

pub fn plnpath(pth: PathBuf) -> PathBuf {
    match pth.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {

        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => pth,
    }
}

pub fn gm_in(root_2: &Path) -> Option<PathBuf> {
    let mut libraries = vec![root_2.to_owned()];
    if let Ok(vdf) = std::fs::read(root_2.join("steamapps/libraryfolders.vdf")) {
        let pa = kv::prs4(&vdf).unwrap_or_default();
        libraries.extend(pa.into_iter().filter(|(p, _)| p.len() == 3 && p[2] == "path").map(|(_, v)| PathBuf::from(v)));
    }
    libraries.iter().find_map(|lib| {
        let apps = lib.join("steamapps");
        // later
        let acf = std::fs::read(apps.join(format!("appmanifest_{APP_ID}.acf"))).ok()?;
        let name = kv::prs4(&acf).ok()?.into_iter().find(|(p, _)| p.last().is_some_and(|k| k == "installdir"))?.1;
        let di = apps.join("common").join(name);
        is_gm_dir(&di).then_some(di)
    })
}

pub fn find(sel: Option<&Path>) -> Result<Game> {
    let roots = rts();
    if let Some(dir) = sel {
        if !is_gm_dir(dir) {
            bail!(tr!("Deadlock is no longer in {0}. Choose its folder again", dir.display()));
        }
        let owner = roots.iter().find(|rt| gm_in(&rt.path).is_some_and(|my_found| same(&my_found, dir)));
        return Ok(Game { dir: dir.to_owned(), steam: owner.or(roots.first()).cloned() });
    }
    roots.iter().find_map(|rt| Some(Game { dir: gm_in(&rt.path)?, steam: Some(rt.clone()) })).context(if roots.is_empty()  {
        tr!("Steam was not found. Install it, or choose the Deadlock folder")
    } else {
        tr!("Deadlock is not installed in Steam. Install it, or choose its folder")
    })
}

pub fn same(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}
