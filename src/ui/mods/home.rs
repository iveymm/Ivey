use super::*;

impl App {
    pub fn home_pg(&mut self,   ui: &mut Ui) {
        self.mods.menu_open = egui::Popup::is_any_open(ui.ctx());
        let lo = ui.ctx().content_rect().height() < 520.0;
        col1(ui, |ui| {
            let hght1 = if lo { 52.0 } else { 76.0 };
            let wdth2 = ui.available_width();
            // ugly
            self.play2(ui, vec2(wdth2, hght1), if lo { 22.0 } else { 30.0 });
            if let Err(e) = self.game.clone() {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
                self.gamebtns(ui);
            } else {
                ui.horizontal(|ui| {
                    let tmp = self.active.preset.as_ref().map_or(tr!("Off"), |p| &p.name);
                    if ui.add(quiet(&tr!("Optimization: {0}", tmp))).clicked() {
                        self.view = View::Optimize;
                        self.opt_opnd();
                    }
                    ui.add_space(8.0);
                    if ui.add(quiet(tr!("Crosshair"))).clicked() {
                        self.open_cross();
                    }
                    ui.add_space(8.0);
                    if ui.add(quiet(tr!("Servers"))).clicked() {
                          self.open_srv();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add_enabled(self.canplay(), quiet(tr!("Play without mods"))).clicked() {
                            self.play(false);
                        }
                    });
                });
            }
            ui.add_space(if lo { 0.0 } else { 12.0 });
            if self.library.mods.is_empty() {
                ui.heading(tr!("No mods yet"));
                ui.label(
                    RichText::new(tr!("Find skins, sounds and HUDs on GameBanana, or drop a file here.")).color(theme::MUTED),
                );
                ui.add_space(4.0);
                self.find2(ui);
                self.findoffr(ui);
                if self.mods.dmm && self.cansw() {
                    ui.add_space(4.0);
                    if ui.button(tr!("Import from Deadlock Mod Manager")).clicked() {
                        self.open_dmm();
                    }
                }
            } else {
                if !lo  {
                    self.hlth(ui);
                    ui.add_space(4.0);
                }
                self.find2(ui);
                if !lo {
                    self.findoffr(ui);
                }


                self.list1(ui);
            }
        });
        if self.library.mods.is_empty() {
            return;
        }
        ui.add_space(4.0);

