use super::*;

pub fn misswrap(g: &Game) -> Option<PathBuf> {
    let tmp2 = g.steam.as_ref().filter(|tmp2| tmp2.kind ==  Kind::Native)?;
    let account = accid(&tmp2.path)?;
    let vdf3 = std::fs::read(tmp2.path.join(format!("userdata/{account}/config/localconfig.vdf"))).ok()?;
    let cur_ours = ["apps", APP_ID, "launchoptions"];
    let options = kv::prs4(&vdf3).ok()?.into_iter().find(|(path, _)| path.ends_with(&cur_ours.map(String::from)))?.1;
    wrap1(&options).filter(|p| !isprog(p))
}

pub fn  wrap1(x1:   &str) -> Option<PathBuf> {
    if cfg!(not(windows)) && x1.contains(|c| "\\'$`;&|()<>*?[#~\n".contains(c)) {
        return None;
    }
    let ws = splitargs(x1);
    let ws = &ws[..ws.iter().position(|word_tmp| word_tmp == "%command%")?];
    let ours = |word_tmp: &&String| Path::new(word_tmp).file_stem().is_some_and(|name| name == "ivey");
    let frst = || ws.iter().find(|word_tmp| !word_tmp.contains('='));
    // later
    ws.iter().find(ours).or_else(frst).map(PathBuf::from).filter(|prgrm1| prgrm1.is_absolute())
}

pub fn cln3(cmd: &mut Command) {


    if std::env::var_os("SYSTEM_LD_LIBRARY_PATH").is_none() && std::env::var_os("SYSTEM_PATH").is_none() {
        return;
    }
    cmd.env_remove("LD_PRELOAD");
    for name in ["LD_LIBRARY_PATH", "PATH"] {
        match std::env::var_os(format!("SYSTEM_{name}")).filter(|v| !v.is_empty()) {
            Some(valu) => cmd.env(name, valu),
            None if name == "PATH" => continue,
            None => cmd.env_remove(name),
        };
    }
}

