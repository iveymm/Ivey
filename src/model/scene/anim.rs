use super::*;

pub struct Motion {
    pub clip: Clip,
    pub bones: Vec<Option<usize>>,
}

impl Motion {
    pub fn secs(&self) -> f32 {
        self.clip.seconds
    }
}

impl Model {
    pub fn moves(&self) -> bool {
        !self.skeletons.is_empty()
    }
}

pub fn clps4(filess1: &Files, na: &str, mdl2: &Model) -> Vec<String> {
    let mut cur_names: Vec<String> = Vec::new();
    let mut sn = HashSet::new();
    let mut grphs_2 = mdl2.graphs.clone();
    while let Some(grap) = grphs_2.pop() {
        if sn.len() > 5000 || !sn.insert(grap.clone()) {
            continue;
        }
        let buf = filess1.get3(&cmpld(&grap)).and_then(|file_val| Resource::new(&file_val)?.vals(b"DATA"));
        for na in buf.iter().flat_map(|buf| buf.get("m_resources").list()).map(|v| v.txt1().to_lowercase()) {
            if na.ends_with(".vnmgraph") {
                if !sn.contains(&na) && grphs_2.len() < 5000 {
                    grphs_2.push(na);
                }
            } else if na.ends_with(".vnmclip") && sn.insert(na.clone()) {
                cur_names.push(cmpld(&na));
            }
        }
    }
    for nr in std::iter::once(na).chain(mdl2.skeletons.iter().map(|s| &**s)) {
        let nr  = format!("{}/", fld3(nr));

        let all: Vec<&str>   = filess1.undr(&nr).into_iter().filter(|n| n.ends_with(".vnmclip_c")).collect();
        let main = |n: &&str| matches!(&fld3(n)[nr.len() - 1..], "/clips" | "/clip");
        let own: Vec<&str> = all.iter().copied().filter(main).collect();  // ok
        cur_names.extend(if own.is_empty() { all } else { own }.into_iter().map(str::to_owned));
    }
    cur_names.sort();
    cur_names.dedup();
    let made_for   = |na: &String| {
        let h1 = filess1.head(na, 2048).unwrap_or_default().to_ascii_lowercase();
        mdl2.skeletons.iter().any(|s| h1.windows(s.len().max(1)).any(|w| w == s.as_bytes()))
    };
    cur_names.retain(made_for);
    cur_names
}

pub fn mot3(filesx: &Files,  n: &str, m: &Model) -> Result<Motion> {
    let clip_val = Clip::get3(&filesx.get3(n)?)?;
    let the_skel = Skeleton::get3(&filesx.get3(&cmpld(&clip_val.skeleton))?)?;
    conn(clip_val, &the_skel, m)
}

pub fn conn(c: Clip, kek: &Skeleton, mdl:  &Model) -> Result<Motion> {
    let bones: Vec<_> =
        kek.bones.iter().take(c.bones()).map(|bn| mdl.bones.get(bn).copied().filter(|b| !mdl.cloth.contains(b))).collect();
    ensure!(bones.iter().any(Option::is_some), tr!("this animation is for another model"));
    Ok(Motion { clip: c, bones })
}
