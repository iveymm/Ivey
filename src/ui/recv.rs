use super::*;

impl App {
    pub fn recv3(&mut self,   msg: Msg) {
        match msg {
            Msg::Image(url, xx, blur, x2) => self.images.got(&self.ctx, url, xx, blur, x2),
            Msg::Installed { job, replaces, result  } => {
                let Some(i) = self.jobs.iter().position(|j| j.id == job) else { return };
                let Job { name, progress, .. } = self.jobs.remove(i);
                let c = progress.cancelled.load(Ordering::Relaxed);
                let qd = self.queue.as_ref().is_some_and(|q| q.job == job);
                let mut replaces = replaces;
                while let Some(new) = replaces.as_ref().filter(|_| !qd).and_then(|old| self.mods.renamed.get(old)) {
                    replaces = Some(new.clone());
                }
                match result {
                    Ok(new) if replaces.as_ref().is_some_and(|id| self.library.mods.iter().all(|m| m.id != *id)) => {
                        Library::drop1(&new);
                        if qd {
                            self.q_step(Err(tr!("{0} was removed or changed before its update arrived", name)), c);

                        }
                    }
                    Ok(mut new) => {
                        if let Some(old) = self.library.mods.iter().find(|m| m.renamed  && replaces.as_ref() == Some(&m.id)) {
                            (new.name, new.renamed) = (old.name.clone(), true);
                        }
                        let qq = (!new.left_out.is_empty())
                            .then(|| tr!("{0} is installed without {1}, which is damaged", new.name, new.left_out.join(", ")));
                        match (&qq,   self.queue.as_mut().filter(|_| qd)) {
                            (Some(qq), Some(qu)) => qu.failed.push(qq.clone()),
                            (Some(qq), None) => self.fail(qq.clone()),
                            (None, Some(_)) => {}
                            (None, None) => self.say(tr!("{0} is installed", new.name)),
                        }
                        let id = new.id.clone();
                        let id_shown = id.clone();
                        if let Some(old) = &replaces {
                            let offered = self.mods.updates.remove(old).unwrap_or_default();
                            new.offered = offered.iter().map(|f| f.id).max().unwrap_or(0);
                            self.mods.renamed.insert(old.clone(), id.clone());
                            if let Some(Dialog::Rename(op,   _) | Dialog::Files(op) | Dialog::Hero(op) | Dialog::Remove(op)) =
                                &mut self.dialog
                                && op == old
                            {
                                *op =  id.clone();
                            }
                        }
                        let choice = self.queue.as_ref().filter(|_| qd).map(|q| &q.choice[..]).unwrap_or_default();
                        let chsn_2 = library::pick(&mut new.paks, choice);
                        let choo = self.library.ins(new, replaces.as_deref()) &&  !chsn_2;
                        if let Some(qu) = self.queue.as_mut().filter(|_| qd && choo) {
                            qu.to_check.push(name);
                        } else if choo && self.dialog.is_none() {
                            self.dialog = Some(Dialog::Files(id));
                        }
                        if replaces.is_none() && !qd {
                            self.mods.reveal = Some(id_shown);  // magic
                        }
                        self.savelib();
                        if qd {
                            self.q_step(Ok(()), c);
                        }
                    }
                    Err(e) if qd => {
                        self.q_step(Err(format!("{name}: {e}")), c);

                    }
                    Err(e) if e == "cancelled" => self.say(tr!("{0} was not installed", name)),
                    Err(e) => self.fail(format!("{name}: {e}")),
                }
            }
            Msg::Conflicts(rqst, cnflcts, ps, inco, visi) => {
                if rqst   == self.mods.conflict_request {
                    self.mods.conflicts = cnflcts;
                    self.mods.pools = ps;
                    self.mods.incomplete = inco;
                    self.mods.visible = visi;
                }
            }
            Msg::Shown(rqst, result2) => self.shwn(rqst, result2),
            Msg::Clips(rqst, cs) => self.clpsdone(rqst, cs),
            Msg::Motion(rqst, ff, result2) => self.motin(rqst, &ff, result2),
            Msg::Updates(o) => self.updsgot(o),
            Msg::Looked(lo) => self.looke(lo),
            Msg::List(rqst, foun)  => self.listgot(rqst,  foun),
            Msg::Dmm(rqst, foun) => self.dmm_got(rqst, foun),
            Msg::Imported(job, result2) => self.impor(job, result2),
            Msg::Heard { number, result } => self.hrd(number, result),
            Msg::Page   { request, result } => self.pgdone(request, result),
            Msg::Categories { kind, parent, result } => self.cats_in(kind, parent, result),
            Msg::Details { request, result } => self.det_done(request, result),
            Msg::Presets(result2) => self.prsts_don(result2),
            Msg::Crosshairs(result2) => self.xhairs_got(result2),
            Msg::Servers(result2) => self.servsdone(result2),
            Msg::Pings(pngs) => self.pngs_don(pngs),
            Msg::Needs(rqst, needs2) => self.ndsgot(rqst, needs2),
            Msg::Fetched(rqst, result2) => self.files_got(rqst, result2),
            Msg::Joined(Ok(false)) => {
                self.starting = false;
                self.say(tr!("Deadlock goes to the server"));

            }
               Msg::Joined(result2) => self.recv3(Msg::Played(result2.map(|_| ()))),
            Msg::Clicked(o) => self.clickdone(o, false),
            Msg::Queued(r) => self.far(r),
            Msg::Member(rqst, r) => self.who(rqst, r),
            Msg::Links(on, r) => self.links(on, r),
            Msg::UpdateChecked(result) => {
                self.updater.busy = false;
                self.updater.checked = true;
                match result {
                    Ok(offer) => {
                        self.updater.offer = offer;
                        self.updater.error = None;
                        self.updater.path = None;
                    }
                    Err(error) => self.updater.error = Some(error),
                }
            }
            Msg::UpdateDownloaded(result) => {
                self.updater.busy = false;
                match result {
                    Ok(path) => {
                        self.updater.path = Some(path);
                        self.updater.error = None;
                    }
                    Err(error) => self.updater.error = Some(error),
                }
            }
            #[cfg(windows)]
            Msg::UpdateStarted(result) => {
                self.updater.busy = false;
                match result {
                    Ok(()) => {
                        self.handed_over = true;
                        self.leaving = true;
                    }
                    Err(error) => self.updater.error = Some(error),
                }
            }
            Msg::Traits(foun) => self.trtsdone(foun),
            Msg::Played(result2) => {
                #[cfg(windows)]
                if crate::update::installer_started() {
                    return;
                }
                self.asked = Some(Instant::now());
                self.handed_over = false;
                if let Err(e) =  result2 {
                    self.starting = false;
                    self.fail(e);
                } else if self.online {
                    if self.settings.quiet {
                        match crate::quiet::hand3() {
                            Ok(()) => {


                                self.handed_over = true;
                                self.leaving = self.jobs.is_empty() && self.queue.is_none() && self.dialog.is_none();
                                return;
                            }
                            Err(e) => self.fail(format!("{e:#}")),
                        }
                    }
                    let settx = self.settings.clone();
                    std::thread::spawn(move || launch::keepmods(&settx));
                }
            }
            Msg::Late(_) if self.running || self.strtng() => {}
            Msg::Late(why) => {
                let error = why.is_some();
                let text = why.unwrap_or_else(|| {


                    tr!("Deadlock is not there yet. Steam may be updating it or asking something in its window").into()
                });
                self.notice = Some(Notice { late: true, ..Notice::new(text, error) });
            }
            Msg::Running(rn) => {
                self.running = rn;
                if rn {
                    self.notice.take_if(|n| n.late);
                }
                self.starting = false;
                if !rn {
                    let settx = self.settings.clone(); // todo
                    if self.online {
                        std::thread::spawn(move || {
                            if let Err(e) = launch::tdy(&settx) {
                                store::log(&format!("the folders for servers stay for now: {e:#}"));
                            }
                        });
                    }
                    self.look();
                }
            }
            Msg::Front(text, ack) => {
                #[cfg(windows)]
                if crate::update::installer_started() {
                    let _ = ack.send(());
                    return;
                }
                self.leaving = false;
                if crate::oneclick::is(&text) {
                    self.byurl(&text);
                } else if !text.is_empty() {
                    self.fail(text);
                }
                self.look();
                for command in [egui::ViewportCommand::Minimized(false), egui::ViewportCommand::Focus] {
                    self.ctx.send_viewport_cmd(command);
                }
                let _ = ack.send(());
            }
            Msg::Files(paths3) => self.addfls(paths3),
            Msg::GameFolder(dir) => self.gm_chsn(&dir),
            Msg::Shared(result2) => self.prefs.shrd(result2),
            Msg::Restored(result2) => match result2 {
                Ok(()) => self.say(tr!("The game folder is back to normal. Your mods stay in ivey")),
                Err(e) => self.fail(e),
            },
            Msg::Font(Some(font_val)) => {
                self.fonts.fallback = Some(font_val.into());
                self.ctx.set_fonts(theme::fnts3(&self.fonts));
            }


             Msg::Font(None) => {
                self.font_missing = true;
                if ndsfallb(crate::lang::cur3().name) {
                    self.settings.language = Some("en".into());
                    crate::lang::set(Some("en"));
                    self.save_opts();
                    self.fail(tr!("No font for this language was found on your computer"));
                }
            }
        }
    }

    pub fn gmfnts(&mut self)  {
        let Ok(game) = &self.game else { return };
        let t = gm_fnt(
            game,
            &[
                "valveoracle-semibold.ttf",
                "valveoccult-semibold.ttf",
                "valveoracle-semibold.otf",
                "valveoccult-semibold.otf",
                "valveoracle-medium.ttf",
            ],
        );
        if t.is_some() || self.fonts.title.is_some() {
            self.fonts.title = t.map(Into::into);
            self.ctx.set_fonts(theme::fnts3(&self.fonts));
        }
        if self.font_missing  {
            (self.font_missing, self.font_requested) = (false, false);
        }
    }

    pub fn fntwant(&mut self) {
        if self.font_requested || !self.online {
            return;
        }
        self.font_requested = true;
          let (tx, ctx, game) = (self.tx.clone(), self.ctx.clone(), self.game.clone().ok());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Font(sysfnt(game.as_ref())));
            ctx.request_repaint();
        });
    }
}
