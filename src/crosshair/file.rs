use super::*;

pub const  FILE: &str = "citadel_hero_settings.lst";
pub const EMPTY: &str =   "<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->\n{\n\tbase =\n\t{\n\t}\n\theroes =\n\t{\n\t}\n}\n";

pub fn files(game: &Game) -> Vec<PathBuf> {
    let own = game.citad().join("cfg").join(FILE);
    let account = game
        .steam
        .as_ref()
        .and_then(|root| Some(root.path.join(format!("userdata/{}/{APP_ID}/remote/cfg", accid(&root.path)?)).join(FILE)));
    let account = account.filter(|p| p.is_file());
    let own = Some(own).filter(|own| account.is_none() || own.is_file());
    account.into_iter().chain(own).collect()
}

pub struct Base {
      pub values: Vec<(String, Range<usize>)>,
    pub end: usize,
}

pub struct Reader<'a> {
    pub src: &'a [u8],
    pub at: usize,
}

impl Reader<'_> {
     pub fn strts(&self, tmp2: &[u8]) -> bool {
        self.src[self.at..].starts_with(tmp2)
    }

    pub fn skip_to(&mut self, end: &[u8]) -> Option<()> {
        self.at += self.src[self.at..].windows(end.len()).position(|w| w == end)? + end.len();
        Some(())
    }

    pub fn blan(&mut self) -> Option<()> {
        loop {
            if self.strts(b"//") {
                let re = &self.src[self.at..];
                self.at += re.iter().position(|b| *b == b'\n').unwrap_or(re.len());
            } else if self.strts(b"/*")   {
                self.skip_to(b"*/")?;
            } else if self.src.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                 self.at += 1;
            } else {
                return Some(());
            }
        }
    }

    pub fn takes(&mut self, sign: u8) -> Option<bool> {
        self.blan()?;
        let hit = self.src.get(self.at) == Some(&sign);
        self.at += usize::from(hit);
        Some(hit)
    }

    pub fn wrd(&mut self) -> Option<Range<usize>> {
        self.blan()?;
        let strt1 = self.at;
        if self.strts(b"\"\"\"") {
            return None;
        }
        if self.takes(b'"')? {
            loop {
                match self.src.get(self.at)? {
                    b'"' => break,
                    b'\\' => self.at += 2,
                    b'\n' => return None,
                    _ => self.at += 1,
                }
            }
            self.at +=  1;
        } else {
            let pln = |b: &&u8| b.is_ascii_alphanumeric() || b"_.+-".contains(b);
            self.at += self.src[self.at..].iter().take_while(pln).count();
        }
        (self.at > strt1).then_some(strt1..self.at)
    }

    pub fn obj(&mut self, depth: usize) -> Option<Vec<(Range<usize>, Item)>> {
        let mut out = Vec::new();
        while !self.takes(b'}')? {
            let nm = self.wrd()?;
            if !self.takes(b'=')? || depth > 32 {
                return None;
            }
            let item = if self.takes(b'{')?   {
                let insd = self.obj(depth + 1)?;
                Item::Object(insd,   self.at - 1)
            } else  {
                Item::Value(self.wrd()?)
            };
            out.push((nm, item));
        }
        Some(out)
    }
}

pub enum Item {
    Value(Range<usize>),
    Object(Vec<(Range<usize>, Item)>, usize),
}

pub fn bare(s: &[u8], the_range: &Range<usize>) -> String {
    String::from_utf8_lossy(&s[the_range.clone()]).trim_matches('"').to_owned()
}

