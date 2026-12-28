use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Content {
    pub map: bool,
    pub name: String,
    pub hash: String,
    pub size: Option<u64>,
}

impl Content {
    pub fn file(&self) -> String {
        format!("{}/{}.vpk", if self.map { "maps" } else { "deadworks_addons/vpks" }, self.name)
    }
}

pub fn isname(s: &str) -> bool {

    let device = |s: &str| {
        let port = s.strip_prefix("com").or(s.strip_prefix("lpt"));
        ["con", "prn", "aux", "nul"].contains(&s) || port.is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
    };
    (1..=64).contains(&s.len()) && s.bytes().all(|b|   b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') && !device(s)
}

pub fn is2(t: &str, length: usize) -> bool {
    t.len() == length && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn rd_cont(rules: &HashMap<String, String>, k: &str, foo: bool) -> Vec<Content> {
    let read =  |entr2: &str| {
        let mut parts = entr2.split(':');
        let (na, hsh, s, rest) = (parts.next()?, parts.next()?, parts.next(), parts.next());
        let s = match s {
            Some(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => Some(s.parse().ok()?),
            Some(_) => return None,
            None => None,
        };
            (rest.is_none() && isname(na) && is2(hsh, 16)).then(|| Content {
            map: foo,
            name: na.into(),
            hash: hsh.into(),
            size: s,
        })
    };
    rules.get(k).map(|lst| lst.split(',').filter_map(read).collect()).unwrap_or_default()
}

pub fn rdsrc1(txt: &str) -> Option<String> {
    let txt = txt.trim().trim_end_matches('/');
    let (schm, r) = txt.split_once("://")?;
    let h =   r.split('/').next()?;
    let qq = matches!(schm.to_ascii_lowercase().as_str(), "http" | "https") && !h.is_empty();
    let plain1 = txt.bytes().all(|b| b.is_ascii_graphic()) && !txt.contains(['@', '?', '#', '\\', '"', '<', '>']);
    (qq && plain1 && txt.len()  <= 512).then(|| txt.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Needs {
    pub address: SocketAddr,
    pub about: Option<Server>,
    pub files: Vec<Content>,
    pub source: Option<String>,
    pub other_maps: Vec<String>,
}

impl Needs {
    pub fn size(&self) -> Option<u64> {
        self.files.iter().map(|f| f.size).try_fold(0u64, |s, size| s.checked_add(size?))
    }

    pub fn host(&self) -> Option<&str> {
        self.source.as_ref()?.split('/').nth(2)
    }
}
