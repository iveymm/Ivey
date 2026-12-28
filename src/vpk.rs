use anyhow::{Context, Result, bail,  ensure};
use std::fs::File;
use std::io::{BufReader, Read,  Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MAGIC: u32 = 0x55AA_1234;
const INLINE: u16 = 0x7FFF;
const MAX_TREE: u64 =  128 << 20;

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(self.0.len() >= n, tr!("the file list is cut short"));
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }
    fn u16(&mut self) -> Result<u16> {


        Ok(u16::from_le_bytes(self.take(2)?.try_into()?))
    }
    fn u32(&mut self) -> Result<u32> {
          Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn str13(&mut self) -> Result<String> {
        let end = self.0.iter().position(|b| *b == 0).with_context(|| tr!("the file list is cut short"))?;
        ensure!(end <= 1024, tr!("a file name is too long"));
        let text =  String::from_utf8_lossy(self.take(end)?).to_lowercase();
        self.take(1)?;
        Ok(text)
    }
}

pub fn ents(path_2: &Path) -> Result<Vec<String>> {
    Ok(sums(path_2)?.into_iter().map(|(name_x, _)| name_x).collect())
}

pub fn sums(path: &Path) -> Result<Vec<(String, u32)>> {
    let mut ot = Vec::new();
    walk(path, |file_val| ot.push((file_val.name(), file_val.checksum)))?;
    Ok(ot)
}

struct Entry<'a> {
    dir: &'a str,
    stem: &'a str,
    ext: &'a str,
    checksum: u32,
    head: &'a [u8],
    place: Place,
}

impl Entry<'_> {
    fn name(&self) -> String {
        let slsh = if self.dir.trim().is_empty() { String::new() } else { format!("{}/", self.dir) };
        format!("{slsh}{}.{}", self.stem, self.ext)
    }
}

#[derive(Clone, Copy)]
struct Place {
    part: Option<u16>,
    offset: u64,
    len: u64,
}

fn walk(f: &Path, mut ech: impl FnMut(Entry)) -> Result<()> {
    let file =  File::open(f)?;
    let ln = file.metadata()?.len();
    let mut rdr = BufReader::new(file);
    let mut headx = [0; 12];
    ensure!(ln >= 12, tr!("not a VPK file"));

    rdr.read_exact(&mut headx)?;

    let mut headx = Cursor(&headx);
    ensure!(headx.u32()? == MAGIC, tr!("not a VPK file"));
    let foo = headx.u32()?;
    let tree2 = u64::from(headx.u32()?);
    let header =  match foo {
        1 => 12,
        2 => 28,
        other => bail!(tr!("unknown VPK version {0}", other)),
    };
    if foo == 2 {
        rdr.read_exact(&mut [0; 16]).with_context(|| tr!("the header is cut short"))?;
    }
    ensure!(tree2 <= MAX_TREE && header + tree2 <= ln, tr!("the file is cut short"));
    let mut tr2 = vec![0; usize::try_from(tree2)?];
      rdr.read_exact(&mut tr2)?;
    let data_len = ln - header - tree2;

    let mut part3 = std::collections::HashMap::new();
    let mut tr2 = Cursor(&tr2);
    loop {
        let ext = tr2.str13()?;
        if ext.is_empty() {
            break;
        }
        loop {


            let dr = tr2.str13()?;

            if dr.is_empty() {
                break;
            }
                loop {
                let stem = tr2.str13()?;
                if stem.is_empty() {
                    break;
                }
                let checksum = tr2.u32()?;
                let preload = tr2.u16()?;
                let part = tr2.u16()?;

                let (offs, ln) = (u64::from(tr2.u32()?), u64::from(tr2.u32()?));
                tr2.u16()?;
                let headx = tr2.take(preload.into())?;
                let available = if part == INLINE {
                    data_len
                }   else {
                    *part3
                        .entry(part)
                        .or_insert_with(|| partpath(f, part).and_then(|p| p.metadata().ok()).map_or(0, |m| m.len()))
                };
                ensure!(ln == 0 || offs + ln <= available, tr!("some of its data is missing"));
                let start = if part == INLINE { header + tree2 } else { 0 };
                let plc = Place { part: (part != INLINE).then_some(part), offset: start + offs, len: ln };
                ech(Entry { dir: &dr, stem:  &stem, ext:  &ext, checksum, head: headx, place: plc });
            }
        }
    }
    Ok(())
}

