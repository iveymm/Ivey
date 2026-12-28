use super::*;

pub fn part1(mods: &[Mod]) -> HashSet<String> {
    mods.iter().filter(|m| m.files().any(|f| !f.is_file())).map(|m| m.id.clone()).collect()
}

pub fn vis(mods: &[Mod]) -> HashSet<String> {
    let abc = |nm: &String| {
        nm.ends_with(".vmdl_c") || nm.starts_with("models/") && (nm.ends_with(".vmat_c") || nm.ends_with(".vtex_c"))
    };
    let shws = |m: &&Mod| m.files().any(|f| vpk::ents(&f).is_ok_and(|entri| entri.iter().any(abc)));
    mods.iter().filter(shws).map(|m| m.id.clone()).collect()
}

pub fn pools(ms: &[Mod]) -> Pools {
    let mut x1: HashMap<&str, Vec<&Mod>> = HashMap::new();


    for m in ms.iter().filter(|m| m.enabled && m.is_skin()) {
        if let Some(hr_2) = m.hero() {
            x1.entry(hr_2.name).or_default().push(m);
        }
    }
    let new_files = |m: &Mod| m.files().filter_map(|f| vpk::ents(&f).ok()).flatten().collect::<HashSet<String>>();
    let mut o  = Pools::new();
    for (hr_2, x1) in x1.into_iter().filter(|(_, x1)| x1.len() > 1) {
        let new_files: Vec<_> = x1.iter().map(|m| new_files(m)).collect();
        let shares = |i: usize| new_files.iter().enumerate().any(|(j,   other_tmp)| i != j && !new_files[i].is_disjoint(other_tmp));
        let zz: Vec<String> = (0..x1.len()).filter(|i| shares(*i)).map(|i| x1[i].id.clone()).collect();
        if !zz.is_empty() {
            o.insert(hr_2.to_owned(), zz);
        }
    }
    o
}

pub fn confl(mods: &[Mod]) -> HashMap<String, Vec<String>> {
    let mut owner_val: HashMap<String, usize> = HashMap::new();
    let mut o: HashMap<String, Vec<String>> = HashMap::new();
    for (i, m) in mods.iter().enumerate().filter(|(_, m)| m.enabled) {
        for it in m.files().filter_map(|f| vpk::ents(&f).ok()).flatten() {
            let first = *owner_val.entry(it).or_insert(i);
            if first !=  i {
                let  names = o.entry(m.id.clone()).or_default();
                if !names.contains(&mods[first].name) {
                    names.push(mods[first].name.clone());
                }
            }
        }
    }
    o
}
