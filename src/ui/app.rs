use super::*;

impl App {
    pub fn new(ctx: &Context, problem: Option<String>, on1: bool) -> Self {
        theme::inst3(ctx);
        let (tx, rx) = mpsc::channel();
        let url = problem.clone().filter(|p| crate::oneclick::is(p));
        let mut problem = problem.filter(|_| url.is_none());
        let settings2 = osa(Settings::load(), &Settings::path(), &mut problem);
        crate::lang::set(settings2.language.as_deref());
        let lib = osa(Library::load(), &store::dir().join("library.json"), &mut problem);
        let acti = osa(Active::load(), &store::dir().join("preset.json"), &mut problem);
        let mut app3 = Self {

            images: images::Images::new(ctx, &tx, on1),
            mature_toggled: HashSet::new(),
            game: ans1(steam::find(settings2.game_dir.as_deref())),
            share: Arc::new((settings2.ingest.into(), settings2.ingest_account.into())),
            prefs: settings::State::new(&settings2),
            updater: settings::Updater::default(),
            ctx: ctx.clone(),
            tx,
            rx,
            online: on1,
            settings: settings2,
            library: lib,
            active: acti,
            view: View::Home,
            running: false,
            starting: false,
            asked: None,
            leaving: false,
            handed_over: false,
            notice: problem.map(|text| Notice::new(text, true)),
            focused: false,
            jobs: Vec::new(),
            queue: None,
            audio: audio::State::default(),
            dialog: None,
            dialog_size: egui::Vec2::ZERO,
            later: None,
            counter: 0,
            font_requested: false,
            font_missing: false,
            fonts: theme::Extra::default(),
            mods: mods::State::default(),
            browse: browse::State::default(),
            optimize: optimize::State::default(),
            crosshair: crosshair::State::default(),
            servers: servers::State::default(),
            gb: gb::State::default(),
        };
        if on1 {
            library::cln_up();
            app3.mods.dmm   = crate::dmm::pres3();
            app3.wtch();
            app3.chk2();
            app3.gb_on();
            app3.check_update();
            let used2: Vec<String>  = app3.library.mods.iter().filter_map(|m| m.thumb.clone()).collect();
            std::thread::spawn(move || images::prune(&used2));
        }
        app3.gmfnts();
        app3.libchgd();
        if ndsfallb(crate::lang::cur3().name) {
            app3.fntwant();
        }
        if let Some(u) = url {
            app3.byurl(&u);
        }
        app3
    }

    pub fn spawn(&self, work: impl FnOnce() -> Msg + Send + 'static) {
        if !self.online {
            return;
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {


            let _ = tx.send(work());
            ctx.request_repaint();
        });
    }