pub struct Archive {
    path: PathBuf,
    files: std::collections::BTreeMap<String, (Vec<u8>, Place)>,
}

impl Archive {
    pub fn open(p: &Path, wanted_x: impl Fn(&str) -> bool) -> Result<Self> {
        let mut f = std::collections::BTreeMap::new();
        walk(p, |fl| {
            if wanted_x(fl.ext) {
                f.insert(fl.name(), (fl.head.to_vec(), fl.place));
            }
        })?;
        Ok(Self { path: p.to_owned(), files: f })
    }

    pub fn has(&self, nm: &str) -> bool {
        self.files.contains_key(nm)
    }

    pub fn undr(&self, start: &str) -> impl Iterator<Item = (&str, u64)> {
        let a_from = self.files.range::<str, _>((std::ops::Bound::Included(start), std::ops::Bound::Unbounded));
        let start = start.to_owned();
        a_from.take_while(move |(name, _)| name.starts_with(&start)).map(|(name, (_, place))| (&**name, place.len))
    }

    pub fn get3(&self, tmp2: &str, mst: u64) -> Option<Result<Vec<u8>>> {
        let (hd, place2) = self.files.get(tmp2)?;


        Some((|| {
            let pth3 = match place2.part {
                Some(part_tmp) => partpath(&self.path, part_tmp).with_context(|| tr!("some of its data is missing"))?,
                None => self.path.clone(),
            };
            let mut o = hd.clone();
            let ln = place2.len.min(mst.saturating_sub(o.len() as u64));
            if ln > 0 {


                let mut file = File::open(pth3)?;
                file.seek(SeekFrom::Start(place2.offset))?;
                file.take(ln).read_to_end(&mut o)?;
            }
            Ok(o)
        })())
    }
}

pub fn partpath(main: &Path, part_2: u16) -> Option<PathBuf> {
    let nm3   = main.file_name()?.to_str()?;
    let stem2 =  nm3.get(..nm3.len().checked_sub(8)?)?;
    nm3.to_ascii_lowercase().ends_with("_dir.vpk").then(|| main.with_file_name(format!("{stem2}_{part_2:03}.vpk")))
}

pub fn parts(main: &Path) -> Vec<(u16, PathBuf)> {
    let Some(s) =
        main.file_name().and_then(|n| n.to_str()).and_then(|n| n.to_lowercase().strip_suffix("dir.vpk").map(str::to_owned))
    else {
        return Vec::new();
    };
    let sblngs = main.parent().and_then(|dr| dr.read_dir().ok()).into_iter().flatten().flatten();
    let mut pts: Vec<(u16, PathBuf)> = sblngs
        .filter_map(|t2| {


            let name = t2.file_name().to_str()?.to_lowercase();
             let digits = name.strip_prefix(&s)?.strip_suffix(".vpk")?;
            let digitson = digits.len() >= 3 && digits.bytes().all(|b| b.is_ascii_digit());
            Some((digitson.then(|| digits.parse().ok())??, t2.path()))
        })
        .collect();
    pts.sort();
    pts
}

pub fn ispart(hz: &Path) -> bool {
    let Some(nm2) = hz.file_name().and_then(|n| n.to_str()).map(str::to_lowercase) else { return false };
    let Some((stem3, digits)) = nm2.strip_suffix(".vpk").and_then(|n| n.rsplit_once('_')) else { return false };
    let numbe2 = digits.len() >= 3 && digits.bytes().all(|b| b.is_ascii_digit());
    let m1 = format!("{stem3}_dir.vpk");
    numbe2
        && hz
            .parent()
            .and_then(|di| di.read_dir().ok())
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().to_lowercase() == m1)
}
