use super::*;

pub fn mods(n: usize) -> String {
    trn!(n, "{0} mod", "{0} mods")
}

pub fn lookup(lnks: Vec<(Link, Vec<String>)>, cur_drop: usize, installed: &[(String, Source)]) -> Found {
    let mut found = Found::default();
    for (links1, chc) in lnks {
        let before = found.tasks.len();
        sortout(&mut found, links1,   installed, super::super::ans1(gamebanana::det2(links1.kind, links1.id)));
        found.tasks[before..].iter_mut().for_each(|task| task.choice.clone_from(&chc));
    }
    if cur_drop > 0 {
        let y = tr!("only {0} fit into one list, so paste the rest separately", MOST);
        found.left_out.push((tr!("{0} more", mods(cur_drop)), y));
    }
    found
}

pub fn sortout(fnd: &mut Found, lnk: Link, installed: &[(String, Source)], dtls: Answer<gamebanana::Details>) {
    let mut hv = |test: &dyn Fn(&Source) -> bool| {
        let Some((id, sr)) = installed.iter().find(|(_, s)| s.kind == lnk.kind && test(s)) else { return false };
        fnd.installed += 1;
        fnd.order.push((sr.clone(), Some(id.clone())));
        true
    };
    if hv(&|s| s.id == lnk.id && Some(s.file) == lnk.file) {
        return;
    }
    let dtls = match dtls {
        Ok(dtls) => dtls,
        Err(e) => return fnd.left_out.push((lnk.kind.page(lnk.id), e)),
    };
    let only_file = dtls.files.len() == 1;
    let want = dtls.files.iter().find(|f| Some(f.id) == lnk.file).or(dtls.files.first().filter(|_| only_file));
    let nm3 = dtls.item.name.clone();
    match want {
        _ if only_file && hv(&|s| s.id == lnk.id) => {}
        Some(fl) if fl.flagged => {
            fnd.left_out.push((nm3, tr!("GameBanana's scan has not cleared this file").into()));
        }
        Some(fl) => {
            // later
            fnd.order.push((Source { kind: lnk.kind, id: lnk.id, file: fl.id }, None));
            fnd.tasks.push(Task { file: fl.clone(), item: dtls.item, only_file, replaces: None, choice: Vec::new() });
        }
        None if dtls.files.is_empty() => fnd.left_out.push((nm3,   tr!("it has no files").into())),
        None => fnd.left_out.push((nm3, tr!("it has several files. Paste its link alone to choose one").into())),
    }
}
