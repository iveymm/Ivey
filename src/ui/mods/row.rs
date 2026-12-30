use super::*;

impl App {
    pub fn mod_row(&mut self, ui: &mut Ui, i: usize, m: &Mod, grp3: &[usize], foo: &mut Option<Action>) {
        let xx = grp3.len() > 1;
        let low = ui.ctx().content_rect().height() < 520.0;
        let img1 = if low {  vec2(80.0, 45.0) } else { vec2(96.0, 54.0) };
        let ar = egui::Rect::from_min_size(ui.next_widget_position(), vec2(ui.available_width(), img1.y + 16.0));
        let page = (m.source.is_some() || self.mods.visible.contains(&m.id)).then(|| {
            let page = ui.interact(ar, ui.scope_id().with("page"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            page.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Open {0}", m.name)));
            page
        });
        let bk = ui.painter().add(egui::Shape::Noop);
         let mut hndl = None;
           let mut cntrls1 = f32::INFINITY;
        let row_x = egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(img1.y);
                let key = m.source.as_ref().map_or_else(|| m.id.clone(), |s| Self::mature_key(s.kind, s.id));
                match m.audio.as_deref().filter(|_| m.thumb.is_none()) {
                    Some(audio_x) => self.smpl(ui, audio_x, &m.name, img1),
                    None => self.pic3(ui, m.thumb.as_deref(), m.mature, &key, !m.enabled, img1),
                }
                ui.add_space(4.0);
                  ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let searc = self.library.search.is_some();
                    if ui.add_enabled_ui(!searc, |ui| sw(ui, m.enabled, &m.name)).inner.clicked() {
                        *foo = Some(Action::Toggle(i));
                    }
                    moremenu(ui, tr!("More"), |ui| {

                        let mut item = |ui: &mut Ui, onn: bool, label: &str, what_val: Action| {
                            if ui.add_enabled(onn, egui::Button::new(label)).clicked() {
                                *foo = Some(what_val);
                            }
                        };
                        if self.mods.visible.contains(&m.id) {
                            item(ui, true, tr!("Show in 3D"), Action::Show(i));
                        }
                        if let Some(place) = grp3.iter().position(|othr1| *othr1 == i).filter(|_| xx) {
                            let to = |place: Option<usize>| place.and_then(|p| grp3.get(p)).copied();
                            let (befores1, aftr) = (to(place.checked_sub(1)), to(Some(place + 1)));
                            item(ui, befores1.is_some(), tr!("Move to top"), Action::Move(i, grp3[0]));
                            item(ui, befores1.is_some(), tr!("Move up"), Action::Move(i, befores1.unwrap_or(i)));
                            item(ui, aftr.is_some(), tr!("Move down"), Action::Move(i, aftr.unwrap_or(i)));
                        }
                        if self.mods.conflicts.contains_key(&m.id) {
                            item(ui, i > 0, tr!("Let this mod win"),  Action::Move(i, 0));
                        }
                        item(ui, true, tr!("Rename"),  Action::Rename(i));
                        item(ui, true, tr!("Change hero"), Action::Hero(i));
                        if let Some(files)  = self.mods.updates.get(&m.id) {
                            let busy = m.source.as_ref().is_some_and(|s| files.iter().any(|f| self.insting(s.kind, f.id)));
                            item(ui, !busy, tr!("Skip this update"), Action::Skip(i));
                        }
                        if m.paks.len() > 1 {
                            item(ui, true, tr!("Choose files"), Action::Files(i));
                        }
                        if m.source.is_some() {
                            item(ui, true, tr!("Open on GameBanana"), Action::Page(i));
                        }
                        if m.previous.is_some() {
                            let busy = self.queue.is_some() || !self.jobs.is_empty();
                            item(ui, !busy, tr!("Go back to the earlier version"), Action::Earlier(i));
                        }
                        item(ui, true, tr!("Open its folder"), Action::Folder(i));
                        item(ui, true, tr!("Remove"), Action::Remove(i));
                    });
                    if xx {
                        let grp = grip(ui);
                        grp.dnd_set_drag_payload(i);
                        hndl = Some(grp);


                    }
                    if let Some(files) = self.mods.updates.get(&m.id) {
                         let busy = m.source.as_ref().is_some_and(|s| files.iter().any(|f| self.insting(s.kind, f.id)));
                        if ui.add_enabled(!busy, egui::Button::new(if busy { tr!("Updating") } else { tr!("Update") })).clicked()
                        {
                            *foo = Some(Action::Update(i));
                        }
                    }
                    cntrls1 = ui.available_rect_before_wrap().right();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let rmrk = self.rmrk(m);
                             let sm = egui::FontId::proportional(13.0);
                            let sm = ui.fonts_mut(|f| f.row_height(&sm)) + 2.0;
                            let name = ui.fonts_mut(|f| f.row_height(&theme::bold(15.0)));
                            let text = name + sm * if rmrk.is_some() { 2.0 } else { 1.0 };
                            ui.add_space(((img1.y - text) / 2.0).max(0.0).floor());
                            let col = if m.enabled { theme::TEXT } else { theme::MUTED };
                            ui.add(egui::Label::new(RichText::new(&m.name).font(theme::bold(15.0)).color(col)).truncate());
                            ui.add(egui::Label::new(muted(desc(m,  !self.settings.one_list))).truncate());
                            if let Some((text, col)) = rmrk {
                                ui.add(egui::Label::new(muted(text).color(col)).truncate());
                            }
                        });
                    });
                });
            });
        });

        let stray = |page: &egui::Response| {
            page.clicked_by(egui::PointerButton::Primary)
                && (self.mods.menu_open || page.interact_pointer_pos().is_some_and(|p| p.x > cntrls1))
        };
        if page.as_ref().is_some_and(|page| page.clicked() && !stray(page)) {
            *foo = Some(Action::Details(i));
        }

        let r = row_x.response.rect;
        if self.mods.reveal.as_ref() == Some(&m.id)  {
            ui.scroll_to_rect(r, None);
            if m.traits.is_some() {
                self.mods.reveal = None;
            }
        }
        let drggd = DragAndDrop::payload::<usize>(ui.ctx());
        let lt = if let Some(frm) = &drggd { **frm == i } else { ui.rect_contains_pointer(r.with_max_y(r.bottom() - 1.0)) };
        let focu = page.is_some_and(|p| p.has_focus());
        if lt || focu {
            let line = if focu { Stroke::new(2.0, theme::TEXT) } else { Stroke::NONE };
            let bb = egui::epaint::RectShape::new(
                r.expand2(vec2(8.0, 0.0)),
                theme::RADIUS,
                theme::RAISED,
                line,
                egui::StrokeKind::Inside,
            );
            ui.painter().set(bk, bb);
        } else {
            ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, theme::RAISED));
        }
            if let Some(hndl) = hndl.filter(|h| lt || h.has_focus()) {
            let col = if hndl.hovered() || hndl.dragged() { theme::TEXT } else { theme::MUTED };
            for x in [-3.0, 3.0] {
                for y in [-6.0, 0.0, 6.0] {
                    ui.painter().circle_filled(hndl.rect.center() + vec2(x, y), 1.5, col);
                }
            }
        }

           let pntr = ui.input(|input| input.pointer.interact_pos());
        if let Some(frm) = drggd.filter(|frm| xx && grp3.contains(frm))
            && let Some(pntr) = pntr.filter(|p| r.contains(*p) && ui.clip_rect().contains(*p))
        {
            let a_below = pntr.y > r.center().y;
            let y = if a_below { r.bottom() } else { r.top() };
            ui.painter().hline(r.x_range(), y, Stroke::new(2.0, theme::ACCENT));
            if ui.input(|input| input.pointer.any_released()) {
                let gap = i + usize::from(a_below);
                let to = if gap   > *frm { gap - 1 } else { gap };
                DragAndDrop::clear_payload(ui.ctx());
                *foo = Some(Action::Move(*frm, to));
            }
        }
    }

    pub fn herorow(&mut self, ui: &mut Ui, hr2: Option<&'static Hero>, mm: &[usize]) -> bool {
        let bb = hr2.map_or("", |h| h.name);
        let t = hr2.map_or(tr!("Everything else"), |h| h.name);
        let is_new = |i: &usize| {
            let m = &self.library.mods[*i];
            m.traits.is_some() && self.mods.reveal.as_ref() == Some(&m.id)
        };
        if mm.iter().any(is_new) && self.settings.folded.iter().any(|f| f == bb) {
            self.settings.folded.retain(|f| f != bb);
            self.save_opts();
        }
           let mut o = !self.settings.folded.iter().any(|f| f == bb);
        ui.push_id(("hero", bb), |ui| {
            let re = egui::Rect::from_min_size(ui.next_widget_position(),  vec2(ui.available_width(), 48.0));
            let rw = ui.interact(re, ui.scope_id().with("fold"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            rw.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button,  true, o, t));
            if rw.clicked() && !self.mods.menu_open {
                o = !o;


                self.settings.folded.retain(|f| f != bb);
                if !o  {
                        self.settings.folded.push(bb.to_owned());
                }
                self.save_opts();
            }
            let lt = rw.hovered() || rw.has_focus();
            ui.scope_builder(egui::UiBuilder::new().max_rect(re).layout(Layout::left_to_right(Align::Center)), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (arro, _) =  ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                let (at, r) = (arro.center(), 4.0);
                let pts = if o  {
                    vec![at + vec2(-r, -r / 2.0), at + vec2(r, -r / 2.0), at + vec2(0.0, r / 2.0 + 1.0)]
                } else {
                    vec![at + vec2(-r / 2.0, -r), at + vec2(r / 2.0 + 1.0, 0.0), at + vec2(-r / 2.0, r)]
                };

                let a_color = if lt { theme::TEXT } else { theme::MUTED };
                ui.painter().add(egui::Shape::convex_polygon(pts, a_color, Stroke::NONE));
                if let Some(hr2) = hr2 {
                    self.port2(ui, hr2, 32.0);
                }
                ui.label(RichText::new(t).font(theme::title(17.0)));
                let on =  mm.iter().filter(|i| self.library.mods[**i].enabled).count();
                let aa = hr2.map_or(0, |h| self.library.chc(&self.mods.pools, h));

                let state = if aa > 1 {
                    trn!(aa, "One of {0} skins at random", "One of {0} skins at random")
                } else   {
                    tr!("{0} of {1} on", on, mm.len())
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(hr2) = hr2 {
                        self.heromenu(ui, hr2);
                    }
                    let state = egui::Label::new(muted(state)).truncate();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(state));
                });
            });
            ui.advance_cursor_after_rect(re);
            if rw.has_focus() {
                ui.painter().rect_stroke(re, theme::RADIUS, Stroke::new(2.0,  theme::TEXT), egui::StrokeKind::Inside);
            }
            ui.painter().hline(re.x_range(), re.bottom(), Stroke::new(1.0, theme::LINE));
        });
        o
    }

    pub fn heromenu(&mut self, ui: &mut Ui, foo: &'static Hero) {
        moremenu(ui, &tr!("More for {0}", foo.name), |ui| {
            let on =  self.library.shufs(foo);
            let lbl = if on { tr!("Stop choosing a random skin") } else { tr!("Random skin at each start") };
            let pssbl1 = on || self.mods.pools.contains_key(foo.name);
            let bttn2 = ui.add_enabled(pssbl1, egui::Button::new(lbl));
            if bttn2.on_disabled_hover_text(tr!("Turn on two or more skins that replace the same files first")).clicked() {
                self.library.tgl_shuf(foo);
                self.savelib();
            }
            if ui.button(tr!("Find skins")).clicked() {
                self.findsks(foo);
            }
        });
    }

    pub fn port2(&mut self, ui: &mut Ui, bb: &Hero, size: f32) {
        let (my_rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
        ui.painter().rect_filled(my_rect, 4, theme::PANEL);
        if let super::super::images::State::Ready(text, _) = self.images.get(&bb.port2(), false) {
            egui::Image::new((text.id(), my_rect.size())).corner_radius(4).paint_at(ui, my_rect);
        }
    }
}
