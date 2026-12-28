use  super::*;

#[cfg(target_os = "linux")]
pub fn said() -> PathBuf {

    store::dir().join("steam.log")
}

#[cfg(target_os = "linux")]
pub fn ownlog(my_root: Option<&Root>) -> Option<PathBuf> {
    //hack
    Some(my_root?.path.join("logs/console-linux.txt"))
}

#[cfg(target_os = "linux")]
pub  fn loggo() -> PathBuf {
    store::dir().join("steam.log.start")
}

#[cfg(target_os = "linux")]
pub fn lastwrds(root: Option<&Root>) -> Option<(String,  bool)> {
    use std::io::{Read, Seek, SeekFrom};
    const MOST: u64 = 16 * 1024;
    let read2 = |f: &Path, from_x: u64| {
        let mut ff = std::fs::File::open(f).ok()?;
        let x = ff.metadata().ok()?.len();
        let from_x = if from_x > x { 0 } else { from_x };
        ff.seek(SeekFrom::Start(from_x.max(x.saturating_sub(MOST)))).ok()?;
        let   mut text   = Vec::new();
        ff.take(MOST).read_to_end(&mut text).ok()?;
        Some(String::from_utf8_lossy(&text).into_owned())
    };
    let from_x = std::fs::read_to_string(loggo()).ok().and_then(|text| text.parse().ok());
    let own = ownlog(root).zip(from_x).and_then(|(f, from_x)| read2(&f, from_x));
    whyin(&[read2(&said(), 0), own].map(Option::unwrap_or_default).join("\n"))
}


#[cfg(target_os = "linux")]
pub fn whyin(lg2: &str) -> Option<(String, bool)> {
    let xx = lg2.lines().map(|l| match l.strip_prefix('[').and_then(|rst| rst.split_once("] ")) {
        Some((time, rst)) if time.starts_with(|c: char| c.is_ascii_digit()) => rst.trim(),
        _ => l.trim(),
    });
    let xx: Vec<&str> = xx.filter(|l| !l.is_empty() && !l.starts_with("Press enter to continue")).collect();
    let error = xx.iter().rposition(|l| l.contains("Error: "));
    let text_tmp = match error {
        Some(at) => xx[at..].iter().take(3).copied().collect::<Vec<_>>().join(" "),
        None => (*xx.last()?).to_owned(),
    };
    Some((text_tmp.split_once("Error: ").map_or(&*text_tmp, |(_, rst)| rst).chars().take(300).collect(), error.is_some()))
}

#[cfg(target_os = "linux")]
pub fn cliruns() -> bool {
    procs().any(|dr2| {

        let read = |file| std::fs::read(dr2.join(file)).unwrap_or_default();
        read("comm").trim_ascii() == b"steam"
            || read("cmdline").split(|b| *b == 0).next().and_then(|arg| arg.rsplit(|b|  *b == b'/').next()) == Some(b"steam")
    })
}

#[cfg(target_os = "linux")]
pub fn scr2() -> bool {
    procs().any(|dir1| {
        //hack
        let line = std::fs::read(dir1.join("cmdline")).unwrap_or_default();
        let mut w = line.split(|b| *b == 0).take(3).filter_map(|y| y.rsplit(|b| *b == b'/').next());
        w.any(|name| [&b"steam"[..], b"steam.sh", b"bin_steam.sh"].contains(&name))
    })
}

pub fn gave_up(gm3: &Game) -> Option<String> {
    #[cfg(target_os   = "linux")]
    if !cliruns() {
        return match lastwrds(gm3.steam.as_ref()) {
            Some((_, false)) | None if scr2() => None,
            Some((msg1, _)) => Some(msg1),
            None => Some(tr!("it closed without saying why").into()),
        };
    }
    let _ = gm3;
    None
}

