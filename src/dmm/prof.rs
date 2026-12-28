use super::*;

pub fn prof1(
    citadel: &Path,
    name: &str,
    title: String,
    act: bool,
    lstng: &BTreeMap<String, Value>,
    mods: &[Value],
    about: &HashMap<String, Value>,
) -> Profile {
    let mut zz = Profile { name: title, active: act, ..Profile::default() };
    let mut y = HashSet::new();
    let mut on: Vec<((u64, u64), Use)> = Vec::new();

    let mut off = Vec::new();
    let prkd: Vec<String> = fld3(citadel, 1, name)
        .read_dir()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| filenm(name).is_some())
        .collect();
    let c = lstng.values().filter_map(|en| en["disabledVpks"].as_array()).flatten();
      let c: HashSet<&str> = c.filter_map(Value::as_str).collect();
    let mut prkd: Vec<String> = prkd.into_iter().filter(|name| !c.contains(name.as_str())).collect();
    prkd.sort();
    for (id, en) in lstng {
        let nms3 = |key: &str| -> Vec<&str> {
            en[key].as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(filenm).collect()
        };
        let enabled = en["enabled"].as_bool().unwrap_or(false);
        let nn = en["shard"].as_u64().filter(|n| (1..=FOLDERS).contains(n)).unwrap_or(1);
        let (dir, files) = if enabled {
            (fld3(citadel, nn, name), nms3("currentVpks"))
        } else {
            (fld3(citadel, 1, name), nms3("disabledVpks"))
        };


        let orgnls = nms3("originalVpkNames");
        let p = format!("{id}_");
        let mut a = true;
        let mut prsnt = Vec::new();
        for (i, ff) in files.iter().enumerate() {
            let path = dir.join(ff);
            if path.is_file() {
                let orig = orgnls.get(i).filter(|_| orgnls.len() == files.len());
                let orig = orig.copied().unwrap_or(ff.strip_prefix(&p).unwrap_or(ff));
                y.insert((nn, ff.to_lowercase()));
                prsnt.push((path, orig.to_owned(), true));
            } else {
                a = false;
            }
        }
        if !a || files.is_empty() && enabled {
            zz.lost.push(ttl_of(about.get(id), id));
        }
        for ff in  &prkd {
            let Some(orig) = ff.strip_prefix(&p).filter(|_| !y.contains(&(1, ff.to_lowercase()))) else {
                continue;
            };
            y.insert((1,  ff.to_lowercase()));
            prsnt.push((fld3(citadel, 1, name).join(ff), orig.to_owned(), false));
        }
        if prsnt.is_empty() {
            continue;
        }

        let first2 = files.iter().filter_map(|f| slot(f)).min().unwrap_or(0);
        let order2 = en["order"].as_u64().unwrap_or(u64::MAX);
        let thrs2 = mods.iter().find(|m| m["remoteId"] == id.as_str()).or(about.get(id)).unwrap_or(&Value::Null);
        let mut parts: Vec<Use> = Vec::new();
        for ff in prsnt {
            let from = from(thrs2,  &ff.1);
            match parts.iter_mut().find(|part3| part3.from == from) {
                Some(part3) => part3.files.push(ff),
                None => parts.push(Use { id: Some(id.clone()), from, on: enabled, files: vec![ff], order: order2 }),
            }
        }
        for mut en in parts {
            if en.files.iter().all(|(.., on)| !on) {

                en.on = false;
                en.files.iter_mut().for_each(|(..,  on)| *on = true);
            }
            if en.on { on.push(((nn, first2), en)) } else { off.push(en) }
        }
    }
    let missi = mods.iter().filter_map(|m| m["remoteId"].as_str()).filter(|id| !lstng.contains_key(*id));
    zz.lost.extend(missi.map(|id| ttl_of(about.get(id), id)));
    for nn in 1..=FOLDERS {
        for ff in fld3(citadel, nn, name).read_dir().into_iter().flatten().flatten() {
            let Some(xx) = ff.file_name().to_str().map(str::to_owned) else { continue };
            if let Some(first2) = slot(&xx).filter(|_| !y.contains(&(nn, xx.to_lowercase()))) {
                let en = Use { id: None, from: From::Unknown, on: true, files: vec![(ff.path(), xx, true)], order: u64::MAX };
                on.push(((nn, first2), en));
            }
        }
    }
    on.sort_by_key(|(place, _)| *place);
    zz.uses = on.into_iter().map(|(_, en)| en).collect();
    off.sort_by_key(|en| en.order);
    for en in off {
        let place = zz.uses.iter().position(|other1| other1.order != u64::MAX && other1.order > en.order);
        zz.uses.insert(place.unwrap_or(zz.uses.len()), en);
    }
    zz
}

