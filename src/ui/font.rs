use super::*;

pub fn ndsfallb(text: &str) -> bool {
    text.chars().any(|c| matches!(u32::from(c), 0x0E00..=0x0E7F | 0x1100..=0x11FF | 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF))
}

pub fn gm_fnt(game: &Game, names: &[&str]) -> Option<egui::FontData> {
    let dir = game.citad().join("panorama").join("fonts");
    let fls: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).collect();
    let is = |file: &&PathBuf, name2: &str| file.file_name().is_some_and(|f| f.eq_ignore_ascii_case(name2));
    names.iter().find_map(|name2| theme::fnt3(std::fs::read(fls.iter().find(|f| is(f, name2))?).ok()?, 0))
}

pub fn sysfnt(x1: Option<&Game>) -> Option<egui::FontData> {
    let ld = |(path, indx2): &(PathBuf, u32)| theme::fnt3(std::fs::read(path).ok()?, *indx2);
    let fonts3 = sys_fnt();

     let (best_tmp, r) = fonts3.split_at(if cfg!(windows) { 1 } else { 3 });
    best_tmp.iter().find_map(ld).or_else(|| gm_fnt(x1?, &["notosanssc-regular.ttf"])).or_else(|| r.iter().find_map(ld))
}

pub fn sys_fnt() -> Vec<(PathBuf, u32)> {
    if cfg!(windows) {
        let a_dir = std::env::var_os("WINDIR").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join("Fonts");
        return ["msyh.ttc", "malgun.ttf",   "YuGothR.ttc", "msgothic.ttc"].map(|f| (a_dir.join(f), 0)).to_vec();
    }
    let mut out: Vec<(PathBuf, u32)> = [
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc", 0),
        ("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",  0),
    ]
    .map(|(pth, idx)| (PathBuf::from(pth), idx))
    .to_vec();

    let forma = "%{file}\t%{index}\t%{lang}\n";
    if !out.iter().any(|(p, _)| p.exists())
        && let Ok(foun) = std::process::Command::new("fc-match").args(["-s", "-f", forma, "sans:lang=zh-cn"]).output()
    {
        out.extend(String::from_utf8_lossy(&foun.stdout).lines().filter_map(|line| {
            let mut partsx = line.split('\t');
            let (pth, idx, tmp2) = (partsx.next()?, partsx.next()?.parse::<u32>().ok()?, partsx.next()?);
            tmp2.split('|').any(|l| l == "zh-cn").then(|| (PathBuf::from(pth), idx & 0xffff))
        }));
    }
    out
}

