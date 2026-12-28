use super::*;

impl App {
    pub fn servdlg(&mut self, ui: &mut Ui, going: &mut Going) -> bool {
        ui.set_width((ui.ctx().content_rect().width() - 100.0).min(460.0));
        let s = &going.server;
        ui.add(egui::Label::new(RichText::new(&s.name).font(theme::bold(18.0))).wrap());
        if !s.map.is_empty() {
            ui.add(egui::Label::new(muted(about(s, None))).wrap());
        }
        ui.add_space(4.0);


        let wrong = |ui: &mut Ui, text: &str| _ = ui.add(egui::Label::new(RichText::new(text).color(theme::ERROR)).wrap());
        let busy = going.getting.is_some() || going.needs.is_none();
        let mut zz: Option<(&str, Step)> = None;
        let mut scnd: Option<(&str, Step)> = None;


        match &going.needs {
            None => _ = ui.label(muted(tr!("Asking the server what it needs"))),
            Some(Err(e)) => {
                wrong(ui, e);
                zz = Some((tr!("Try again"),   Step::Ask));
            }
            Some(Ok(cur_needs)) if !cur_needs.files.is_empty() => {
                let names: Vec<&str> = cur_needs.files.iter().map(|f| f.name.as_str()).collect();
                let names = names.join(", ");
                let j = tr!("Join without them");
                match (cur_needs.host(), cur_needs.size()) {
                    (None, _) => {

                        let text =
                            tr!("This server uses files that you don't have, and doesn't say where to get them: {0}", names);
                        ui.add(egui::Label::new(text).wrap());
                        zz = Some((j, if going.failed.is_some() { Step::Go } else { Step::Get { any: false } }));
                    }
                    (Some(host), sz_2) => {
                        let text = match sz_2 {
                            Some(sz_2) => {
                                tr!(
                                    "This server uses files of its own, {0} in all. They come from {1}, and nobody has checked them.",
                                    mb(sz_2),
                                    host
                                )
                            }
                            None => {
                                tr!("This server uses files of its own. They come from {0}, and nobody has checked them.", host)
                            }
                        };
                        ui.add(egui::Label::new(text).wrap());
                        ui.add(egui::Label::new(muted(names)).wrap());
                        zz = Some((tr!("Download and join"), Step::Get { any: false }));
                    }
                }
                if going.failed.is_some() && cur_needs.host().is_some() {


                    scnd = Some((j, Step::Go));
                }
            }
            Some(Ok(_))  => {
                zz = Some((tr!("Join"), Step::Get { any: false }));
                if going.failed.is_some() {
                    scnd = Some((tr!("Join anyway"), Step::Go));
                }
            }
        }
        if let Some(Ok(cur_needs)) = &going.needs
            && !cur_needs.other_maps.is_empty()
        {
            let names = cur_needs.other_maps.join(", ");
            let text = tr!(
                "Your version of the map {0} is not the one that the server has. ivey leaves it alone, as it didn't put it there. The server may not let you in.",
                names
            );
            ui.add(egui::Label::new(text).wrap());
        }
        if let Some(e) = &going.failed {
            wrong(ui, e);
        }
        if !going.others.is_empty() {
            let names = going.others.join(", ");
            wrong(
                ui,
                &tr!(
                    "The download has another version than the server: {0}. Only who runs the server can change that. If you join, something may be missing or look broken.",
                    names
                ),
            );
            zz = Some((tr!("Join anyway"),  Step::Get { any: true }));
        }
        let soun = servers::ispass(&going.password);
        let mut ente_val = false;
        if going.server.locked && matches!(going.needs, Some(Ok(_))) {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                 let label3 = ui.label(tr!("Password"));
                let fld = egui::TextEdit::singleline(&mut going.password).password(true).desired_width(220.0);
                let fld = ui.add_enabled(!busy, fld).labelled_by(label3.id);
                ente_val = fld.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            });
            if !soun {
                wrong(
                    ui,
                    tr!(
                        "The game can't take this password: no spaces, quotes, semicolons, plus signs, backslashes or letters outside English"
                    ),
                );
            }
        }
        if let Some(p) = &going.getting {
            let (done2, total) = (p.done.load(Ordering::Relaxed), p.total.load(Ordering::Relaxed));
            let text = match (done2 * 100).checked_div(total) {
                 Some(prcnt) => tr!("{0}% of {1}", prcnt.min(100), mb(total)),
                None if done2 > 0 => mb(done2),
                None => tr!("Getting ready").to_owned(),
            };
            ui.label(text);
        }
           ui.add_space(8.0);

        let the_ready = !busy && soun && (!going.server.locked || !going.password.is_empty());
        let mut stay = true;
        let mut stp = None;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for (n, (label3, what)) in [zz, scnd].into_iter().flatten().enumerate() {
                let the_ready  = the_ready || (!busy && matches!(what, Step::Ask));
                let button = |ui: &mut Ui| if n == 0 { ui.add(prim(label3)) } else { ui.button(label3) };
                if ui.add_enabled_ui(the_ready, button).inner.clicked() || (ente_val && the_ready && n == 0) {
                    stp   = Some(what);
                }
            }
            stay = !ui.button(tr!("Cancel")).clicked();
        });
        match stp {
            Some(Step::Ask) => {
                going.needs = None;
                self.asksrv(going);


            }
            Some(Step::Get { any }) => self.get1(going, any),
            Some(Step::Go) => {
                 self.join(going);
                stay = false;
            }
            None => {}
        }
        stay
    }
}
