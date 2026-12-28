use super::*;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Join {
    pub address: String,
    pub password: String,
    pub log: u64,
}

pub fn ispass(text: &str) -> bool {
    text.len() <= 128 && text.bytes().all(|b| b.is_ascii_graphic() && !b"\"';+\\".contains(&b))
}

impl Join {
    pub fn args(&self) -> Vec<String> {
        let  mut ret = Vec::new();
        if !self.password.is_empty() {
            ret.extend(["+password".into(), self.password.clone()]);
        }
        ret.extend(["+connect".into(), self.address.clone()]);
        ret
    }

     pub fn url(&self) -> String {
        let mut url = format!("steam://connect/{}", self.address);
        if !self.password.is_empty() {
            url.push('/');
            for b in self.password.bytes() {
                if b.is_ascii_alphanumeric() { url.push(b.into()) } else { url += &format!("%{b:02X}") }
            }
        }
        url
    }
}

#[derive(Debug, PartialEq)]
pub enum Sign {
    There,
    Ready,
}

pub fn sign(text: &str, a: &str) -> Option<Sign> {
    let at = |ln: &str| ln.match_indices(a).any(|(i, _)| !ln[i + a.len()..].starts_with(|c: char| c.is_ascii_digit()));
    let thr2 = ["Connected to '", "Opened Steam Net Connection", "Sending connect to"];
    let ready = ["Host activate:", "Hideout Lobby Connection State", "CLoopModeLevelLoad::MaybeSwitchToGameLoop"];
    if text.lines().any(|ln| thr2.iter().any(|t| ln.contains(t)) && at(ln)) {
        return Some(Sign::There);
    }
    ready.iter().any(|t| text.contains(t)).then_some(Sign::Ready)
}

pub fn see_thro(g: &Game,  the_join: &Join, wnt: impl Fn() -> bool) {
    use std::io::{Seek, SeekFrom};
    let path = g.citad().join("console.log");
    let (mut at, mut ready) = (the_join.log, None::<Instant>);
    let (mut asked, mut last) = (0, None::<Instant>);
    let mut text = Vec::new();
    let begun = Instant::now();
    while begun.elapsed() < Duration::from_secs(240) && wnt() && steam::on14() {
        if let Ok(mut ff) = File::open(&path) {
            let length = ff.metadata().map_or(0, |m| m.len());
            if length < at {
                at = 0;
                text.clear();
            }
            if ff.seek(SeekFrom::Start(at)).is_ok() {
                at += ff.take(4 << 20).read_to_end(&mut text).unwrap_or(0) as u64;
            }
            let whl = text.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
            match sign(&String::from_utf8_lossy(&text[..whl]), &the_join.address) {
                Some(Sign::There)  => return,
                Some(Sign::Ready) => _ = ready.get_or_insert_with(Instant::now),
                None => {}
            }
            text.drain(..whl);
        }
        let d = last.is_none_or(|t| t.elapsed() > Duration::from_secs(20));
        if d && ready.is_some_and(|t| t.elapsed() > Duration::from_secs(4)) {
            if asked == 3 {
                store::log("the game did not go to the server");
                return;
            }
            asked += 1;
            last = Some(Instant::now());
            if let Err(e) = steam::open(g, &the_join.url()) {
                store::log(&format!("Steam could not be asked to go to the server: {e:#}"));
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
