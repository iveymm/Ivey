use super::*;

impl App {
    pub fn brws3(&mut self, ui: &mut Ui) {
        self.filts(ui);
        ui.add_space(8.0);
         if self.browse.items.is_empty() {
            self.cat12(ui);
             return;
        }


        let mut instll = None;
        let mut open = None;
        let id = ("browse", self.browse.searches);
            egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
            let gap = 16.0;
            let width = ui.available_width() - 12.0;
            let foo = ((width + gap) / (280.0 + gap)).floor().max(1.0);
            let crd = ((width + gap) / foo - gap).floor();
            ui.spacing_mut().item_spacing = vec2(gap, 24.0);
            let i = self.browse.items.clone();
            let list = self.browse.query.kind == Kind::Sound;
            if list {
                col1(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                     for item in &i {
                        ui.push_id(item.id, |ui| self.card(ui, item, ui.available_width(),  &mut open, &mut instll));
                        line(ui);
                    }
                });
            }
            for row in if list { &[] } else { &i[..] }.chunks(foo as usize) {
                ui.horizontal_top(|ui| {
                    for item in row {
                        ui.push_id(item.id, |ui| self.card(ui, item, crd, &mut open, &mut instll));
                    }
                });
            }
            ui.vertical_centered(|ui| {
                if let Some(e) = self.browse.error.clone() {


                    ui.label(RichText::new(e).color(theme::ERROR));
                }
                if self.browse.loading {
                    ui.label(muted(tr!("Loading more")));
                } else if !self.browse.last && ui.button(tr!("Show more")).clicked() {
                    self.load_page();
                }
            });
        });
        if let Some((qq, id)) = instll {
            self.open(qq, id, None, true);
        } else if let Some((qq, id)) = open {


            self.opendet(qq, id, None);
        }
    }

    pub fn cat12(&mut self, ui: &mut Ui) {
        if self.browse.loading {
            ui.label(RichText::new(tr!("Loading mods from GameBanana")).color(theme::MUTED));
        } else if let Some(e) = self.browse.error.clone() {
            ui.label(RichText::new(e).color(theme::ERROR));
            if ui.button(tr!("Try again")).clicked() {
                self.wantlsts();
                self.load_page();
            }
        } else if self.browse.page > 0 {
            ui.label(tr!("Nothing on GameBanana matches this search."));
            let sounds = self.browse.query.kind == Kind::Sound;
            let filtered = self.browse.query.category.is_some();
            let   other = if filtered {
                tr!("Search all categories")
            } else if sounds {
                tr!("Search skins, HUDs and the rest")
            } else {
                // temp
                tr!("Search sounds")
            };
            if ui.button(other).clicked() {
                if !filtered {
                    self.browse.query.kind = if sounds { Kind::Mod } else { Kind::Sound };
                }
                (self.browse.top, self.browse.sub) = (None, None);
                self.srch();
                self.wantlsts();
            }
        }
    }

    pub fn filts(&mut self,  ui: &mut Ui) {
        let mut chg = false;
           ui.horizontal_wrapped(|ui|  {
            let fd = ui.add(
                egui::TextEdit::singleline(&mut self.browse.text).hint_text(tr!("Search, or paste a link")).desired_width(210.0),
            );
            fd.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Search")));
            if self.dialog.is_none() && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
                fd.request_focus();
            }
            let t2 = ui.input(|i| i.time);
            if fd.changed() {
                self.browse.typed   = Some(t2);
            }
            let entr = fd.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let waited = self.browse.typed.is_some_and(|t|  t2 - t > 0.5);
            if self.browse.typed.is_some() && !waited {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
            if entr || waited {
                self.browse.typed = None;
                let str1 =  self.browse.text.clone();
                if self.pstd(&str1) {
                    self.browse.text = self.browse.query.text.clone();
                } else {
                    chg |= self.browse.text.trim() != self.browse.query.text;
                }
            }

            let kind = self.browse.query.kind;
            let op = |a: &str, l: Option<&Vec<Category>>| -> Vec<(Pick, String)> {

                let l = l.into_iter().flatten().map(|c| (Pick::Category(c.id),   catnm(&c.name).to_owned()));
                std::iter::once((Pick::All, a.to_owned())).chain(l).collect()
            };
            let mut frst = op(tr!("All categories"), self.browse.categories.get(&(Kind::Mod, None)));
            frst.push((Pick::Sounds, tr!("Sounds").into()));
            let top_x = self.browse.top.map_or(Pick::All, Pick::Category);
            let mut pick = if kind == Kind::Sound { Pick::Sounds } else { top_x };
            if cmb3(ui, tr!("Category"), 150.0, &mut pick, &frst) {
                self.browse.query.kind = if pick == Pick::Sounds { Kind::Sound } else { Kind::Mod };
                (self.browse.top, self.browse.sub) = (pick.id(), None);
                chg = true;
                self.wantlsts();
            }
            if kind == Kind::Sound && pick == Pick::Sounds {
                let mut top_x = top_x;
                if cmb3(
                    ui,
                    tr!("Kind of sound"),
                    140.0,
                    &mut top_x,
                    &op(tr!("All sounds"), self.browse.categories.get(&(kind, None))),
                ) {
                    (self.browse.top, self.browse.sub) = (top_x.id(), None);
                    chg = true;
                    self.wantlsts();
                }
            }

            let (kind, top_x) = (self.browse.query.kind, self.browse.top);
            if kind == Kind::Mod && top_x.is_none() {
                let heroe = heroes::ALL.iter().map(|h| (Pick::Category(h.category), h.name.to_owned()));
                let heroe: Vec<_> = std::iter::once((Pick::All, tr!("All heroes").to_owned())).chain(heroe).collect();
                let mut hr = Pick::All;
                if cmb3(ui, tr!("Hero"), 130.0, &mut hr, &heroe) {
                    (self.browse.top, self.browse.sub) = (Some(SKINS), hr.id());
                    chg = true;
                    self.wantlsts();
                }
            }


            let tops = self.browse.categories.get(&(kind, None));
            if top_x.is_some() && tops.into_iter().flatten().any(|c| Some(c.id) == top_x && c.children) {
                let (lbl, a) =
                    if top_x == Some(SKINS) { (tr!("Hero"), tr!("All heroes")) } else { (tr!("Subcategory"), tr!("Everything")) };
                let mut sub_val = self.browse.sub.map_or(Pick::All, Pick::Category);
                chg |= cmb3(ui, lbl, 130.0, &mut sub_val, &op(a, self.browse.categories.get(&(kind, top_x))));
                self.browse.sub = sub_val.id();
            }

            let sorts2 = Sort::ALL.map(|s| (s, s.lbl().to_owned()));
            chg |= cmb3(ui, tr!("Sort"), 150.0, &mut self.browse.query.sort, &sorts2);
            let lbl = tr!("Install from file");
            let fnt = egui::TextStyle::Button.resolve(ui.style());
            let w = ui.painter().layout_no_wrap(lbl.to_owned(), fnt, theme::TEXT).size().x + 24.0;
            ui.add_space((ui.available_size_before_wrap().x - w - 1.0).max(0.0));
            if ui.button(lbl).clicked() {
                self.pick_fil();
            }
        });
        if chg {
            self.srch();
        }
    }

    pub fn card(&mut self, ui: &mut Ui, item: &Item,  abc: f32, tmp:  &mut Option<(Kind, u64)>, instll: &mut Option<(Kind, u64)>) {
        let cur_pict = item.kind != Kind::Sound;

        let picture = vec2(abc, if cur_pict { (abc * 9.0 / 16.0).floor() } else { 0.0 });
        let blw = if cur_pict { 68.0 } else { 60.0 };
        let rect1 = egui::Rect::from_min_size(ui.next_widget_position(), picture + vec2(0.0, blw));
        let card = ui.interact(rect1, ui.scope_id().with("card"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        card.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Open {0}", item.name)));
        if card.clicked() {
            *tmp = Some((item.kind, item.id));
        }
        ui.vertical(|ui| {
            ui.set_width(abc);
            ui.spacing_mut().item_spacing = vec2(12.0, 8.0);
            let thing = item.mature && !self.settings.show_mature;
            if cur_pict {
                self.pic3(ui, item.thumb.as_deref(), thing, false, picture);
            }
            // idk
            let bb = card.hovered() || card.has_focus();
            if bb && !cur_pict {
                let line = if card.has_focus() { egui::Stroke::new(2.0, theme::TEXT) } else { egui::Stroke::NONE };
                ui.painter().rect(rect1.expand2(vec2(8.0, 4.0)), theme::RADIUS, theme::RAISED, line,  egui::StrokeKind::Inside);
            } else if bb {
                let frm = egui::Rect::from_min_size(rect1.min, picture);
                let line = egui::Stroke::new(2.0, if card.has_focus() { theme::TEXT } else { theme::ACCENT });
                ui.painter().rect_stroke(frm, 4, line, egui::StrokeKind::Inside);
            }
            ui.horizontal(|ui| {
                ui.set_height(40.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let instlld   = self
                        .library
                        .mods
                        .iter()
                        .filter_map(|m| m.source.as_ref())
                        .any(|s| (s.kind, s.id) == (item.kind, item.id));
                    let bs = self.jobs.iter().any(|j| j.item == Some(item.id)   && j.file.is_some_and(|f| f.0 == item.kind));
                    if bs || instlld {
                        ui.label(muted(if bs { tr!("Installing") } else { tr!("Installed") }));
                    } else {
                        let button = ui.button(tr!("Install"));
                        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Install {0}", item.name)));
                        if button.clicked() {
                            *instll = Some((item.kind, item.id));
                        }
                    }
                    if let Some(url) = &item.audio {
                        self.lstn_btn(ui, url, &item.name);
                    }
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(RichText::new(&item.name).font(theme::bold(15.0))).truncate());
                        ui.add(egui::Label::new(muted(orig4(item))).truncate());
                    });
                });
            });
            let nws = if item.obsolete {
                tr!("Marked as outdated").to_owned()
            } else {
                tr!("Updated {0}, likes: {1}", ago(crate::store::now().saturating_sub(item.updated)), item.likes)
            };
            ui.add_space(-6.0);
            ui.add(egui::Label::new(muted(nws)).truncate());
        });
    }

    pub fn lstn_btn(&mut self, ui: &mut Ui, u: &str, cur_name: &str)  {
        let p = self.plng(u);
        self.audio.seen |= p;

        // meh
        let label1 = if p { tr!("Stop") } else { tr!("Listen") };
        let butto = ui.button(label1);
        butto.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{label1} {cur_name}")));
        if butto.clicked() {
            self.lstn(u);
        }
    }
}
