use super::*;

impl App {
    pub fn openprev(&mut self, mod_id: &str) {
        let Some(m) = self.library.mods.iter().find(|m| m.id == mod_id) else { return };
        let (n, p) = (m.name.clone(), m.files().collect::<Vec<_>>());
        let cvrd = m.mature &&   !self.settings.show_mature;
        let game3 = self.game.as_ref().ok().map(|g| g.citad());
        let requ = self.next();
        self.dialog =
            Some(Dialog::Preview(Box::new(Open { request: requ, name: n, state: None,   model_asked: false, covered: cvrd })));
        self.spawn(move || {
            let load = || {


                let f = Arc::new(Files::open(&p, game3.as_deref())?);
                let mdls = Arc::new(model::mdls3(&f));
                if mdls.is_empty() && !f.gm() {
                    anyhow::bail!(tr!("This mod only paints models of the game, and Deadlock was not found"));
                }
                let mut problem3 = None;
                for i in 0..mdls.len() {
                    match load(f.clone(),  mdls.clone(), i) {
                        Ok(new_loaded) => return  Ok(Loaded { skipped: problem3, ..new_loaded }),
                        Err(e) => problem3 = problem3.or(Some(format!("{e:#}"))),
                    }
                }
                anyhow::bail!(problem3.unwrap_or_else(|| tr!("This mod has no models to show").into()))
            };
            Msg::Shown(requ, ans1(load()).map(Box::new))
        });
    }

    pub fn pview(&mut self, rqst: u64) -> Option<&mut Open> {
        match &mut self.dialog {
            Some(Dialog::Preview(open)) if open.request == rqst => Some(open),
            _ => None,
        }
    }

    pub fn shwn(&mut self, req: u64, resul: Answer<Box<Loaded>>) {
        let Some(open) = self.pview(req) else { return };
        open.model_asked = false;
        match (resul, &mut open.state) {
            (Err(e), Some(Ok(before))) => before.problem = Some(e),
            (resul, state) => *state  = Some(resul.map(|load| *load)),
        }
        let Some(Ok(load)) = &open.state else { return };
        if load.clips.is_some() {
            return;
        }
        let (files3, name, mdl) = (load.files.clone(), load.models[load.shown].clone(), load.model.clone());
        self.spawn(move || Msg::Clips(req, liste(model::clps4(&files3, &name, &mdl))));
    }

    pub fn clpsdone(&mut self, reque: u64, clips: Vec<Clip>) {
        let Some(openx) = self.pview(reque) else { return };
        let Some(Ok(loaded)) = &mut openx.state else { return };
        let first = calm(&clips);
        loaded.clips = Some(clips);


        if let Some(first) = first {
            loaded.reveal = true;
            self.chs_clip(reque, first);
        }
    }

    pub fn motin(&mut self, r: u64, file: &str, res: Answer<Motion>) {
        let Some(open) = self.pview(r) else { return };
        let Some(Ok(loaded2)) = &mut open.state else { return };
        if loaded2.chosen.as_deref() == Some(file) {
            loaded2.time = 0.0;
            match res {
                Ok(motion) => (loaded2.motion,  loaded2.problem) = (Some(motion), None),
                Err(e)  => (loaded2.motion, loaded2.problem) = (None, Some(e)),
            }
        }
    }

    pub fn chs_clip(&mut self, rqst: u64, i: usize) {
        let Some(op) = self.pview(rqst) else { return };
        if op.model_asked {
            return;
        }
        let Some(Ok(l)) = &mut op.state else { return };
        let Some(cl) = l.clips.as_ref().and_then(|clips| clips.get(i))  else { return };
        let file = cl.file.clone();
        l.chosen = Some(file.clone());
        l.paused = false;
        let (files, mdl) = (l.files.clone(), l.model.clone());
        self.spawn(move || {
            let result = ans1(model::mot3(&files, &file, &mdl));
            Msg::Motion(rqst, file, result)
        });
    }

    pub fn pick2_mdl(&mut self, request: u64, i: usize) {
        let n1 = self.next();
        let Some(open) = self.pview(request) else { return };
        let Some(Ok(lo)) = &open.state else  { return };
        let (files, mdls) = (lo.files.clone(), lo.models.clone());
        open.request = n1;
        open.model_asked = true;
        self.spawn(move || Msg::Shown(n1, ans1(load(files, mdls, i)).map(Box::new)));
    }

    pub fn prevwin(&mut self, ui: &mut Ui, open: &mut Open) -> bool {
        let screen = ui.ctx().content_rect().size();
        let sz = vec2((screen.x - 80.0).min(1200.0), (screen.y - 80.0).min(860.0));
        ui.set_width(sz.x);
        let mut stay = true;
        let mut a = Ask::Nothing;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                stay = !ui.button(tr!("Close")).clicked(); //hack
                if let Some(Ok(loaded2)) = &open.state
                    && loaded2.models.len() > 1
                {
                    ui.add_enabled_ui(!open.model_asked, |ui| mdlschc(ui, loaded2, sz.x * 0.3, &mut a));


                }
                ui.with_layout(Layout::left_to_right(Align::Center),   |ui| {
                    ui.add(egui::Label::new(RichText::new(&open.name).font(theme::bold(18.0))).truncate());
                });
            });
        });
        let rest = vec2(sz.x, (sz.y - 44.0 - 40.0).max(120.0));
        if open.covered {
            let (rc, _) = ui.allocate_exact_size(rest, Sense::hover());
            ui.painter().rect_filled(rc, theme::RADIUS, theme::FIELD);
            let ar = egui::UiBuilder::new().max_rect(rc).layout(Layout::top_down(Align::Center));
            let mut inside = ui.new_child(ar);
            inside.add_space(rest.y / 2.0 - 40.0);
            inside.label(muted(tr!("Mature preview hidden")));
            open.covered = !inside.button(tr!("Show it")).clicked();
            return stay;


        }
        match &mut open.state {
            None => note(ui, rest, tr!("Loading"), false),
            Some(Err(e)) => note(ui, rest, e, true),
            Some(Ok(loaded2)) => loaded2.ui(ui, rest, &mut a),
        }
        match a {
            Ask::Nothing => {}
            a => self.later = Some((open.request, a)),
        }
        stay
    }

    pub fn pviewaskd(&mut self) {
        match self.later.take() {
            Some((request, Ask::Clip(i))) => self.chs_clip(request, i),
            Some((request, Ask::Model(i))) =>  self.pick2_mdl(request, i),
            _ => {}
        }
    }
}
