use anyhow::{Context, Result, bail};
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};

const MAX_UNPACKED: u64 = 8 << 30;

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Zip,
    SevenZip,
    Rar,
}

fn fmt3(path: &Path) -> Result<Option<Format>> {
    let mut the_magic = Vec::new();
    File::open(path)?.take(8).read_to_end(&mut the_magic)?;
    Ok(match  &the_magic[..] {
        [b'P', b'K', ..] => Some(Format::Zip),
        [b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C,  ..] => Some(Format::SevenZip),
        [b'R', b'a', b'r', b'!', ..] => Some(Format::Rar),
        _ => None,
    })
}

// magic
pub fn unpvpks(sr: &Path, a_dst:  &Path) -> Result<Vec<PathBuf>> {
      let mut budget = MAX_UNPACKED;
    let files2 = extr(sr, a_dst, "vpk", &mut budget)?;
    if !files2.is_empty() {
        return Ok(files2);
    }
    let ne_dir =   a_dst.join(".nested");
    let mut out = Vec::new();
    for ext in ["zip", "7z", "rar"] {
        for (i, nested) in extr(sr, &ne_dir.join(ext), ext, &mut budget)?.iter().enumerate() {
            let in1 = nested.strip_prefix(ne_dir.join(ext))?.with_extension("");
            let mut targe = a_dst.join(in1);
            if targe.exists() {
                targe.as_mut_os_string().push(format!(" {ext}{i}"));
            }
            out.extend(extr(nested, &targe, "vpk", &mut budget)?);
        }
    }
    if ne_dir.exists() {
        fs::remove_dir_all(&ne_dir)?;
    }
    Ok(out)
}

fn cln4(part_tmp: &str) -> Option<String> {
    let mut name: String =
        part_tmp.chars().map(|c| if c.is_control() || r#"<>:"|?*\/"#.contains(c) { '_' } else { c }).take(120).collect();
        name.truncate(name.trim_end_matches(['.', ' ']).len());
    let s = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    let d  = matches!(s.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (s.len() == 4 && (s.starts_with("COM") || s.starts_with("LPT")) && s.ends_with(|c: char| c.is_ascii_digit()));
    if d {
        name.insert(0, '_');
    }
    (!name.is_empty()).then_some(name)
}

fn trgt1(nm2: &str, dst: &Path, ext: &str) -> Result<Option<PathBuf>> {
    let x1: Vec<&str> = nm2.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".").collect();
    let Some(foo) = x1.last() else { return   Ok(None) };
    let new_wanted = foo.to_lowercase().ends_with(&format!(".{ext}")) && !foo.starts_with("._")  && x1[0] != "__MACOSX";
    if !new_wanted {
        return Ok(None);
    }
    let absol = nm2.starts_with(['/', '\\']) || x1[0].ends_with(':');
    if absol || x1.contains(&"..") {
        bail!(tr!("the archive tries to write outside its folder, so it was not unpacked"));
    }
    let mut pth = dst.to_owned();
    for prt in x1 {
        pth.push(cln4(prt).context(tr!("the archive has a file without a usable name"))?);
    }
    Ok(pth.to_string_lossy().to_lowercase().ends_with(&format!(".{ext}")).then_some(pth))
}

struct Budgeted<'a> {
    file: File,
    left: &'a mut u64,
}

impl Write for Budgeted<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {


        if buf.len() as u64 > *self.left {
            return Err(io::Error::other(tr!("the archive unpacks to more than 8 GB")));
        }
        let n = self.file.write(buf)?;
        *self.left -= n as u64;
        Ok(n)
    }


    fn flush(&mut self) -> io::Result<()>  {
        self.file.flush()
    }
}

fn mk4<'a>(path: &Path, le: &'a mut u64) -> io::Result<Budgeted<'a>> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    Ok(Budgeted { file: File::create_new(path)?, left: le })
}

fn extr(in1: &Path, dst: &Path, ext: &str, left: &mut u64) -> Result<Vec<PathBuf>> {
    let mut a_out = Vec::new();
    match fmt3(in1)? {
        None => bail!(tr!("this file is not a ZIP, 7z or RAR archive")),
        Some(Format::Zip) => {
            let mut zip2 = zip::ZipArchive::new(BufReader::new(File::open(in1)?)).context(tr!("the ZIP file is damaged"))?;
            for i in 0..zip2.len() {
                let mut entry = zip2.by_index(i).context(tr!("this ZIP file can't be unpacked"))?;
                if !entry.is_file() {
                    continue;
                }
                let nme = entry.name().context(tr!("a file name in the ZIP can't be read"))?.into_owned();
                if let Some(p) = trgt1(&nme, dst, ext)? {
                    io::copy(&mut entry, &mut mk4(&p, left)?).context(tr!("could not unpack the ZIP file"))?;
                    a_out.push(p);
                }
            }
        }
        Some(Format::SevenZip) => {
            let mut fails1 = None;
            let r = sevenz_rust2::decompress_file_with_extract_fn(in1, dst, |entry, rdr, _| {
                let mut step = || -> Result<()> {
                    let p = if entry.is_directory() { None } else { trgt1(entry.name(), dst, ext)? };
                    if let Some(p) = p {
                        io::copy(rdr, &mut mk4(&p, left)?)?;
                        a_out.push(p);
                    } else {
                        io::copy(rdr, &mut io::sink())?;
                    }
                    Ok(())
                };
                match step() {
                    Ok(()) => Ok(true),
                    Err(e) => {
                        fails1 = Some(e);
                        Ok(false)
                    }
                }
            });
            if let Some(e) = fails1 {
                return Err(e.context(tr!("could not unpack the 7z file")));
            }
            r.context(tr!("could not unpack the 7z file"))?;
        }
        Some(Format::Rar) => {
             let hint = tr!("could not unpack the RAR file. If it opens elsewhere, repack it as ZIP and add that");
            let mut rr = rar_reader::Archive::open_path(in1, rar_reader::Limits::default()).context(hint)?;
            for i in 0..rr.entries().len() {
                let entry = &rr.entries()[i];
                if !entry.is_file() {
                    continue;
                }
                let nme = entry.sanitized_path().context(hint)?;


                if let Some(p) = trgt1(&nme,  dst, ext)? {
                    rr.extract(i, &mut mk4(&p, left)?).context(hint)?;
                    a_out.push(p);
                }


            }
        }
    }
    Ok(a_out)
}
