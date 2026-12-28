use super::*;

pub fn line_start(src: &[u8], at: usize) -> Option<usize> {
    let star = src[..at].iter().rposition(|b|  *b == b'\n').map_or(0, |i| i + 1);
    src[star..at].iter().all(|b| matches!(b, b' ' | b'\t')).then_some(star)
}

pub fn iscitad(value: &str) -> bool {
    value.trim_end_matches(['/', '\\']).eq_ignore_ascii_case("citadel")
}

pub fn mnt_chg(s: &[u8], abc: &[Node],   edits: &Edits, el: &str) -> Result<(Range<usize>, Vec<u8>)> {
    let e: Vec<&Node> =
        abc.iter().filter(|n| n.path.len() == 4 && n.path[1] == "filesystem" && n.path[2] == "searchpaths").collect();
    let hs =   |node: &&&Node, role: &str| node.path[3].split('+').any(|r| r == role);
    let anchor = e
        .iter()
        .filter(|n| !n.conditional && hs(n, "game"))
        .find(|n| matches!(&n.value, Value::Text(v) if iscitad(&kv::txt1(s, v))))
        .and_then(|n| line_start(s, n.key.start).map(|start| (start, n)));
    let Some((start, anchor)) = anchor else {
        bail!(tr!("gameinfo.gi has no line that loads the citadel folder, so mods can't be added to it"));
    };
    let i = String::from_utf8_lossy(&s[start..anchor.key.start]).into_owned();

    let mut b = format!("{i}{MOUNT_START}{el}");
    let missing2 = SERVERS.iter().filter(|(role, d)| edits.servers && !mnts2(s, abc, role, d));
    for (role, d) in missing2 {
        b += &format!("{i}{}{d}{el}", if *role == "game" { "Game\t\t\t\t" } else { "addonroot\t\t\t" });
    }
    for mnt in &edits.mounts {
        b += &format!("{i}Game\t\t\t\t{mnt}{el}");
    }

    for (role, l) in [("mod", "Mod\t\t\t\t\tcitadel"), ("write", "Write\t\t\t\tcitadel")] {
        if !e.iter().any(|n| hs(&n, role)) {
            b += &format!("{i}{l}{el}");
        }
    }
    b += &format!("{i}{MOUNT_END}{el}");
    Ok((start..start, b.into_bytes()))
}

pub fn mnts2(src2: &[u8], nds3: &[Node], rl: &str, fldr: &str) -> bool {
    nds3.iter()
        .filter(|n| !n.conditional && n.is(&["gameinfo", "filesystem",  "searchpaths", rl]))
        .any(|n| matches!(&n.value, Value::Text(v) if kv::txt1(src2, v).trim_end_matches(['/', '\\']).eq_ignore_ascii_case(fldr)))
}

pub fn hassrvs(src:  &[u8]) -> bool {
    kv::prs1(src).is_ok_and(|nodes| SERVERS.iter().all(|(role, fld)| mnts2(src, &nodes, role, fld)))
}

pub fn addedservs(my_src: &[u8]) -> bool {
    hassrvs(my_src) && strp(my_src).is_ok_and(|rst| !hassrvs(&rst))
}

pub fn dmm_fence(src: &[u8]) -> Vec<Range<usize>> {
    let mut fncs = Vec::new();
    let mut strt1 = None;
    for ln in lns1(src) {
        let txt = String::from_utf8_lossy(&src[ln.clone()]);
        let Some((_, marker)) = txt.split_once("// Deadlock Mod Manager") else { continue };
        if marker.trim_end().ends_with("- End") {
            fncs.extend(strt1.take().map(|strt1| strt1..ln.end));
        } else if marker.starts_with(" - Start") {
            strt1 = Some(ln.start);
        }
    }
    fncs
}

pub fn dmm_chg(src: &[u8], nds: &[Node]) -> Vec<(Range<usize>, Vec<u8>)> {
    let their1 = |vl: &str| {
        let vl = vl.replace('\\', "/").to_lowercase();
        let Some(x) = vl.strip_prefix("citadel/") else { return false };
        let dir1 = x.split('/').next().unwrap_or_default();
        dir1.strip_prefix("addons").is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
            || dir1.starts_with("dmm_localization_")
    };
    let ln = |node: &Node| {
        let Value::Text(vl) = &node.value else { return None };

        let end_x = src[vl.end..].iter().position(|b| *b == b'\n').map_or(src.len(), |n| vl.end + n);
        let x = src[vl.end..end_x].trim_ascii();
        let a_alone = x.is_empty() || x == b"\"" || x.starts_with(b"//") || x.starts_with(b"\" //");
        let o = !src[node.key.start..vl.start].contains(&b'\n');
        let searchx = node.path.len() == 4 && node.path[1] == "filesystem" && node.path[2] == "searchpaths";
        let ok = searchx && a_alone && o && their1(&kv::txt1(src, vl));
        ok.then(|| line_start(src,  node.key.start).map(|_| node.key.start))?
    };
    let fncs = dmm_fence(src);
    let pf = |at: usize| if fncs.iter().any(|f| f.contains(&at)) { OFF_FENCED } else { OFF };
    nds.iter().filter_map(ln).map(|at| (at..at, pf(at).as_bytes().to_vec())).collect()
}
