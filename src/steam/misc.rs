use super::*;

pub fn accid(rt3: &Path) -> Option<u32> {
    let vdf = std::fs::read(rt3.join("config/loginusers.vdf")).ok()?;
    let prs = kv::prs4(&vdf).ok()?;
    let usr =
        ["mostrecent", "autologin"].iter().find_map(|key| prs.iter().find(|(p, v)| p.len() == 3 && p[2] == *key && v == "1"))?;
    u32::try_from(usr.0[1].parse::<u64>().ok()?.checked_sub(76_561_197_960_265_728)?).ok()
}

pub fn open_dir(qq: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(qq)?;
    let mut c = Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(qq).spawn()?;
    std::thread::spawn(move || c.wait());
    Ok(())
}

pub fn splitargs(text: &str) -> Vec<String> {
    let mut ret = Vec::new();
    let mut crrnt_2: Option<String> = None;
    let mut abc = false;

    for c in text.chars() {
        match c {
                '"' => {
                abc = !abc;
                crrnt_2.get_or_insert_default();
            }
            c if c.is_whitespace() && !abc => ret.extend(crrnt_2.take()),
            c => crrnt_2.get_or_insert_default().push(c),
        }
    }
    ret.extend(crrnt_2);
    ret
}
