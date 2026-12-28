use super::*;

pub struct Kept<'a> {
    pub file: File,
    pub hash: Hashed,
    pub start: Vec<u8>,
    pub room: u64,
    pub full: bool,
    pub progress: &'a Progress,
    pub wake: &'a dyn Fn(),
}

impl Write for Kept<'_> {
    fn write(&mut self, bf: &[u8]) -> std::io::Result<usize> {
        if self.progress.cancelled.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("cancelled"));
        }
        let Some(room) = self.room.checked_sub(bf.len() as u64) else {
            self.full = true;
            return Err(std::io::Error::other("too long"));
        };
        self.room = room;
        self.start.extend(bf.iter().take(4 - self.start.len().min(4)));
        self.file.write_all(bf)?;
        self.hash.write_all(bf)?;
        self.progress.done.fetch_add(bf.len() as u64, Ordering::Relaxed);
        (self.wake)();
        Ok(bf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
           self.file.flush()
    }
}

pub fn unpk(sr: impl Read, res: &mut impl Write) -> Result<()> {
    let mut sr = BufReader::with_capacity(1 << 16, sr);
    let mut m = [0; 4];
    sr.read_exact(&mut m)?;

    let mut sr = m.chain(sr);
    if m.starts_with(b"BZh") {
        std::io::copy(&mut bzip2::read::MultiBzDecoder::new(sr), res)?;
        return Ok(());
    }
    ensure!(is_zst(m), "neither zstd nor bzip2");

    use ruzstd::decoding::{StreamingDecoder, errors::FrameDecoderError, errors::ReadFrameHeaderError};
    while  !sr.fill_buf()?.is_empty() {
        match StreamingDecoder::new(&mut sr) {
            Ok(mut frame) => {
                std::io::copy(&mut frame, res)?;
            }
             Err(FrameDecoderError::ReadFrameHeaderError(ReadFrameHeaderError::SkipFrame { length, .. })) => {
                let skppd = std::io::copy(&mut (&mut sr).take(length.into()), &mut std::io::sink())?;
                ensure!(skppd == u64::from(length), "cut off");
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

pub fn is_zst(magi: [u8; 4]) -> bool {
    magi == [0x28, 0xb5, 0x2f, 0xfd] || matches!(magi, [0x50..=0x5f, 0x2a, 0x4d, 0x18])
}

pub struct Wanted<'a> {
    pub hash: &'a str,
    pub size: Option<u64>,
    pub room: u64,
}

pub fn keep(src1: impl Read, new_path: &Path, w: &Wanted, progress: &Progress, wake: &dyn Fn()) -> Result<Option<(String, u64)>> {
    let dir1 = new_path.parent().context("no folder")?;
    let cur_writ = || tr!("{0} can't be written", new_path.display());
       fs::create_dir_all(dir1).with_context(cur_writ)?;
    let prt = new_path.with_extension(format!("{}{}.{PART}", ownparts(), PARTS.fetch_add(1, Ordering::Relaxed)));
    let room = w.size.unwrap_or(u64::MAX).min(w.room);
    let result = (|| {
        ensure!(!progress.cancelled.load(Ordering::Relaxed), "cancelled");
        let file2 = File::create(&prt).with_context(cur_writ)?;
        let mut kept_tmp = Kept { file: file2, hash: Hashed::default(), start: Vec::new(), room, full: false, progress, wake };
        if let Err(e) = unpk(src1, &mut kept_tmp) {
            if progress.cancelled.load(Ordering::Relaxed) {
                bail!("cancelled");
            }
            if kept_tmp.full && w.size.is_some_and(|si| si <= w.room) {
                return Ok(None);
            }
            ensure!(!kept_tmp.full, tr!("The files of this server are too large"));
            store::log(&format!("{}: {e:#}", new_path.display()));
            bail!(tr!("the download was interrupted or damaged. Try again"));
        }
        ensure!(
            kept_tmp.start  == [0x34, 0x12, 0xaa, 0x55],
            tr!("The server's host offers something that is not a file for Deadlock")
        );


        kept_tmp.file.sync_all()?;
        let (sum,  l) = (kept_tmp.hash.txt1(), room - kept_tmp.room);
        if !sum.starts_with(w.hash) || w.size.is_some_and(|si| si != l) {
            return Ok(None);
        }
        drop(kept_tmp.file);
        ensure!(!progress.cancelled.load(Ordering::Relaxed), "cancelled");
        fs::rename(&prt, new_path).with_context(cur_writ)?;
        Ok(Some((sum, l)))
    })();
    if !matches!(result, Ok(Some(_))) {
        let _ = fs::remove_file(prt);
    }
    result
}

pub const PART: &str = "ivey-part";
pub static PARTS: AtomicU64 = AtomicU64::new(0);

pub fn ownparts() -> String {
    format!("{}-", std::process::id())
}
