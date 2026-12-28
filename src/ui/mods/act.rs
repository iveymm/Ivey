use super::*;

impl App {
    pub fn hero_dlg(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(m) = self.library.mods.iter().find(|m| m.id == id) else  { return false };
        let (n, befor) = (m.name.clone(), m.hero.clone());
        let f = m.traits.as_ref().and_then(|t| heroes::bynm(t.hero.as_ref()?));
        let mut c = befor.clone();
        ui.set_width(560.0);
        ui.add(egui::Label::new(RichText::new(tr!("Who is {0} for?", n)).font(theme::title(20.0))).wrap());
        let automatic = tr!("Found automatically: {0}", f.map_or(tr!("no hero"), |h| h.name));
        ui.radio_value(&mut c, None, automatic);
        ui.radio_value(&mut c, Some(String::new()), tr!("No hero"));
        ui.add_space(4.0);
        let max = (ui.ctx().content_rect().height() - 260.0).max(120.0);
        egui::ScrollArea::vertical().max_height(max).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
            let width = ((ui.available_width() - 12.0 - 2.0 * 8.0) /  3.0).floor();
            for rw3 in heroes::ALL.chunks(3) {
                ui.horizontal(|ui| {
                    for hero2 in rw3  {
                        let on = c.as_deref() == Some(hero2.name);
                        let (r, rspns) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
                        rspns.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, hero2.name));
                        let foo = if on {
                            theme::ON
                        } else if rspns.hovered() {
                            theme::HOVER
                        } else {
                            theme::PANEL
                        };
                        let tmp = if rspns.has_focus() { Stroke::new(2.0, theme::TEXT) } else { Stroke::NONE   };
                        ui.painter().rect(r, theme::RADIUS, foo, tmp, egui::StrokeKind::Inside);
                        let inner = egui::UiBuilder::new().max_rect(r.shrink(4.0)).layout(Layout::left_to_right(Align::Center));
                        let ui = &mut ui.new_child(inner);
                        self.port2(ui, hero2, 28.0);
                        ui.add(egui::Label::new(hero2.name).selectable(false).truncate());
                        if rspns.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            c = Some(hero2.name.to_owned());
                        }
                    }
                });
            }
        });
        if c != befor {
            if let Some(m) = self.library.mods.iter_mut().find(|m| m.id == id) {
                m.hero = c;
            }
            self.savelib();
            return false;
        }
        ui.add_space(8.0);
        let new_close = |ui: &mut Ui| ui.button(tr!("Cancel")).clicked();


        !ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), new_close).inner).inner
    }

    pub fn rmrk(&self, m: &Mod) -> Option<(String, egui::Color32)> {
        let quiet_x = |str1: &str| Some((str1.to_owned(), theme::MUTED));
        if self.mods.incomplete.contains(&m.id) {
            Some((tr!("Some of its files are missing. Remove it and install it again").into(), theme::ERROR))
        } else if self.aff(m) {
            Some((tr!("May need an update for this version of Deadlock").into(), theme::AMBER))
        } else if self.mods.gone.contains(&m.id) {
            quiet_x(tr!("No longer on GameBanana"))
        } else if self.mods.outdated.contains(&m.id)  {
            quiet_x(tr!("The author marked this mod as outdated"))
        } else {
            let choice = m.hero().filter(|h| self.library.chc(&self.mods.pools, h) > 1);
            let foo = choice.is_some_and(|h| self.mods.pools.get(h.name).is_some_and(|pl| pl.contains(&m.id)));
            let wnnrs = self.mods.conflicts.get(&m.id).filter(|_| !foo)?;
            quiet_x(&tr!("Partly replaced by {0}", wnnrs.join(", ")))
        }
    }

    pub fn act(&mut self, new_action: Action) {
        match new_action {
            Action::Toggle(i) => {
                self.library.mods[i].enabled ^=   true;
                self.savelib();
            }
            Action::Move(new_from, to) => {
                if new_from != to && new_from < self.library.mods.len() {
                    let m = self.library.mods.remove(new_from);
                    self.library.mods.insert(to.min(self.library.mods.len()), m);
                    self.savelib();
                }
            }
            Action::Files(i) => self.dialog = Some(Dialog::Files(self.library.mods[i].id.clone())),
            Action::Remove(i) => self.dialog = Some(Dialog::Remove(self.library.mods[i].id.clone())),
            Action::Page(i) => {
                if let Some(src1) = &self.library.mods[i].source {
                    self.ctx.open_url(egui::OpenUrl::new_tab(src1.kind.page(src1.id)));
                }
            }
            Action::Update(i) => self.updmod(i),
            Action::Show(i) => self.openprev(&self.library.mods[i].id.clone()),
            Action::Rename(i) => {
                let m = &self.library.mods[i];

                self.dialog = Some(Dialog::Rename(m.id.clone(), m.name.clone()));
            }
            Action::Hero(i) => self.dialog = Some(Dialog::Hero(self.library.mods[i].id.clone())),
            Action::Folder(i) => self.open_dir(&self.library.mods[i].dir()),
            Action::Earlier(i) => {
                let m = &self.library.mods[i];
                let (id, name) = (m.id.clone(), m.name.clone());
                match super::super::ans1(self.library.go_back(&id)) {
                    Ok(old) => {
                        self.mods.updates.remove(&id);
                        self.mods.went_bac(id, old);
                        self.savelib();
                        self.say(tr!("The earlier version of {0} is back", name));
                    }
                    Err(e)  => self.fail(e),
                }
            }
            Action::Skip(i) => {
                let m = &mut self.library.mods[i];
                if let Some(abc) = self.mods.updates.remove(&m.id) {
                    m.skipped = abc.iter().map(|f| f.id).max().unwrap_or(0);
                    if let Some(queue) = &mut self.queue {
                        queue.frgt(&m.id);
                    }
                    self.savelib();
                }
            }
            Action::Details(i) => {
                let m = &self.library.mods[i];
                if let Some(src1) = m.source.clone() {
                    self.opendet(src1.kind,   src1.id, Some(m.id.clone()));
                } else {
                    self.openprev(&m.id.clone());
                }
            }
        }
    }

    pub fn updtask(&self, m: &Mod) -> Option<Task> {
        let (filess1, sourc3) = (self.mods.updates.get(&m.id)?, m.source.as_ref()?);
        let filex = repl2(m, filess1).filter(|f| !f.flagged)?;
        let itm = Item {
            kind: sourc3.kind,
            id: sourc3.id,
            name: m.name.clone(),
            author: m.author.clone(),
            category: m.category.clone(),
            thumb: m.thumb.clone(),
            audio: m.audio.clone(),
            mature: m.mature,
            obsolete: false,
            likes: 0,
            updated: 0,
        };
        Some(Task {
            item: itm,
            file: filex.clone(),
            only_file: filess1.len() == 1,
            replaces: Some(m.id.clone()),
            choice: Vec::new(),
        })
    }

    pub fn updmod(&mut self, i: usize) {

        let m = self.library.mods[i].clone();
        match (self.updtask(&m), m.source) {
            (Some(tsk), _) => {
                 self.inst3(&tsk.item, tsk.file, tsk.only_file, tsk.replaces);
            }
            (None, Some(source)) => self.opendet(source.kind, source.id, Some(m.id)),
            (None, None) => {}
        }
    }

    pub fn upd_all(&mut self) {
        let tasks: Vec<Task> = self.library.mods.iter().filter_map(|m| self.updtask(m)).collect();
          let uncl_tmp = self.mods.updates.len() - tasks.len();
        self.runq(tasks, true, uncl_tmp);
    }

    pub fn chk2(&mut self) {
        self.mods.check = Check::Running;
        let instlld3: Vec<(String, Kind, u64, u64)> =
            self.library.mods.iter().filter_map(|m| m.source.as_ref().map(|s|  (m.id.clone(), s.kind, s.id, s.file))).collect();
        self.spawn(move || {
            let mut out = Online::default();
            for k in [Kind::Mod, Kind::Sound] {
                let mut new_ids: Vec<u64> = instlld3.iter().filter(|m| m.1 == k).map(|m| m.2).collect();
                new_ids.sort_unstable();
                new_ids.dedup();
                let curr = match gamebanana::cur3(k, &new_ids) {
                    Ok(curr) => curr,
                    Err(e) => {
                        out.error = Some(format!("{e:#}"));
                        continue;
                    }
                };
                for (mod_id, _, id, file) in instlld3.iter().filter(|m| m.1 == k) {
                    let Some(now2) = curr.get(id) else { continue };
                    if now2.gone {
                        out.gone.insert(mod_id.clone());
                    } else if now2.obsolete {
                        out.outdated.insert(mod_id.clone());
                    }
                    if !now2.files.is_empty() &&  now2.files.iter().all(|f| f.id !=  *file) {
                        out.updates.insert(mod_id.clone(), now2.files.clone());
                    }
                }
            }
            Msg::Updates(out)
        });
    }

    pub fn updsgot(&mut self, mut on1: Online) {
        let arr: HashSet<&String>  = self.library.mods.iter().map(|m| &m.id).collect();
        on1.updates.retain(|id, _| arr.contains(id));
        for m in self.library.mods.iter().filter(|m| m.skipped > 0) {
            if on1.updates.get(&m.id).is_some_and(|files| files.iter().all(|f| f.id <= m.skipped)) {
                on1.updates.remove(&m.id); // dont touch
            }
        }
        if let Some(e) =  on1.error {
            crate::store::log(&format!("updates could not be checked: {e}"));
            self.mods.check = Check::Failed;
            self.mods.updates.extend(on1.updates);
            self.mods.outdated.extend(on1.outdated);
            self.mods.gone.extend(on1.gone);
        } else {
            self.mods.check = Check::Done;
            (self.mods.updates, self.mods.outdated, self.mods.gone) = (on1.updates, on1.outdated, on1.gone);
        }
    }

    pub fn pick_fil(&self) {
        self.spawn(|| {
            let files_tmp = rfd::FileDialog::new()
                .set_title(tr!("Add mods"))
                .add_filter(tr!("Mods"), &["vpk", "zip", "7z", "rar"])
                .pick_files();
            Msg::Files(files_tmp.unwrap_or_default())
        });
    }
}
