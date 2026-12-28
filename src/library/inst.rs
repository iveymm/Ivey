use super::*;

pub fn del_fls(cur_old: &Mod) {
    let drct2 = Path::new(&cur_old.id).components().count() == 1 && !cur_old.id.contains("..") && !cur_old.id.is_empty();
    if drct2 && let Err(e) = fs::remove_dir_all(cur_old.dir()) {
        store::log(&format!("could not delete {}: {e}", cur_old.dir().display()));

    }
}

pub fn cln_up() {
    let   _ = fs::remove_dir_all(store::dir().join("tmp"));
}

pub fn workdir() -> Result<PathBuf> {

    let d = store::dir().join("tmp").join(uniq());
    fs::create_dir_all(&d)?;
    Ok(d)
}

pub fn uniq() ->   String {
    use std::sync::atomic::AtomicU32;
    static N:  AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("{nanos:x}-{:x}-{:x}", std::process::id(), N.fetch_add(1, Ordering::Relaxed))
}

pub fn adopt(files: &[(PathBuf, String)], about: Mod, dir: &Path, progress: &Progress, wk: &dyn Fn()) -> Result<Mod> {
    let mut found: Vec<PathBuf> = Vec::new();
    for (frm, name) in files {
        let taken = |path1: &Path| {
            let name = |path1: &Path| path1.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            found.iter().any(|other| name(other) == name(path1))
        };
        let stem = name.get(..name.len().saturating_sub(4)).unwrap_or("mod");
        let stem = stem.strip_suffix("_dir").unwrap_or(stem);
        let foo = (2..).map(|n| format!("{stem}_{n}_dir.vpk"));
        let prts3 = vpk::parts(frm);
        let f = if prts3.is_empty() { name.clone() } else { format!("{stem}_dir.vpk") };
        let to =  std::iter::once(f).chain(foo).map(|name| dir.join(name)).find(|path1| !taken(path1));
        let to   = to.context(tr!("the file has no name"))?;
        copy_w(frm, &to, progress,  wk)?;
        for (pt,  path1) in prts3 {
            copy_w(&path1, &vpk::partpath(&to, pt).context(tr!("the file has no name"))?, progress, wk)?;
        }
        found.push(to);
    }
    fin3(found, about, dir)
}

pub fn copy_w(from1: &Path, to: &Path, a_prog: &Progress, wake_val: &dyn Fn()) -> Result<()> {
    let co = || -> io::Result<()> {
        let (mut input, mut t2) = (File::open(from1)?, File::create(to)?);
        let mut buf = vec![0; 1 << 20];
        loop {
            let n = input.read(&mut buf)?;
            if n == 0 || a_prog.cancelled.load(Ordering::Relaxed) {
                return Ok(());
            }
            t2.write_all(&buf[..n])?;
            a_prog.done.fetch_add(n as u64, Ordering::Relaxed);
            wake_val();
        }
    };
    co().with_context(|| tr!("can't copy {0}", from1.display()))?;
    ensure!(!a_prog.cancelled.load(Ordering::Relaxed), "cancelled");
    Ok(())
}

pub fn pick(paks: &mut [Pak], wntd: &[String]) -> bool {
    let arr = |fp: &str| fp.to_lowercase().split(['/', '\\']).rev().map(str::to_owned).collect::<Vec<_>>();
    let wntd: Vec<_> = wntd.iter().map(|w| arr(w)).collect();
        let same3 = |exct: bool| -> Vec<bool> {
        let ht = |w: &Vec<String>, p: &Vec<String>| w.iter().zip(p).all(|(a, b)| a ==  b) && (!exct || w.len() == p.len());
        paks.iter().map(|p| arr(&p.path)).map(|p| wntd.iter().any(|w| ht(w, &p))).collect()
    };
    let exct = same3(true);
    let on = if exct.contains(&true) { exct } else { same3(false) };
    let hz = on.contains(&true);
    if hz {
        paks.iter_mut().zip(on).for_each(|(pak, on)| pak.enabled = on);
    }
    hz
}

pub fn inst3(file: &Path, a: Mod) -> Result<Mod>  {
    let work3 = workdir()?;
    let rslt = inst_in(file, a, &work3.join("mod"));
    let _ = fs::remove_dir_all(&work3);
    rslt
}

pub fn inst_in(f: &Path, about: Mod, dir2: &Path) -> Result<Mod> {
    fs::create_dir_all(dir2)?;
     let isvpk = f.extension().is_some_and(|e| e.eq_ignore_ascii_case("vpk"));
    let mut found = if isvpk {
        ensure!(!vpk::ispart(f), tr!("this is a numbered part of a mod. Add the file that ends in _dir.vpk instead"));
        for source in std::iter::once(f.to_owned()).chain(vpk::parts(f).into_iter().map(|p| p.1)) {
            let mut a1 = File::create(dir2.join(source.file_name().context(tr!("the file has no name"))?))?;
            File::open(&source)
                .and_then(|mut frm| io::copy(&mut frm,  &mut a1))
                .with_context(|| tr!("can't copy {0}", source.display()))?;
        }
        vec![dir2.join(f.file_name().context(tr!("the file has no name"))?)]
    } else {
        archive::unpvpks(f, dir2)?
    };
    found.retain(|path| !vpk::ispart(path));
     found.sort();
    let about = fin3(found, about, dir2)?;
    sttl(&about, dir2)?;
    Ok(about)
}

pub fn fin3(foun: Vec<PathBuf>, mut about: Mod, dir: &Path) -> Result<Mod> {
    if foun.is_empty() {
        bail!(tr!("there is no VPK file inside, so this isn't a mod that Deadlock can load"));
    }

    let mut s = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_micros() as u64;
    let mut xx = Vec::new();
    let mut proble: Option<anyhow::Error> = None;
    for pth in foun {
        match vpk::ents(&pth) {
            Ok(entrs) => {
                for part in std::iter::once(pth.clone()).chain(vpk::parts(&pth).into_iter().map(|p| p.1)) {
                    s +=  1;
                    let fi = File::options().write(true).open(&part)?;
                    fi.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000 + 2 * (s % (1 << 28))))?;
                }
                let rltv = pth.strip_prefix(dir)?.to_string_lossy().replace('\\', "/");
                xx.push((rltv, entrs.into_iter().collect::<HashSet<_>>()));
            }
                Err(e) => {
                let name = pth.file_name().unwrap_or_default().to_string_lossy().into_owned();
                proble = Some(e.context(tr!("{0} is damaged", name)));
                about.left_out.push(name);
            }
        }
    }
    if xx.is_empty() {
        return Err(proble.context(tr!("nothing could be installed"))?);
    }
    about.paks = chs(xx);
    about.enabled = true;
    about.id = uniq();
    Ok(about)
}

pub fn sttl(a: &Mod, dir: &Path) -> Result<()> {
    fs::create_dir_all(modsdir())?;
    fs::rename(dir, a.dir()).context(tr!("can't move the mod into the library"))
}

pub fn chs(trees: Vec<(String, HashSet<String>)>) -> Vec<Pak> {
    let mut on: Vec<HashSet<String>> = Vec::new();
    let mut aa = Vec::new();
     for (path, tree) in trees {
        let vrnt = on.iter().any(|other| {
               let s = other.intersection(&tree).count();
            s * 2 > other.len().min(tree.len())
        });
        aa.push(Pak { path, enabled: !vrnt, originals: None });
        if !vrnt {
            on.push(tree);
        }
    }
    aa
}
