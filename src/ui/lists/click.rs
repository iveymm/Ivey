use super::*;
use crate::{oneclick, remote};

#[derive(Default)]
pub struct Clicked {
    pub tasks: Vec<Task>,
    pub installed: usize,
    pub bad: Vec<(Link, String)>,
}

pub fn clicked(lnks: &[Link], have: &[(String, Source)]) -> Clicked {
    let mut o = Clicked::default();
    for l in lnks {
        if have.iter().any(|(_, s)| s.kind == l.kind && Some(s.file) == l.file) {
            o.installed += 1;
            continue;
        }
        let d = match super::super::ans1(gamebanana::det2(l.kind, l.id)) {
            Ok(d) => d,
            Err(e) => {
                o.bad.push((*l, format!("{}: {e}", l.kind.page(l.id))));
                continue;
            }
        };
        let nm = d.item.name.clone();
        let Some(f) = d.files.iter().find(|f| Some(f.id) == l.file) else {
            o.bad.push((*l, tr!("{0}: this file is no longer offered", nm)));
            continue;
        };
        if f.flagged {
            o.bad.push((*l, format!("{nm}: {}", tr!("GameBanana's scan has not cleared this file"))));
            continue;
        }
        // same mod, but its file is gone from the page: thats the old version
        let old = have.iter().find(|(_, s)| (s.kind, s.id) == (l.kind, l.id) && d.files.iter().all(|f| f.id != s.file));
        o.tasks.push(Task {
            file: f.clone(),
            only_file: d.files.len() == 1,
            replaces: old.map(|(id, _)| id.clone()),
            item: d.item,
            choice: Vec::new(),
        });
    }
    o
}

pub fn queued() -> anyhow::Result<Option<Clicked>> {
    let Some(p) = remote::load()? else { return Ok(None) };
    let left = remote::ask(&p)?;
    let lib = crate::library::Library::load()?;
    let have: Vec<_> = lib.mods.into_iter().filter_map(|m| Some((m.id, m.source?))).collect();
    let mut o = clicked(&remote::links(&left), &have);
    let failed: Vec<Link> = o.bad.iter().map(|(link, _)| *link).collect();
    // Report each failure once, but count every failed lookup toward the retry limit.
    let old: Vec<Link> = remote::links(&left.iter().filter(|(_, n)| *n > 0).cloned().collect());
    o.bad.retain(|(l, _)| !old.contains(l));
    // A queued task can still fail while downloading or importing; persist it
    // until the library actually contains the file on a subsequent poll.
    let installed: Vec<Link> = remote::links(&left).into_iter().filter(|l| {
        have.iter().any(|(_, s)| s.kind == l.kind && Some(s.file) == l.file)
    }).collect();
    let pending = left.into_iter().filter(|(url, _)| {
        oneclick::entry(url).is_none_or(|link| !installed.contains(&link))
    }).collect();
    remote::keep_for(&p, &remote::again(pending, &failed))?;
    Ok(Some(o))
}

impl App {
    pub fn click(&mut self, l: Link) {
        let have = self.insted();
        self.spawn(move || Msg::Clicked(clicked(&[l], &have)));
    }

    pub fn clickdone(&mut self, o: Clicked, far: bool) {
        if !far && let [(l, _)] = o.bad[..] {
            return self.opendet(l.kind, l.id, None);
        }
        if o.tasks.iter().any(|t| ndsfallb(&t.item.name)) {
            self.fntwant();
        }
        let bad: Vec<String> = o.bad.into_iter().map(|(_, e)| e).collect();
        if o.tasks.is_empty() {
            if !bad.is_empty() {
                self.fail(bad.join(". "));
            } else if o.installed > 0 && !far {
                self.say(tr!("Already installed: {0}", mods(o.installed)));
            }
            return;
        }
        match &mut self.queue {
            Some(q) => q.left.extend(o.tasks),
            None if o.tasks.len() == 1 && bad.is_empty() => {
                for t in o.tasks {
                    self.inst3(&t.item, t.file, t.only_file, t.replaces);
                }
            }
            None => self.runq(o.tasks, false, 0),
        }
        match &mut self.queue {
            Some(q) => q.failed.extend(bad),
            None if !bad.is_empty() => self.fail(bad.join(". ")),
            None => {}
        }
    }
}
