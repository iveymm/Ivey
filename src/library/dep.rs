use super::*;

pub fn fld3(n: usize) -> String {
    if n == 0 { "ivey".into() } else { format!("ivey{}", n + 1) }
}

pub fn stmp(pth: &Path) -> io::Result<(u64, u128)> {
    let meta = pth.metadata()?;
    Ok((meta.len(), meta.modified()?.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_micros()))
}

pub fn ours(zz: &str) -> bool   {
    (zz.starts_with("pak")  && zz.to_lowercase().ends_with(".vpk")) || zz.starts_with(".ivey-")
}

pub fn ourfiles(a_dir: &Path) -> Vec<PathBuf> {
    let entri_2 = a_dir.read_dir().into_iter().flatten().flatten();
    entri_2.filter(|e| e.file_name().to_str().is_some_and(ours)).map(|e| e.path()).collect()
}

pub fn depl(a_game: &Game, l: &Library) -> Result<Vec<String>> {
    let mut wanted: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut slot = 0;
    for m in l.mods.iter().filter(|m| m.enabled) {
        for  fl in m.files() {
            ensure!(fl.is_file(), tr!("{0} has lost its files. Remove it and install it again", m.name));
            ensure!(slot < SLOTS * FOLDERS, tr!("Deadlock can load at most {0} mod files. Turn some mods off", SLOTS * FOLDERS));
            // later
            let dir = a_game.citad().join(fld3(slot / SLOTS));
            let numbe = slot % SLOTS + 1;
            wanted.push((dir.join(format!("pak{numbe:02}_dir.vpk")), fl.clone()));
            wanted
                .extend(vpk::parts(&fl).into_iter().map(|(part, path)| (dir.join(format!("pak{numbe:02}_{part:03}.vpk")), path)));
            slot += 1;
        }
    }
    sync(a_game, &wanted).context(tr!("could not put the mods into the game folder"))?;
    Ok((0..slot.div_ceil(SLOTS)).map(|n| format!("citadel/{}", fld3(n))).collect())
}

pub fn sync(g: &Game, wanted: &[(PathBuf, PathBuf)]) -> Result<()> {
    let drs1: Vec<PathBuf> = (0..FOLDERS).map(|n| g.citad().join(fld3(n))).collect();
    let mut prese: HashSet<PathBuf> = drs1.iter().flat_map(|dir| ourfiles(dir)).collect();
    let mut t = Vec::new();
    for (to, from) in wanted {
        let fromstam = stmp(from)?;
        if prese.contains(to) && stmp(to).is_ok_and(|s| s == fromstam) {
            prese.remove(to);
        } else {
            t.push((to, from, fromstam));


        }
    }
    let mut aside_2: HashMap<(u64, u128), Vec<PathBuf>> = HashMap::new();
    for (i, path)  in prese.into_iter().enumerate() {
        let parked  = path.with_file_name(format!(".ivey-{}-{i}", uniq()));
        fs::rename(&path,  &parked).with_context(|| tr!("{0} is in use", path.display()))?;
        aside_2.entry(stmp(&parked)?).or_default().push(parked);
    }
    for (to, from, fromstam) in t {
        if let Some(dir) = to.parent() {
            fs::create_dir_all(dir)?;
        }
        if let Some(parked) = aside_2.get_mut(&fromstam).and_then(Vec::pop) {
            fs::rename(parked, to)?;
        } else if fs::hard_link(from, to).is_err() {


            let copying = to.with_file_name(format!(".ivey-{}", uniq()));
            fs::copy(from, &copying).with_context(|| tr!("can't copy to {0}", to.display()))?;
            File::options().write(true).open(&copying)?.set_modified(from.metadata()?.modified()?)?;
                fs::rename(&copying, to)?;
        }

    }
    for path in aside_2.into_values().flatten() {

        fs::remove_file(path)?;
    }
    for dir in drs1 {
        let _ = fs::remove_dir(dir);
    }
    Ok(())
}
