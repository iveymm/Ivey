use super::*;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stamp {
    pub length: u64,
    pub changed: u64,
    pub sum: String,
}

pub fn stmp(path: &Path, hsh: &str) -> std::io::Result<Stamp> {
    let mt = path.metadata()?;
    let changed = mt.modified()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    Ok(Stamp { length: mt.len(), changed, sum: hsh.into() })
}

pub type Ours = BTreeMap<String, Stamp>;

pub fn ours_pat() -> PathBuf {
    store::dir().join("server-files.json")
}

pub fn sum(pth2: &Path) -> Result<String> {
    let mut hash1 = Hashed::default();
    std::io::copy(&mut File::open(pth2)?, &mut hash1)?;
    Ok(hash1.txt1())
}

#[derive(Default)]
pub struct Hashed(pub Sha256);

impl Hashed {
    pub fn txt1(self) -> String {
        self.0.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl Write for Hashed {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn isthere(path: &Path, k: Option<&Stamp>, wntd: &str, sz: Option<u64>) -> bool {
    let Ok(length) = path.metadata().map(|m| m.len()) else { return false };
    if sz.is_some_and(|sz| sz != length) {
        return false;
    }
    if let Some(k) = k
        && stmp(path, &k.sum).is_ok_and(|nw1| nw1 == *k)
    {
        return k.sum.starts_with(wntd);
    }
    sum(path).is_ok_and(|sm| sm.starts_with(wntd))
}

pub fn isours(path: &Path, knwn3: Option<&Stamp>) -> bool {
    let Some(knwn3) = knwn3 else { return false };
    let Ok(nw2) = stmp(path, &knwn3.sum) else  { return false };
    nw2 == *knwn3 || (nw2.length == knwn3.length && sum(path).is_ok_and(|sum| sum ==  knwn3.sum))
}

pub fn nds2(gm: &Game, addr: &str, u: bool) -> Result<Needs> {
    let addr = resolv(addr)?;
    let info = if u { ask(addr, ABOUT, b'I')?.and_then(|a| get_about(&a, addr)) } else { None };
    let mut ot = Needs { address: addr, about: info, files: Vec::new(), source: None, other_maps: Vec::new() };
    let rls = rls4(addr)?;
    if rls.get("dw_ver").is_none_or(|v| v.trim() != "1") {
        return   Ok(ot);
    }
    ot.source = rls.get("dw_fastdl").and_then(|text| rdsrc1(text));
    let o: Ours = store::load(&ours_pat())?.unwrap_or_default();
    let mut cntnts = rd_cont(&rls, "dw_addons", false);
    cntnts.extend(rd_cont(&rls, "dw_maps", true));
    for a_cont in cntnts {
        let path = gm.citad().join(a_cont.file());
        let kn = o.get(&a_cont.file());
        if a_cont.map && path.exists() && !isours(&path, kn) {
            if a_cont.size.is_some_and(|size_x| path.metadata().is_ok_and(|m| m.len() != size_x)) {
                ot.other_maps.push(a_cont.name);
            }
        } else if !isthere(&path, kn, &a_cont.hash, a_cont.size) && !ot.files.contains(&a_cont) {

            ot.files.push(a_cont);
        }
    }
    Ok(ot)
}
