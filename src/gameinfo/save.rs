use super::*;

pub fn vrfy(r: &[u8], clean: &[u8], e: &Edits) -> Result<()> {
    let nodes = kv::prs1(r).context(tr!("the edited gameinfo.gi would be broken"))?;
    let games: Vec<String> = nodes
        .iter()
        .filter(|n| n.is(&["gameinfo", "filesystem",  "searchpaths", "game"]))
        .filter_map(|n| match &n.value {
            Value::Text(v) => Some(kv::txt1(r, v)),
            Value::Block { .. } => None,
        })
        .collect();
    let mo =  games.windows(e.mounts.len().max(1)).any(|w| w == e.mounts);
    if !e.mounts.is_empty() && !mo {


        bail!(tr!("mods could not be added to gameinfo.gi"));
    }
    if e.servers && !hassrvs(r) {
        bail!(tr!("mods could not be added to gameinfo.gi"));
    }
    if strp(r)? != clean {
        bail!(tr!("the change to gameinfo.gi could not be made undoable, so nothing was written"));
    }
    Ok(())
}

pub fn upd3(fp: &Path, edits: &Edits) -> Result<bool> {
    let fp =  &fp.canonicalize().with_context(|| tr!("{0} is missing", fp.display()))?;
    let in1 = fs::read(fp).with_context(|| tr!("can't read {0}", fp.display()))?;
    let out = set1(&in1, edits)?;
    if out == in1 {
        return Ok(false);
    }
    let cur_meta = fs::metadata(fp)?;
    if cur_meta.permissions().readonly() {
        bail!(tr!("{0} is read-only. Clear the read-only setting on the file and try again", fp.display()));
    }
    repl(fp, &out, Some(cur_meta.permissions())).with_context(|| tr!("can't write {0}", fp.display()))?;
    Ok(true)
}

pub fn repl(path: &Path, bts: &[u8], permissi: Option<fs::Permissions>) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".ivey-tmp-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let tmp = path.with_file_name(name);
    let writ = || {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp)?;
        file.write_all(bts)?;
        file.sync_all()?;
        drop(file);
        if let Some(permissi) = permissi {
            // old
            fs::set_permissions(&tmp, permissi)?;
        }
        fs::rename(&tmp, path)
    };
    writ().inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}
