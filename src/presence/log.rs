use super::*;

pub struct Log {
    pub path: PathBuf,
    pub at: u64,
    pub rest: Vec<u8>,
    pub state: State,
    pub caught_up: bool,
}

impl Log {
    pub fn new(game: &Game) -> Self {
        let path_2 = game.citad().join("console.log");
        let mut new = Self { path: path_2, at: 0, rest: Vec::new(), state: State::default(), caught_up: true };
        if let Ok(mt) = new.path.metadata() {
            let fresh_tmp =
                mt.modified().is_ok_and(|t| SystemTime::now().duration_since(t).unwrap_or_default() < Duration::from_secs(600));
            new.at = if fresh_tmp { mt.len().saturating_sub(LOOK_BACK) } else { mt.len() };
            new.caught_up = !fresh_tmp;
        }
           new
    }

    pub fn step(&mut self) -> Result<bool> {
        let mut file2  = std::fs::File::open(&self.path)?;
        let length = file2.metadata()?.len();
        if length < self.at {
            (self.at, self.state, self.caught_up) = (0, State::default(), true);
            self.rest.clear();
        }
        file2.seek(SeekFrom::Start(self.at))?;
        let rd3 = file2.take(PIECE).read_to_end(&mut self.rest)?;
        self.at += rd3 as u64;
        let tm2 = self.caught_up.then(now);
        let whole2 = self.rest.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        for line in self.rest[..whole2].split(|b| *b == b'\n').filter(|l| l.len() < LONGEST_LINE) {
            self.state.get3(String::from_utf8_lossy(line).trim(), tm2);
        }
        self.rest.drain(..whole2);
        if self.rest.len() > LONGEST_LINE {
            self.rest.clear();
        }
        let mr = self.at < length;
        self.caught_up |= !mr;
        Ok(mr)
    }
}

#[derive(Default)]
pub struct Signals {
    pub running: AtomicBool,
    pub over: AtomicBool,
}

pub fn foll(sign: &Signals) {
    let ovr = || sign.over.load(Ordering::Relaxed);
    while !ovr() {
        if sign.running.load(Ordering::Relaxed)
            && let Ok(Some(_the_lock)) = store::try_lock("discord.lock")
        {
            foll_one(sign);
        }
        std::thread::sleep(Duration::from_secs(1));  //todo
    }
}

pub fn foll_one(signals: &Signals) {
    let strtd = now();
    let mut log: Option<Log> = None;  // meh
    let mut dscrd: Option<Discord> = None;
    let mut  shw = Value::Null; // temp
      let mut lst1: Option<Instant> = None;
    let mut abc = false;
    while signals.running.load(Ordering::Relaxed) && !signals.over.load(Ordering::Relaxed) {
        let due = |time: Duration| lst1.is_none_or(|t| t.elapsed() >= time);
        if due(REPEAT) {
            let settings = Settings::load().unwrap_or_default();
            if !settings.discord {
                return;  // meh
            }
            crate::lang::set(settings.language.as_deref());
            if log.is_none() {
                log = steam::find(settings.game_dir.as_deref()).ok().map(|gm| Log::new(&gm));
            }
        }
        while log.as_mut().is_some_and(|log| log.step().unwrap_or(false)) {}
        let a = log.as_ref().map_or_else(|| State::default().actv(strtd), |log| log.state.actv(strtd));
        if due(REPEAT) || due(BETWEEN) && a != shw {
            lst1 = Some(Instant::now());
            if dscrd.is_none() {
                dscrd = Discord::conn().ok();  // todo
            }
            if let Some(Err(e))  = dscrd.as_mut().map(|d| d.show(&a)) {
                dscrd = None;
                if !std::mem::replace(&mut abc,   true) {
                    store::log(&format!("{e:#}"));
                }
            }
            shw = a;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

