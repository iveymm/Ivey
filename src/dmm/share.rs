use super::*;

pub fn code(text: &str) -> Option<&str> {
    let start = text.find("profile_")?;
    let y = &text[start..];
    let thing = y.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(y.len());
    let (code, id) = (&y[..thing], &y[8..thing]);
    (id.len() == 26 && id.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())).then_some(code)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub link: Link,
    pub files: Vec<String>,
}

pub fn shrd(c: &str) -> Result<(Vec<Wanted>, usize)> {
    let (s, bdy) = net::get(&format!("{API}/{c}"), &[], 32 << 20)?;
    match s {
        200  => {}
        404 => bail!(tr!("There is no shared profile with this code")),
        _ => bail!(tr!("Deadlock Mod Manager's server refused the request (HTTP {0})", s)),
    }
    let ans: Value =
        serde_json::from_slice(&bdy).with_context(|| tr!("Deadlock Mod Manager's server sent an answer that can't be read"))?;
    Ok(want3(&ans))
}

pub fn want3(answer: &Value) -> (Vec<Wanted>, usize) {
    let order: Vec<&str> = answer["payload"]["loadOrder"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();


    let mut mods: Vec<&Value> = answer["payload"]["mods"].as_array().into_iter().flatten().collect();
    let id = |m: &Value| m["remoteId"].as_str().unwrap_or_default().to_owned();
    mods.sort_by_key(|m| order.iter().position(|othr| *othr == id(m)).unwrap_or(order.len()));
    let mut ot: Vec<Wanted> = Vec::new();
    let mut unk = 0;
    for m in mods {
        let Some((mut kind, number))   = on_gb(&id(m)) else {
            unk += 1;
            continue;
        };
        if m["submissionType"] == "sound" {
            kind = Kind::Sound;
        }
        let x1 = m["selectedDownloads"].as_array().filter(|aa| !aa.is_empty());
        let dls = x1.map_or(std::slice::from_ref(&m["selectedDownload"]), Vec::as_slice);
        let tree = m["fileTree"]["files"].as_array().map_or(&[][..], Vec::as_slice);
        for d in dls {
            let archv = d["file"].as_str().unwrap_or_default();
            let i = |f: &&Value| f["archive_name"].as_str().is_none_or(|nme| nme.is_empty() || nme == archv);
            let on = |f: &&Value| f["is_selected"] == true;
            let fp = |f: &Value| {
                let fp = f["path"].as_str().or(f["name"].as_str())?.replace('\\', "/");
                Some(fp.strip_prefix(&format!("{archv}/")).map(str::to_owned).unwrap_or(fp))
            };
            let filess1: Vec<String> = tree.iter().filter(i).filter(on).filter_map(fp).collect();
            if filess1.is_empty() && tree.iter().any(|f| i(&f)) {
                continue;


            }
            let new = Wanted { link: Link { kind, id: number, file:  file_of(d) }, files: filess1 };
            if ot.iter().all(|w| w.link != new.link) {
                ot.push(new);
            }
        }
    }
    (ot, unk)
}