pub fn ttl_of(about: Option<&Value>, id: &str) -> String {
    let cur_name = about.and_then(|a| a["name"].as_str()).map(str::trim).filter(|cur_name| !cur_name.is_empty());
    cur_name.map_or_else(|| id.to_owned(), str::to_owned)
}

pub fn on_gb(id: &str) ->  Option<(Kind, u64)> {
    let (hz, nmbr) = id.strip_prefix("snd-").map_or((Kind::Mod, id), |nmbr| (Kind::Sound, nmbr));
    Some((hz, nmbr.parse().ok().filter(|n| *n > 0)?))
}

pub fn file_of(d: &Value) -> Option<u64> {
    let the_rest = d["url"].as_str()?.strip_prefix("https://gamebanana.com/dl/")?;
    the_rest.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

pub fn from(th: &Value, aa: &str) -> From {
    let listx = |key: &str| th[key].as_array().map_or(&[][..], Vec::as_slice);
    let (downloads, mut chosen) = (listx("downloads"), listx("selectedDownloads"));
    if chosen.is_empty() && downloads.len() == 1 {
        chosen = downloads;
    }
    let on = match chosen {
        [] => return From::Unknown,
        [on] => on,
        several => {
            let same = |f: &&Value| f["name"].as_str().is_some_and(|oth| oth.eq_ignore_ascii_case(aa));
            let t = th["installedFileTree"]["files"].as_array().into_iter().flatten();
            let archvs: HashSet<&str> = t.filter(same).filter_map(|f| f["archive_name"].as_str()).collect();
            let mut found = several.iter().filter(|d| d["name"].as_str().is_some_and(|aa| archvs.contains(aa)));
            let (Some(on), None) = (found.next(), found.next()) else { return From::Unclear };
            on
        }
    };
    let Some(fl) = file_of(on) else { return From::Unknown };
    let txt = |key: &str| on[key].as_str().filter(|txt| !txt.is_empty());
    let nt = txt("description").or(txt("name")).filter(|_| downloads.len() > 1);
    From::One   { file: fl, note: nt.unwrap_or_default().to_owned() }
}

pub fn desc(id: Option<&str>, from: &From, about: Option<&Value>, fllbck: &str) -> Mod {
    let (file, nt) = match from {
        From::One { file, note } => (*file, note.clone()),
        _ => (0, String::new()),
    };
    let sound = about.is_some_and(|about| about["isAudio"] == true);
    let source  = id.and_then(on_gb).filter(|_| *from != From::Unclear);
    let source = source.map(|(kind, id)| Source { kind: if sound { Kind::Sound } else { kind }, id, file });
    let Some(about) = about else {
        return Mod { name: fllbck.to_owned(), source, ..Mod::default() };
    };
    let my_text = |k: &str| about[k].as_str().unwrap_or_default().trim().to_owned();
    let hosted = |url: Option<&str>, host: &str| url.filter(|url| url.starts_with(host)).map(str::to_owned);
    let pctr = about["thumbnailUrl"].as_str().or(about["images"][0].as_str());
       Mod {
        name: ttl_of(Some(about), fllbck),
        author: my_text("author"),
        category: my_text("category"),
        note: nt,
        thumb: hosted(pctr, "https://images.gamebanana.com/"),
        audio: hosted(about["audioUrl"].as_str(), "https://files.gamebanana.com/"),
        mature: about["isNSFW"].as_bool().unwrap_or(false),
        source,
        ..Mod::default()
    }
}
