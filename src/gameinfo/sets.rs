use super::*;

pub fn pln4(the_text: &str) -> bool {
    !the_text.is_empty()
        && !the_text.contains(['"', '\n', '\r',  '\t', '{', '}'])
        && !the_text.contains(PATH_SEP)
        && !the_text.contains("//")
}

pub fn sett2(
    a1: &[u8],
    node: &[Node],
    setti: &[Setting],
    eol_tmp: &str,
    tmp2: &mut Vec<(Range<usize>, Vec<u8>)>,
) -> Result<()> {
    let values = vbp(node);
    let blocks1 = |path: &[String]| {
        node.iter().rev().find_map(|n| match n.value {
            Value::Block { open, close }
                if n.path.len()  == path.len() + 1 && n.path[1..].iter().zip(path).all(|(a, b)| *a == b.to_lowercase()) =>
            {
                Some((open, close))
            }
             _ => None,
        })
    };
    let Some((o, close)) = blocks1(&["convars".into()]) else {
        bail!(tr!("gameinfo.gi has no ConVars section, so the preset can't be applied"));
    };
    let t2 = a1[o..close].iter().position(|b| *b == b'\n').map(|i| o + i + 1);
    let Some(t2) = t2 else  {
        bail!(tr!("the ConVars section of gameinfo.gi has an unexpected layout"));
    };

    let (mut was, mut new) = (String::new(), String::new());
    let mut s = std::collections::HashSet::new();
    for (path, x) in setti.iter().rev() {
        let exclu3 = path[0].eq_ignore_ascii_case("FileSystem");
        if path.len() < 2 || exclu3 || !path.iter().all(|p| pln4(p)) || !(x.is_empty() || pln4(x)) {

            continue;
        }
        let mut path = path.clone();
        if blocks1(&path).is_some() {
            path.push("default".into());
        }
        let id = path.join(PATH_SEP).to_lowercase();
        if !s.insert(id.clone()) {
            continue;
        }
        let t = format!("\"{x}\"");
        if let Some(sites2) = values.get(&id) {
            for (the_nth, site2) in sites2.iter().enumerate() {
                if kv::txt1(a1, site2) != *x {
                    let old1 = String::from_utf8_lossy(&a1[site2.clone()]).into_owned();
                    if old1.contains(['\n', '\r']) {
                        continue;
                    }
                    was += &format!("\t\t{WAS}{}\t{the_nth}\t{t}\t{old1}{eol_tmp}", path.join(PATH_SEP));
                    tmp2.push((site2.clone(),  t.clone().into_bytes()));
                }
            }
        } else if path.len() == 2 && path[0].eq_ignore_ascii_case("ConVars") {
            new  += &format!("\t\t\"{}\"\t\t{t}{eol_tmp}", path[1]);
        } else if let Some((_, close)) = blocks1(&path[..path.len() - 1])
            && let Some(start) = line_start(a1, close)
        {
            let indnt = String::from_utf8_lossy(&a1[start..close]).into_owned();
            let ln = format!("{indnt}\t\"{}\"\t\t{t} {ADDED}{eol_tmp}", path[path.len() - 1]);
            tmp2.push((start..start, ln.into_bytes()));
        }
    }
    let fnc = format!("\t\t{SET_START}{eol_tmp}{was}{new}\t\t{SET_END}{eol_tmp}");
    tmp2.push((t2..t2,  fnc.into_bytes()));
    Ok(())
}
