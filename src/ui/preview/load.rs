use super::*;

pub fn load(files: Arc<Files>, m: Arc<Vec<String>>, my_shown: usize) -> anyhow::Result<Loaded> {
    let nm = m.get(my_shown).ok_or_else(|| anyhow::anyhow!("{}", tr!("This mod has no models to show")))?;
    let mut mdl1 = model::load(&files, nm)?;
    let stg = Arc::new(Mutex::new(Stage::new(std::mem::take(&mut mdl1.shape))));
    let mdl1 = Arc::new(mdl1);
    Ok(Loaded {
        files,
        shown: my_shown,
        titles: ttls(&m),
        models: m,
        model: mdl1,
        stage: stg,
        clips: None,
        filter: String::new(),
        chosen: None,
        motion: None,
        problem: None,
        skipped: None,
        time: 0.0,
        paused: false,
        camera: Camera::default(),
        fit: true,
        reveal: false,
    })
}

pub fn title(file: &str) -> String {
    let name = file.rsplit('/').next().unwrap_or(file);
    let name = name.split('.').next().unwrap_or(name).replace('_', " ");
    let mut lett = name.chars();
    lett.next().map(|first| first.to_uppercase().chain(lett).collect()).unwrap_or_default()
}

pub fn liste(files: Vec<String>) -> Vec<Clip> {
    let whole = |f: &str| f.strip_suffix("+non_additive.vnmclip_c").map(|f| format!("{}_c", f));
    let prts: std::collections::HashSet<String> = files.iter().filter_map(|f| whole(f)).collect();
    let mut clips: Vec<Clip> =
        files.into_iter().filter(|f| !prts.contains(f)).map(|file| Clip { name: title(&file), file }).collect();
    clips.sort_by(|a, b| a.name.cmp(&b.name));
    clips
}

pub fn calm(cls: &[Clip]) -> Option<usize> {
    let b = [
        "Out of combat idle",
        "Out of combat stand idle",
        "Outofcombat stand idle",
        "Ui main menu",
        "Weapon stand idle",
        "Primary stand idle",
        "Idle",
    ];
    b.iter()
        .find_map(|cur_name| cls.iter().position(|c| c.name == *cur_name))
        .or_else(|| cls.iter().position(|c| c.name.to_lowercase().contains("idle")))
        .or(if cls.is_empty() { None } else { Some(0) })
}

pub fn fits(nm2: &str, fltr: &str) -> bool {
    nm2.contains(fltr) || fltr.split_whitespace().all(|p| nm2.split(' ').any(|wrd| wrd.starts_with(p)))
}

pub fn ttls(m: &[String]) -> Vec<String> {
    let name = |fl: &str| fl.rsplit('/').next().unwrap_or(fl).trim_end_matches(".vmdl_c").to_owned();
    let mut s: HashMap<String, usize> = HashMap::new();
    for mdl in m {
        *s.entry(name(mdl)).or_default() += 1;

    }
    let title = |mdl: &String| {
        let ow = name(mdl);
        if s.get(&ow) ==  Some(&1) {
            return ow;
        }
        format!("{} / {ow}", mdl.rsplit('/').nth(1).unwrap_or_default())
    };
    m.iter().map(title).collect()
}