        let q = self.mods.filter.trim().to_lowercase();
        let shown: Vec<usize> = (0..self.library.mods.len())
            .filter(|&i| {
                let m = &self.library.mods[i];
                q.is_empty()
                    || [m.name.as_str(), &m.author, &m.category, catnm(&m.category), m.hero().map_or("", |h| h.name)]
                        .iter()
                        .any(|t| t.to_lowercase().contains(&q))
            })
            .collect();
        let none = shown.is_empty();
        let mut g: Vec<(Option<&'static Hero>, Vec<usize>)> = Vec::new();
        for i in shown {
            let hero = self.library.mods[i].hero().filter(|_| !self.settings.one_list);
            match g.iter_mut().find(|(h, _)| *h == hero) {
                Some((_, mds)) => mds.push(i),
                None => g.push((hero, vec![i])),
            }
        }
        g.sort_by_key(|(hero,  _)| (hero.is_none(), hero.map(|h| h.name)));

        let hdd = g.iter().any(|(hero, _)| hero.is_some());
        let mut action = None;
        egui::ScrollArea::vertical().id_salt("mods").auto_shrink(false).show(ui, |ui| {
            swd(ui);
            col1(ui, |ui| {
                if lo {
                    if q.is_empty() {
                        self.hlth(ui);
                    }
                    self.findoffr(ui);
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                if none {
                    ui.add_space(8.0);
                    ui.label(muted(tr!("None of your mods match.")));
                }
                for (hero, mds) in &g {
                    if hdd && !self.herorow(ui, *hero, mds) && q.is_empty() {
                        continue;
                    }
                    for i in mds {
                        let m = self.library.mods[*i].clone();
                        let grp = if q.is_empty() { &mds[..] } else { &[] };
                        ui.push_id(&m.id, |ui| self.mod_row(ui, *i, &m, grp, &mut action));
                    }
                }
                ui.add_space(16.0);
            });
        });
        if let Some(action) = action {
            self.act(action);
        }
    }

    pub fn find2(&mut self, ui: &mut Ui) {
        let mut searc = false;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(tr!("Browse mods")).clicked() {
                    self.open_cat();
                }
                if ui.button(tr!("Install from file")).clicked() {
                    self.pick_fil();
                }
                let id = egui::Id::unique("find");
                let fld = egui::TextEdit::singleline(&mut self.mods.filter)
                    .id(id)
                    .hint_text(tr!("Search mods, or paste a link"))
                    .desired_width(ui.available_width());
                let fld = ui.add(fld);
                fld.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Search mods, or paste a link")));
                searc = fld.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if self.dialog.is_none() && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
                    fld.request_focus();
                }
                let pstd = ui.input(|i|  {
                    i.events.iter().find_map(|e| if let egui::Event::Paste(text) = e { Some(text.clone()) } else { None })
                });
                let tmp2 = if searc { Some(self.mods.filter.clone()) } else { pstd.filter(|_| fld.changed()) };
                if tmp2.is_some_and(|tmp2| self.pstd(&tmp2)) {
                    self.mods.filter.clear();
                }
            });
        });
        if searc && !self.mods.filter.trim().is_empty() {
            self.findonl();
        }
    }

    pub fn findonl(&mut self) {
        let str1 = std::mem::take(&mut self.mods.filter);
        self.view = View::Browse;
        self.srch_for(str1.trim());
    }

    pub fn findoffr(&mut self, ui: &mut Ui) {
        let a_text = self.mods.filter.trim();
        if !a_text.is_empty() && ui.add(egui::Button::new(tr!("Search GameBanana for {0}", a_text)).truncate()).clicked() {
            self.findonl();
        }
    }

    pub fn list1(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading(tr!("Mods"));
            self.profchc(ui);
            let on = self.library.mods.iter().filter(|m| m.enabled).count();
            let state = if self.running {
                tr!("Changes apply at the next start").to_owned()
            } else {
                tr!("{0} of {1} on", on, self.library.mods.len())
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui|  {
                self.list_menu(ui, on);
                let clear = self.library.mods.iter().filter(|m| self.updtask(m).is_some()).count();
                if self.queue.is_none() && clear > 1 && ui.button(tr!("Update all")).clicked() {
                    self.upd_all();
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(muted(state)).truncate()));
            });
        });
    }

    pub fn list_menu(&mut self, ui: &mut Ui, on: usize) {
        moremenu(ui, tr!("More for all mods"), |ui| {
            let srchng = self.library.search.is_some();

            let mut it = |lbl: &str, onn: bool| ui.add_enabled(onn, egui::Button::new(lbl)).clicked();
            let impo = self.jobs.iter().any(|j| j.copies) || self.mods.imported.is_some();
            if it(tr!("Turn all on"), !srchng && on < self.library.mods.len()) {


                self.library.mods.iter_mut().for_each(|m| m.enabled = true);
                self.savelib();
            }
            if it(tr!("Turn all off"), !srchng && on > 0) {
                self.library.mods.iter_mut().for_each(|m| m.enabled = false);
                self.savelib();
            }
            let lbl = if self.settings.one_list { tr!("Group by hero") } else { tr!("Show as one list") };
            if it(lbl, true) {
                self.settings.one_list ^= true;
                self.save_opts();
            }
            if it(tr!("Copy list to share"), on > 0) {
                self.copylist();
            }
            if it(tr!("Find a broken mod"), !srchng && on > 1 && !impo) {
                self.library.go_find();
                self.savelib();
            }

        });
    }

    pub fn open_cat(&mut self) {
        self.view = View::Browse;
        self.brws_opnd();
    }
}