pub fn base(src: &[u8]) -> Result<Base> {
    let find1 = || {
        let mut reade = Reader { src, at: if src.starts_with(b"\xef\xbb\xbf") { 3 } else { 0 } };
        reade.blan()?;
        if !reade.strts(b"<!--") {
            return None;
        }
        reade.skip_to(b"-->")?;
        let r0 = reade.takes(b'{')?.then(|| reade.obj(0))??;
        reade.blan()?;
        if reade.at < src.len() && src[reade.at..].iter().any(|b| *b != 0) {
            return None;
        }
        let mut a = r0.into_iter().filter(|(s, _)| bare(src, s).eq_ignore_ascii_case("base"));
        let (Some((_, Item::Object(in1, end))), None)  = (a.next(),  a.next()) else { return None };
        let mut values = Vec::new();
        for (s, itemx) in in1 {
            if let Item::Value(values1) = itemx {
                values.push((bare(src, &s).to_ascii_lowercase(), values1));
            }
        }
        Some(Base { values, end })
    };
    find1().context(tr!("Deadlock's crosshair file has a form ivey doesn't know, so it was left alone"))
}

pub fn key(i: usize) -> String {
    format!("crosshair_{}", NAMES[i].0)
}

pub fn cur3(gm1: &Game) -> Option<Crosshair> {
    files(gm1).iter().find_map(|the_path| {
        let s = std::fs::read(the_path).ok()?;
        let b0 = base(&s).ok()?;
        let mut out = Crosshair::default();
        for (name, valu) in &b0.values {
            if let Some(i) = (0..NAMES.len()).find(|i| key(*i) == *name) {
                out.set(i, &bare(&s, valu));
            }
        }
        Some(out)
    })
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Backup {
     pub path: PathBuf,
    pub made: bool,
    pub values: BTreeMap<String, (Option<String>, String)>,
}

pub fn bakpath() -> PathBuf {
    store::dir().join("crosshair-backup.json")
}

pub fn hasbak() -> bool {
    bakpath().exists()
}

pub fn edt(in1: &[u8], v:   &BTreeMap<String, Option<String>>) -> Result<Vec<u8>> {
    let bs =  base(in1)?;
    let mut edits: Vec<(Range<usize>, Vec<u8>)> = Vec::new();
    let line = |at: usize| in1[..at].iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    let s = line(bs.end);
    let ownline = in1[s..bs.end].iter().all(u8::is_ascii_whitespace);
    let place = if ownline { s } else { bs.end };
    let el = if in1.windows(2).any(|w| w == b"\r\n") { "\r\n" } else { "\n" };

    let mut new = String::new();
    for (name, val) in v {
        let known: Vec<_> = bs.values.iter().filter(|(n, _)| n == name).collect();
        match (val, &known[..]) {
            (Some(val), []) => new += &format!("\t\t{name} = {val}{el}"),
            (Some(val), known) => edits.extend(known.iter().map(|(_, at)| (at.clone(), val.clone().into_bytes()))),
            (None, known) => {
                for (_, at) in known.iter() {
                    let frm = line(at.start);
                    let to = in1[at.end..].iter().position(|b| *b == b'\n').map_or(in1.len(), |n| at.end + n + 1);
                    let text = String::from_utf8_lossy(&in1[frm..at.start]).to_ascii_lowercase();
                    let aln = text.trim().trim_end_matches('=').trim().trim_matches('"') == name
                        && in1[at.end..to].iter().all(u8::is_ascii_whitespace);
                    ensure!(aln, tr!("Deadlock's crosshair file has a form ivey doesn't know, so it was left alone"));
                    edits.push((frm..to, Vec::new()));
                }
            }
        }
    }
    if !new.is_empty() {
        let lead = if ownline { "" } else { el };
        edits.push((place..place, format!("{lead}{new}").into_bytes()));
    }
    edits.sort_by_key(|(at, _)| at.start);
    let mut out = in1.to_vec();
    for (at, new) in edits.into_iter().rev() {
        out.splice(at, new);
    }
    crate::crosshair::base(&out)?;
    Ok(out)
}

pub fn same(a: &str, b: &str) -> bool {
    let plain = |s: &str| s.trim_matches('"').to_ascii_lowercase();
    let (a, b) = (plain(a), plain(b));
    a == b || matches!((a.parse::<f64>(), b.parse::<f64>()), (Ok(a), Ok(b)) if (a - b).abs() < 0.001)
}

pub fn slnt3(i: usize) -> String {
    Crosshair::default().txt1(i)
}

pub fn set1(game: &Game,  crosshair: Crosshair) -> Result<()> {
    let mut bckps: Vec<Backup> = store::load(&bakpath())?.unwrap_or_default();
    let mut td = Vec::new();
    for a1 in files(game) {
        let (the_old, made) = match std::fs::read(&a1) {
            Ok(the_old) => (the_old, false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (EMPTY.as_bytes().to_vec(), true),
            Err(e) => return Err(e).with_context(|| tr!("can't read {0}", a1.display())),
        };
        let base = base(&the_old)?;
        let kept2 = bckps.iter().find(|b| b.path == a1);
        let made = made || kept2.is_some_and(|b| b.made);
        let (mut values, mut back) = (BTreeMap::new(), Backup { path: a1, made, values: BTreeMap::new() });
        for i in 0..NAMES.len() {
            let name2 = key(i);
            // meh
            let no = base.values.iter().rfind(|(n, _)| *n == name2).map(|(_, at)| String::from_utf8_lossy(&the_old[at.clone()]));
            let text = crosshair.pln4().txt1(i);
            let text =   if no.as_ref().is_some_and(|no| !no.starts_with('"'))  { text } else { format!("\"{text}\"") };
            let old1 = match kept2.and_then(|b| b.values.get(&name2)) {
                 Some((old1, mine1)) if same(mine1, no.as_deref().unwrap_or(&slnt3(i))) => old1.clone(),
                _ => no.map(|no| no.into_owned()),
            };
            back.values.insert(name2.clone(), (old1, text.clone()));
            values.insert(name2, Some(text));
        }
        td.push((back, edt(&the_old, &values)?));
    }
    for (back, new) in td {
        let a1 = back.path.clone();
        let mut wth = bckps.clone();
        wth.retain(|b| b.path != a1);
        wth.push(back);
        store::save(&bakpath(), &wth)?;
        if let Err(e) = wr(&a1, &new) {
            if bckps.is_empty() {
                std::fs::remove_file(bakpath())?;
            } else {
                store::save(&bakpath(), &bckps)?;
            }
            return Err(e);
        }
        bckps = wth;
    }
    Ok(())
}

pub fn wr(path: &Path, b: &[u8]) -> Result<()> {
    let result = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| gameinfo::repl(path, b, None));
    result.with_context(|| tr!("can't write {0}", path.display()))
}

pub fn unset() -> Result<bool> {
    let Some(backups) = store::load::<Vec<Backup>>(&bakpath())? else {
        bail!(tr!("there is no earlier crosshair to restore"))
    };
    let mut todo = Vec::new();
    let mut whl = true;
    for bak in backups {
        let old = match std::fs::read(&bak.path)  {
            Ok(old) => old,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && bak.path.parent().is_some_and(Path::is_dir) => continue,
            Err(e) => return Err(e).with_context(|| tr!("can't read {0}", bak.path.display())),
        };
        let bs = base(&old)?;
        let mut values_tmp = BTreeMap::new();
        for i in 0..NAMES.len() {
            let nm = key(i);
            let Some((befores1, ours)) = bak.values.get(&nm) else { continue };

            let t1 = bs.values.iter().rfind(|(n, _)|  *n == nm).map(|(_, at)| String::from_utf8_lossy(&old[at.clone()]));
            let t1 = t1.map_or_else(|| slnt3(i), |t1| t1.into_owned());
            if same(ours, &t1) {
                values_tmp.insert(nm, befores1.clone());
            } else {
                    whl &= same(befores1.as_deref().unwrap_or(&slnt3(i)), &t1);
            }
        }
        let new_x = edt(&old, &values_tmp)?;
        todo.push((bak, new_x));

    }
    for  (bak, new_x) in todo  {
        if bak.made && new_x == EMPTY.as_bytes() {
            std::fs::remove_file(&bak.path)?;
        } else {
            wr(&bak.path, &new_x)?;
        }
    }
    std::fs::remove_file(bakpath())?;
    Ok(whl)
}
