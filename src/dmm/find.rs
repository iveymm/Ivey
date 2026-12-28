use super::*;

pub fn size(main_2: &Path) -> u64 {
    let ln = |path: &Path| path.metadata().map_or(0, |m| m.len());
    ln(main_2) + vpk::parts(main_2).iter().map(|(_, path)| ln(path)).sum::<u64>()
}

pub fn homes() -> Vec<PathBuf> {
    let var = |nm| std::env::var_os(nm).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = store::home();
    let below = |pth:  &str| home.as_ref().map(|h| h.join(pth));
    let the_bases = if cfg!(windows) {
        vec![var("APPDATA")]
    } else if cfg!(target_os = "macos")  {
        vec![below("Library/Application Support")]
    } else {
        vec![var("XDG_DATA_HOME").or_else(|| below(".local/share")), below(&format!(".var/app/{APP}/data"))]
    };
    the_bases.into_iter().flatten().map(|base| base.join(APP)).collect()
}

pub fn pres3() -> bool {
    homes().iter().any(|home| home.join("state.json").is_file())
}

pub fn find(game: &Game) -> Result<Found> {


    findin(&homes(), game)
}

pub fn findin(homes: &[PathBuf], game: &Game) -> Result<Found> {
    let mut st = Value::Null;
    if let Some(t2) = homes.iter().map(|home| home.join("state.json")).find(|t2| t2.is_file()) {
        let unre = || tr!("can't read {0}", t2.display());
        anyhow::ensure!(t2.metadata().with_context(unre)?.len() < MAX_STATE, unre());
        let file: Value = serde_json::from_slice(&fs::read(&t2).with_context(unre)?).with_context(unre)?;
        st = match &file["local-config"] {
            Value::String(text2) => serde_json::from_str(text2).with_context(unre)?,
            othr => othr.clone(),
        };
        st = st["state"].take();
    }

    let lst2 = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut found = Found::default();
    let mut sn = HashSet::new();
    let ctdl = game.citad();
    let the_active = st["activeProfileId"].as_str().unwrap_or("default").to_owned();


    for (id, theirs) in st["profiles"].as_object().into_iter().flatten() {
        let the_active = *id == the_active;
        let mut mods = if the_active { lst2(&st["localMods"]) } else { Vec::new() };
        if mods.is_empty() {
            mods = lst2(&theirs["mods"]);
        }
        for about in &mods {
            if let Some(id) = about["remoteId"].as_str() {
                found.about.entry(id.to_owned()).or_insert_with(|| about.clone());
            }
        }
        let folder = theirs["folderName"].as_str().unwrap_or_default().replace('\\', "/");
        if !Path::new(&folder).components().all(|c| matches!(c, Component::Normal(_))) || !sn.insert(folder.clone()) {
            continue;
        }
        let listing = lstng3(&ctdl, &folder).unwrap_or_else(|| oldlstng(&mods, &theirs["enabledMods"]));
        let name = theirs["name"].as_str().unwrap_or_default().trim().to_owned();
        found.profiles.push(prof1(&ctdl, &folder, name, the_active, &listing, &mods, &found.about));
    }
    let mut folders: Vec<String> = ctdl
        .join("addons")
        .read_dir()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.starts_with("profile_"))
        .collect();
    folders.push(String::new());
    folders.sort();
    for folder in folders.into_iter().filter(|f| !sn.contains(f)) {
        if let Some(listing) = lstng3(&ctdl, &folder) {
            let name = folder.splitn(4, '_').nth(3).unwrap_or(&folder).replace(['-', '_'], " ");
            found.profiles.push(prof1(&ctdl, &folder, name, false, &listing, &[], &found.about));
        }
    }
    found.profiles.retain(|p| p.mods() > 0);
    found.profiles.iter_mut().filter(|p| p.name.is_empty()).for_each(|p| p.name = "Deadlock Mod Manager".into());
    if found.profiles.iter().all(|p| !p.active)
        && let Some(first) = found.profiles.first_mut()
    {
        first.active = true;
    }
    Ok(found)
}

pub fn fld3(citade: &Path, number: u64, d: &str) -> PathBuf {
    let root2 = if number <= 1 { "addons".to_owned() } else { format!("addons{number}") };
    if d.is_empty() { citade.join(root2) } else { citade.join(root2).join(d) }
}

pub fn lstng3(citade: &Path, name: &str) -> Option<BTreeMap<String, Value>> {
    let bytes = fs::read(fld3(citade, 1, name).join(LISTING)).ok()?;
    let mut value: Value = serde_json::from_slice(&bytes).ok()?;

    serde_json::from_value(value["mods"].take()).ok()
}

pub fn oldlstng(x: &[Value], on: &Value) -> BTreeMap<String, Value> {
    let entry = |m: &Value| {
        let id = m["remoteId"].as_str()?;
        let arr = m["installedVpks"].as_array().filter(|arr| !arr.is_empty())?;
        let on   = on[id]["enabled"].as_bool().unwrap_or(false);
        let key3 = if on  { "currentVpks" } else { "disabledVpks" };
        Some((id.to_owned(), serde_json::json!({ "enabled": on, key3: arr, "order": m["installOrder"] })))
    };
    x.iter().rev().filter_map(entry).collect()
}

pub fn filenm(p: &str) -> Option<&str> {
    let name_tmp = p.rsplit(['/', '\\']).next()?;
    let x2  = |c: char| c.is_control() || "<>:\"|?*".contains(c);
    (name_tmp.to_lowercase().ends_with(".vpk") && !name_tmp.contains(x2)).then_some(name_tmp)
}

pub fn slot(names1: &str) -> Option<u64> {

     names1.to_lowercase().strip_prefix("pak")?.strip_suffix("_dir.vpk")?.parse().ok()
}
