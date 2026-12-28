use super::*;

pub fn strp(src_2: &[u8]) -> Result<Vec<u8>> {
    let mut d = Vec::new();
    let mut off2 = Vec::new();
    let fences_x = dmm_fence(src_2);
    let mut rcrds = Vec::new();
    let mut tmp2: Option<&str> = None;
    let (mut mnts, mut sett_tmp) = (0, 0);
    for line3 in lns1(src_2) {
        let c = trimm(src_2, &line3);
        let is = |marke: &str| c == marke.as_bytes();
        let mut ours = tmp2.is_some();
        if is(MOUNT_START) || is(SET_START) {
            if tmp2.is_some() {
                return Err(broken1());
            }
            let mount = is(MOUNT_START);
            *(if mount { &mut mnts } else { &mut sett_tmp }) += 1;

            tmp2 = Some(if mount { MOUNT_END } else { SET_END });
            ours = true;
        } else if is(MOUNT_END) || is(SET_END) {
            if !tmp2.is_some_and(is) {
                return Err(broken1());
            }
            tmp2 = None;
        } else if tmp2 == Some(SET_END) && c.starts_with(WAS.as_bytes()) {

            rcrds.push(String::from_utf8_lossy(&c[WAS.len()..]).into_owned());
        } else if c.ends_with(ADDED.as_bytes()) {
            ours = true;
        } else if let Some(prfx1) = [OFF, OFF_FENCED].into_iter().find(|p| c.starts_with(p.as_bytes())) {
            if prfx1 == OFF || fences_x.iter().any(|f| f.contains(&line3.start)) {
                let at = line3.start + src_2[line3.clone()].iter().take_while(|b| b.is_ascii_whitespace()).count();
                 off2.push((at..at + prfx1.len(), Vec::new()));
            } else {
                ours = true;
            }
        }
        if ours {
            d.push(line3);
        }
    }
    if tmp2.is_some() || mnts > 1 || sett_tmp > 1 {
        return Err(broken1());
    }

    let mut e: Vec<(Range<usize>, Vec<u8>)> = d.into_iter().map(|line3| (line3, Vec::new())).chain(off2).collect();
    if !rcrds.is_empty() {
           let nodes = kv::prs1(src_2).context(tr!("gameinfo.gi can't be read"))?;
        let vls2 = vbp(&nodes);
        for record in &rcrds {
            let mut fields = record.splitn(4, '\t');
            let (Some(fp), Some(n), Some(nw), Some(old)) = (fields.next(), fields.next(), fields.next(), fields.next()) else {
                return Err(broken1());
            };
            let n: usize = n.parse().map_err(|_| broken1())?;
            let site1 = vls2.get(&fp.to_lowercase()).and_then(|s| s.get(n));
            if let Some(site1) = site1
                && &src_2[(*site1).clone()] == nw.as_bytes()
            {
                e.push(((*site1).clone(), old.as_bytes().to_vec()));
            }
        }
    }
    Ok(splc(src_2, e))
}

pub fn vbp(nodes:   &[Node]) -> HashMap<String, Vec<Range<usize>>> {
        let mut m: HashMap<String, Vec<Range<usize>>> = HashMap::new();
    for node in nodes {
          if let Value::Text(r) = &node.value
            && node.path.len() > 1
        {
            m.entry(node.path[1..].join(PATH_SEP)).or_default().push(r.clone());
        }
    }
    m
}

pub fn splc(src: &[u8], mut eds: Vec<(Range<usize>, Vec<u8>)>) -> Vec<u8> {
    eds.sort_by_key(|(rng, _)| rng.start);
    let mut out = Vec::with_capacity(src.len() + 4096);
    let mut at = 0;


    for (rng, new) in eds {
        out.extend_from_slice(&src[at..rng.start]);
        out.extend_from_slice(&new);
        at = rng.end;
    }
    out.extend_from_slice(&src[at..]);
    out
}

pub fn set1(s: &[u8], edits: &Edits) -> Result<Vec<u8>> {
    let cln = strp(s)?;
    if *edits == Edits::default() {
        return Ok(cln);
    }
    let nds = kv::prs1(&cln).context(tr!("gameinfo.gi can't be read"))?;
    let eol = if cln.windows(2).any(|w| w == b"\r\n") { "\r\n" } else { "\n" };
    let mut chngs = Vec::new();
    if !edits.mounts.is_empty() || edits.servers {
        chngs.push(mnt_chg(&cln, &nds, edits, eol)?);
    }
    if !edits.settings.is_empty() {
        sett2(&cln, &nds, &edits.settings,  eol, &mut chngs)?;
    }

    if edits.without_dmm {
        chngs.extend(dmm_chg(&cln, &nds));
    }
    let out = splc(&cln, chngs);
    vrfy(&out, &cln, edits)?;
    Ok(out)
}
