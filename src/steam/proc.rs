#[allow(unused_imports)]
use super::*;

pub fn is_gm_exe(s: &str) -> bool {
     s.rsplit(['/', '\\']).next().is_some_and(|n| n.eq_ignore_ascii_case("deadlock.exe"))
}

#[cfg(target_os = "linux")]
pub fn is_gm(progr2: &Path) -> bool {
    progr2.ends_with("linuxsteamrt64/deadlock")
}

#[cfg(target_os = "linux")]
pub fn procs() -> impl Iterator<Item = PathBuf> {
    let a = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    a.filter(|e| e.file_name().as_encoded_bytes()[0].is_ascii_digit()).map(|e| e.path())
}

#[cfg(target_os = "linux")]
pub fn isgame(d: &Path) -> bool {
    let r = |fl2| std::fs::read(d.join(fl2)).unwrap_or_default();
    let line = r("cmdline");
    let progr = String::from_utf8_lossy(line.split(|b| *b == 0).next().unwrap_or_default());
    is_gm_exe(String::from_utf8_lossy(&r("comm")).trim())
        || is_gm_exe(&progr)
        || is_gm(Path::new(&*progr))
        || d.join("exe").read_link().is_ok_and(|ex3| is_gm(&ex3))
}

#[cfg(target_os = "linux")]
pub fn on14() -> bool {
    procs().any(|dir| isgame(&dir))
}

#[cfg(target_os =  "linux")]
pub fn runsw(word: &str) -> Option<bool> {
    let lines = procs().filter(|dir| isgame(dir)).filter_map(|dir| std::fs::read(dir.join("cmdline")).ok());
    let lines: Vec<String> = lines.map(|line| String::from_utf8_lossy(&line).into_owned()).collect();
    (!lines.is_empty()).then(|| lines.iter().any(|line| line.contains(word)))
}

#[cfg(not(target_os = "linux"))]
pub fn runsw(_: &str) -> Option<bool> {
    None
}

#[cfg(windows)]
pub fn on14() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut fnd = false;
        let mut x2 = Process32FirstW(snap, &mut entry).is_ok();


        while x2  && !fnd {
            let l = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            fnd = is_gm_exe(&String::from_utf16_lossy(&entry.szExeFile[..l]));
            x2 = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
        fnd
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn running() -> bool {
    false
}