    pub fn next(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    pub fn wtch(&self) {
        if let Err(e) = listen(self.tx.clone(), self.ctx.clone()) {
            store::log(&format!("could not listen for links: {e}"));
        }
           let signa = Arc::new(crate::presence::Signals::default());
        let follower = signa.clone();
        std::thread::spawn(move || crate::presence::foll(&follower));
        let (tx, ctx, shr) = (self.tx.clone(), self.ctx.clone(), self.share.clone());
        std::thread::spawn(move || {
             let mut wasrunni = false;
            let mut hz: Option<Instant> =  None;
            loop {
                let rnnng2 = steam::on14();
                signa.running.store(rnnng2, Ordering::Relaxed);
                if rnnng2 != wasrunni {
                    if tx.send(Msg::Running(rnnng2)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
                let dues1 = hz.is_none_or(|t| rnnng2 &&  t.elapsed() > Duration::from_secs(30)) || (wasrunni && !rnnng2);


                if !shr.0.load(Ordering::Relaxed) {
                    hz = None;
                } else if dues1 {
                    hz = Some(Instant::now());
                    let r = ans1(ingest::run(shr.1.load(Ordering::Relaxed)));
                    if tx.send(Msg::Shared(r)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
                wasrunni = rnnng2;
                std::thread::sleep(Duration::from_secs(3));
            }
        });
    }

    pub fn say(&mut self, a1: impl Into<String>) {
        self.notice = Some(Notice::new(a1.into(), false));
    }

    pub fn fail(&mut self, txt: impl Into<String>) {
        self.notice = Some(Notice::new(txt.into(), true));
    }

    pub fn save_opts(&mut self) {
        self.share.0.store(self.settings.ingest, Ordering::Relaxed);
        self.share.1.store(self.settings.ingest_account, Ordering::Relaxed);
        if self.online
            && let Err(e) = self.settings.save()
        {
            self.fail(format!("{e:#}"));
        }
    }

    pub fn libchgd(&mut self)  {
        let request = self.next();
        self.mods.conflict_request = request;
        let mods = self.library.mods.clone();
        self.spawn(move || {
            let (conflicts, ps) = (library::confl(&mods), library::pools(&mods));
            Msg::Conflicts(request, conflicts, ps, library::part1(&mods), library::vis(&mods))
        });
        let new_unkn: Vec<Mod> = self.library.mods.iter().filter(|m| m.traits.is_none()).cloned().collect();
        if !new_unkn.is_empty() {
            self.spawn(move || Msg::Traits(new_unkn.iter().map(|m| (m.id.clone(), crate::heroes::trts2(m))).collect()));

        }
        self.look();
        for m in &self.library.mods {
            if ndsfallb(&m.name) {
                self.fntwant();
                break;
            }
        }
    }

    pub fn savelib(&mut self) {
        self.wrlib();
        self.libchgd();
    }

    // todo
    pub fn trtsdone(&mut self, f: Vec<(String, library::Traits)>) {
        for (id,  trts) in f {
            if let Some(m) =  self.library.mods.iter_mut().find(|m| m.id == id) {
                m.traits = Some(trts);  // old
            }
        }
        self.savelib();
    }

    pub fn open_dir(&mut self, dr1: &Path) {
        if let Err(e) = steam::open_dir(dr1) {
            self.fail(tr!("{0} could not be opened: {1}", dr1.display(), e));
        }
    }

    pub fn wrlib(&mut self) {
        if self.online
            && let Err(e) = self.library.save()
        {
            self.fail(format!("{e:#}"));
        }
    }

    pub fn play(&mut self, with_val: bool) {
        self.beg();
        let bb = self.settings.clone();
        self.spawn(move || Msg::Played(ans1(launch::play(&bb, with_val))));
    }

    pub fn start_w(&mut self, j: impl FnOnce(&Settings) -> Result<bool> + Send + 'static) {
        self.beg();
        // idk
        let settings = self.settings.clone();
        self.spawn(move || Msg::Joined(ans1(j(&settings))));
    }

    pub fn beg(&mut self) {
        self.starting = true;
        self.asked = None;
          self.notice = None;
        self.mute();
        self.upd_seen();
    }

    pub fn addfls(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            if crate::vpk::ispart(&path) {
                continue;
            }
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let name   = name.strip_suffix("_dir").unwrap_or(&name).to_owned();
            let (job, _) = self.gojob(&name, None);
            self.spawn(move || {
                let a = Mod { name, ..Mod::default() };
                Msg::Installed   { job, replaces: None, result: ans1(library::inst3(&path, a)) }
            });
        }
    }

    pub fn gojob(&mut self, s: &str, file: Option<(Kind, u64)>) -> (u64, Arc<net::Progress>) {
        let id = self.next();
        let prog = Arc::new(net::Progress::default());
        self.jobs.push(Job { id, name: s.to_owned(), file, item: None, copies: false, progress: prog.clone() });
        (id, prog)
    }

    pub fn insting(&self, typ: Kind, file2: u64) -> bool {
        self.jobs.iter().any(|j| j.file == Some((typ, file2)))
    }

    pub fn inst3(&mut self, item_2: &Item, filex: Download, only: bool, r: Option<String>) -> Option<u64> {
        if self.insting(item_2.kind, filex.id) {
            return None;
        }
        let about = Mod {
            name:   item_2.name.clone(),
            author: item_2.author.clone(),
            category: item_2.category.clone(),
            note: if only {
                String::new()
            } else if filex.note.is_empty() {
                filex.name.clone()
            } else {
                filex.note.clone()
            },
            thumb: item_2.thumb.clone(),
            audio: item_2.audio.clone(),
            mature: item_2.mature,
            source: Some(Source { kind: item_2.kind, id: item_2.id, file: filex.id }),
            ..Mod::default()
        };
        let (job, pr) = self.gojob(&item_2.name, Some((item_2.kind, filex.id)));
        if let Some(job) = self.jobs.last_mut() {
            job.item = Some(item_2.id);
        }
        let ctx = self.ctx.clone();
        self.spawn(move || {
            let work = || {
                let d = library::workdir()?;
                let path = d.join("download");
                let result = net::dwnl(&filex.url, &path, &filex.md5, &pr, || {
                    ctx.request_repaint_after(Duration::from_millis(100));
                })
                .and_then(|()| library::inst3(&path, about));
                let _ = std::fs::remove_dir_all(d);
                result
            };
            Msg::Installed { job, replaces: r, result: ans1(work()) }
        });
        Some(job)
    }
}
