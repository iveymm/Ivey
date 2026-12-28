use super::*;

#[derive(Debug, Default)]
pub struct Import {
    //fix later
    pub mods: Vec<Mod>,
    pub profiles: Vec<(String, Vec<Slot>)>,
    pub active: usize,
    pub left_out: Vec<String>,
}

pub fn hash12(a_path: &Path) -> Result<String> {
    let mut list = vpk::sums(a_path)?;
    list.sort();
    let mut hs = Md5::new();
    hs.update(size(a_path).to_le_bytes());
    for (name, sm) in list {
        hs.update(name.as_bytes());
        hs.update(sm.to_le_bytes());
    }
    Ok(hs.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub struct Group {
    pub about: Mod,
    pub files: Vec<(String, PathBuf, String)>,
}

pub type Planned = (usize, bool, Vec<String>);

pub fn imprt(foun: &Found, chosen1: &[usize], hv: &[Mod], prog: &Progress, wakes1: &dyn Fn()) -> Result<Import> {
    let w = library::workdir()?;
    let result = impor3(&w, foun, chosen1, hv, prog, wakes1);
    let _ = fs::remove_dir_all(w);
    result
}

pub fn impor3(work: &Path, hz: &Found, c: &[usize], have: &[Mod], progress: &Progress, wake: &dyn Fn()) -> Result<Import> {
    let mut o =  Import::default();
    let mut grps: Vec<Group> = Vec::new();
    let mut bb: HashMap<String, usize> = HashMap::new();
    let mut plns: Vec<(&Profile, Vec<Planned>)> = Vec::new();
    for theirsx in c.iter().filter_map(|i| hz.profiles.get(*i)) {
        o.left_out.extend(theirsx.lost.iter().cloned());
        let mut pln2: Vec<Planned> = Vec::new();
        for entry in &theirsx.uses {
            stop_if_cncl(progress)?;
            let about = entry.id.as_ref().and_then(|id| hz.about.get(id));
            let mut files = Vec::new();
            let mut prnts = Vec::new();
            for (a1, name, on) in &entry.files {
                match hash12(a1) {
                    Ok(prn)   => {
                        prnts.extend(on.then(|| prn.clone()));
                        files.push((prn, a1.clone(), name.clone()));
                    }
                    Err(_) => o.left_out.push(ttl_of(about, name)),
                }
            }
            let Some((fst, _, name)) = files.first() else { continue };
            let key = entry.id.as_ref().map_or_else(|| format!("file {fst}"), |id| format!("{id} {:?}", entry.from));
            let stem = Path::new(name).file_stem().unwrap_or_default().to_string_lossy();
            let i = *bb.entry(key).or_insert_with(|| {
                let about = desc(entry.id.as_deref(), &entry.from, about, stem.strip_suffix("_dir").unwrap_or(&stem));
                grps.push(Group { about, files: Vec::new() });
                grps.len() - 1
            });
            for file in files {
                if grps[i].files.iter().all(|(prn, ..)| *prn != file.0) {
                    grps[i].files.push(file);
                }
            }
            if pln2.iter().all(|(othr, ..)| *othr !=  i) {
                pln2.push((i, entry.on, prnts));
            }
        }
        plns.push((theirsx, pln2));
    }

    let mut became: Vec<(String, HashMap<String, String>)> =   Vec::new();
    //fix later
    let mut to_copy = Vec::new();
    for (i, group) in grps.iter().enumerate() {
        let plc = |m: &Mod| m.source.as_ref().map(|s| (s.kind, s.id));
        let qq = have.iter().filter(|m| plc(m) == plc(&group.about)).find_map(|m| {
            let paks_val: HashMap<String, String>   =
                m.paks.iter().filter_map(|p| Some((hash12(&m.dir().join(&p.path)).ok()?, p.path.clone()))).collect();
            group.files.iter().all(|(prn, ..)| paks_val.contains_key(prn)).then(|| (m.id.clone(), paks_val))
        });
        if qq.is_none() {
            to_copy.push(i);
            let by: u64 = group.files.iter().map(|(_, a1, _)| size(a1)).sum();
            progress.total.fetch_add(by, Ordering::Relaxed);
        }
        became.push(qq.unwrap_or_default());
    }
    let mut copie = Vec::new();
    for i in to_copy {
        let group = &grps[i];
        let files: Vec<(PathBuf, String)> = group.files.iter().map(|(_, a1, name)| (a1.clone(), name.clone())).collect();
        let dir_2 = work.join(i.to_string());
        fs::create_dir(&dir_2)?;
        let new_x  = library::adopt(&files, group.about.clone(), &dir_2, progress, wake)
            .map_err(|e| if e.to_string() == "cancelled" { e } else { e.context(group.about.name.clone()) })?;

        let paths = group.files.iter().zip(&new_x.paks).map(|((prn, ..), pk2)| (prn.clone(), pk2.path.clone()));
        became[i] = (new_x.id.clone(), paths.collect());
        o.mods.push(new_x);
        copie.push(dir_2);
    }
    for (new_x, dir_2) in o.mods.iter().zip(copie) {
        library::sttl(new_x, &dir_2)?;
    }
    for (theirsx, pln2) in plns {
        if theirsx.active {
            o.active = o.profiles.len();
        }
            let slot = |(i, on, prnts): Planned| {
            let (id, paths) = &became[i];
            Slot::new(id.clone(), on, prnts.iter().filter_map(|prn| paths.get(prn).cloned()).collect())
        };
        o.profiles.push((theirsx.name.clone(), pln2.into_iter().map(slot).collect()));
    }
    o.left_out.sort();
    o.left_out.dedup();
    Ok(o)
}

pub fn stop_if_cncl(prog: &Progress) -> Result<()> {
    if prog.cancelled.load(Ordering::Relaxed) {
        bail!("cancelled");
    }
    Ok(())
}

