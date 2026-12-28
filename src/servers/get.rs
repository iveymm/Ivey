use super::*;

pub fn closefirst() -> Result<()> {
    ensure!(!steam::on14(), tr!("Close Deadlock first. ivey then starts it on the server"));
    Ok(())
}

pub fn boot(game: &Game, ours: &mut Ours, p: &Progress, wake: &dyn Fn()) -> Result<()> {
    let pth = game.citad().join(BOOTSTRAP_FILE);
    let the_odd = || tr!("The answer from {0} can't be read", "api.deadworks.net");
    let mf = net::get(BOOTSTRAP, &[], 1 << 20).and_then(|(code1, cur_body)| match code1 {
        200 => Ok(Some(serde_json::from_slice::<Value>(&cur_body).with_context(the_odd)?)),
        404 => Ok(None),
        _ => bail!(tr!("{0} did not provide the file (HTTP {1})", "api.deadworks.net", code1)),
    });
    let mf = match mf {
        Ok(Some(mf)) => mf,
        Ok(None) => return Ok(()),
        Err(e) => {
            store::log(&format!("Deadworks can't be asked for its newest version: {e:#}"));
            return if pth.is_file()  { Ok(()) } else { Err(e) };
        }
    };
    let h = mf["sha256"].as_str().unwrap_or_default().to_ascii_lowercase();
    let url = mf["download_url"].as_str().unwrap_or_default();
    ensure!(is2(&h, 64) && url.starts_with("https://"), the_odd());
    if isthere(&pth, ours.get(BOOTSTRAP_FILE), &h, None) {
        return Ok(());
    }
    closefirst()?;
    let gt = || {
        let sourc3 = open(net::agent(), false, url)?.with_context(the_odd)?;
        keep(sourc3, &pth, &Wanted { hash: &h,  size: None, room: 256 << 20 }, p, wake)?.with_context(the_odd)
    };
    match gt() {
        Ok((sm, _)) => {
            ours.insert(BOOTSTRAP_FILE.into(), stmp(&pth, &sm)?);
            store::save(&ours_pat(), ours)
        }
        Err(e) if pth.is_file() && mf["min_version"].as_u64().unwrap_or(0) == 0 => {
            store::log(&format!("the earlier part of Deadworks stays: {e:#}"));
            Ok(())
        }
        Err(e) => Err(e),
    }
}

pub fn ftch(game: &Game, needs: &Needs, an: bool, p: &Progress, cb: &dyn Fn()) -> Result<Vec<String>> {
    let mut foo: Ours = store::load(&ours_pat())?.unwrap_or_default();
    sweep(game);
    boot(game, &mut foo, p, cb)?;
    if needs.source.is_none() || needs.files.is_empty() {
        return Ok(Vec::new());
    }
    closefirst()?;
    get_all(game, needs, an,  &mut foo, p, cb)
}

pub fn get_all(gm: &Game, n: &Needs, an: bool, a_ours: &mut Ours, hz: &Progress, wk: &dyn Fn()) -> Result<Vec<String>> {
    let sourc = n.source.as_deref().unwrap_or_default();
    hz.done.store(0, Ordering::Relaxed);
    hz.total.store(n.size().unwrap_or(0), Ordering::Relaxed);
    let at = !is_pub1(n.address.ip());
    let agent = agent(at);
    let (mut oths, mut rm) = (Vec::new(), MOST);
    for cont in &n.files {
        let the_path = gm.citad().join(cont.file());
        let knwn = a_ours.get(&cont.file());
        if isthere(&the_path, knwn, &cont.hash, cont.size) || (cont.map && the_path.exists() && !isours(&the_path, knwn)) {
            hz.done.fetch_add(cont.size.unwrap_or(0), Ordering::Relaxed);
            continue;
        }
        let knd = if cont.map { "maps" } else { "addons" };


        let url = |end: &str| format!("{sourc}/{knd}/{}_{}.vpk.{end}", cont.name, cont.hash);
        let x2 = match open(&agent, at, &url("zst"))? {
            Some(x2) => Some(x2),
            None => open(&agent, at, &url("bz2"))?,
        };

        let host = n.host().unwrap_or_default();
        let x2 = x2.with_context(|| tr!("{0} doesn't have {1}. Only who runs the server can change that", host, cont.name))?;
        let need1 = Wanted { hash: if an { "" } else { &cont.hash }, size: cont.size.filter(|_| !an), room: rm.min(LARGEST) };
        match keep(x2, &the_path, &need1, hz, wk)? {
            Some((sum, cur_length)) => {
                rm -= cur_length;
                a_ours.insert(cont.file(), stmp(&the_path, &sum)?);
                store::save(&ours_pat(), a_ours)?;
            }
              None => oths.push(cont.name.clone()),
        }
    }
    Ok(oths)
}

pub fn sweep(game:  &Game) {
    let o = format!(".{}", ownparts());
    for fold in ["maps", "deadworks_mods", "deadworks_addons/vpks"] {
        for entry in fs::read_dir(game.citad().join(fold)).into_iter().flatten().flatten() {
            if entry.path().extension().is_some_and(|e| e == PART) && !entry.file_name().to_string_lossy().contains(&o) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

pub fn unset(gm: &Game) -> Result<()> {
    let Some(o) = store::load::<Ours>(&ours_pat())? else { return Ok(()) };
    sweep(gm);
    for (fl, known) in o.iter().filter(|(f, _)| !f.contains("..")) {
        let path_tmp = gm.citad().join(fl);
        if isours(&path_tmp, Some(known)) {
            fs::remove_file(&path_tmp).with_context(|| tr!("can't remove {0}", path_tmp.display()))?;
        }
    }
    for folder in ["deadworks_addons/vpks", "deadworks_addons", "deadworks_mods"] {

        let _ =  fs::remove_dir(gm.citad().join(folder));
    }
    let _ =  fs::remove_file(ours_pat());
    Ok(())
}
