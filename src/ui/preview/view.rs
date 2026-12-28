use super::*;

pub enum Ask {
    Nothing,
    Clip(usize),
    Model(usize),
}

pub fn note(ui: &mut Ui, size3: egui::Vec2, text: &str, errr: bool) {
    let  (rct, _) = ui.allocate_exact_size(size3, Sense::hover());
    ui.painter().rect_filled(rct, theme::RADIUS, theme::FIELD);

    let text = RichText::new(text).color(if errr { theme::ERROR } else { theme::MUTED });
    let mut ins  = ui.new_child(egui::UiBuilder::new().max_rect(rct.shrink(20.0)).layout(Layout::top_down(Align::Center)));
    ins.add_space((size3.y * 0.5 - 40.0).max(0.0));
    ins.add(egui::Label::new(text).wrap());
}

pub fn mdlschc(ui: &mut Ui, my_loaded: &Loaded, width: f32, ask: &mut Ask) {
    let sh = my_loaded.titles[my_loaded.shown].clone();
    let mut chosen = my_loaded.shown;
    let c = egui::ComboBox::from_id_salt("model").width(width).height(440.0).truncate().selected_text(&sh);
    let c = c.show_ui(ui, |ui| {


        for (i, title) in my_loaded.titles.iter().enumerate() {


            ui.selectable_value(&mut chosen, i, title);
        }
    });
    c.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tr!("Model: {0}", sh)));
    if chosen != my_loaded.shown {
        *ask = Ask::Model(chosen);
    }
}

impl Loaded {
    pub fn ui(&mut self, ui: &mut Ui, s: egui::Vec2, ask: &mut Ask) {
        let cur_listed = self.clips.as_ref().is_some_and(|clps| !clps.is_empty());
        let sd = if cur_listed { (s.x * 0.3).clamp(170.0, 280.0) } else  { 0.0 };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.vertical(|ui| {
                let w = s.x - if cur_listed { sd + 16.0 } else { 0.0 };
                ui.set_width(w);
                let below = 40.0;

                self.stg(ui, vec2(w,  s.y - below));
                self.ctrls(ui, w);
            });
            if cur_listed {
                ui.vertical(|ui| {
                    ui.set_width(sd);
                    self.list(ui, s.y,   ask);
                });
            }
        });
    }

    pub fn stg(&mut self, ui: &mut Ui, s: egui::Vec2) {
        let fld = self.stage.lock().unwrap_or_else(PoisonError::into_inner).failed.clone();
        if let Some(fld) = fld {
            return note(ui, s, &fld,  true);
        }
        let (rect, cur_resp) = ui.allocate_exact_size(s, Sense::click_and_drag());
        cur_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, tr!("Model")));
        let cur_resp = cur_resp.on_hover_cursor(egui::CursorIcon::Grab);
        if cur_resp.has_focus() {
            let keys = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(cur_resp.id, keys));
        }
        let waiti2 = self.model.moves() && self.clips.is_none()
            || self.chosen.is_some() && self.motion.is_none() && self.problem.is_none();
         if self.fit && waiti2 {
               ui.painter().rect_filled(rect, theme::RADIUS, theme::FIELD);
            let fnt = egui::FontId::proportional(15.0);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, tr!("Loading"), fnt, theme::MUTED);
            return;
        }
        if let Some(mo) = &self.motion
            && !self.paused
            && mo.secs() > 0.0
            && ui.input(|i| i.focused)
        {
            self.time = (self.time + ui.input(|i| i.stable_dt).min(0.1)) % mo.secs();
            ui.ctx().request_repaint();
        }
        let bones = self.model.pose(self.motion.as_ref().map(|m| (m, self.time)));
        if std::mem::take(&mut self.fit) {
            let (lw, hgh) = self.model.bnds(&bones);
            self.camera.center = (lw + hgh) / 2.0;
                self.camera.radius = ((hgh - lw).length() / 2.0).max(0.1);
        }
        self.steer(ui, &cur_resp);
        let (came, eye) = self.camera.view(s.x / s.y);
        let (stage, view) = (self.stage.clone(), View { camera: came, eye, bones });
        let ctx = ui.ctx().clone();
        let callback = CallbackFn::new(move |the_info, pp| {
            let mut stage = stage.lock().unwrap_or_else(PoisonError::into_inner);
            stage.pnt(&the_info, pp, &view);
            if stage.failed.is_some() {
                ctx.request_repaint();
            }
        });
        ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(callback) });
        if cur_resp.has_focus() {
            ui.painter().rect_stroke(rect, 0, Stroke::new(2.0, theme::TEXT), egui::StrokeKind::Inside);
        }
    }

    pub fn steer(&mut self, ui: &Ui, response: &egui::Response) {
        let cmr = &mut self.camera;
        let drg = response.drag_delta();
        let shftd = ui.input(|i| i.modifiers.shift);
        if response.dragged_by(PointerButton::Primary) && !shftd {
            cmr.turn -=  drg.x * 0.01;
            cmr.tilt = (cmr.tilt + drg.y * 0.01).clamp(-1.5, 1.5);
        } else if response.dragged() {
            let [_, rght, up] = cmr.axs();
            let size2 = response.rect.size();
             let step = 2.0 * cmr.radius * cmr.zoom / (size2.x / size2.y).min(1.0) / size2.y;
            cmr.shift +=  (up * drg.y - rght * drg.x) * step;
            cmr.shift = cmr.shift.clamp_length_max(cmr.radius * 2.0);
        }
        if response.contains_pointer() {
            let trnd = ui.input(|i| i.smooth_scroll_delta().y / 500.0 + i.zoom_delta().ln());
            cmr.zoom = (cmr.zoom * (-trnd).exp()).clamp(0.08, 3.0);
        }
        if response.double_clicked() {
            let Camera { center, radius, .. } = *cmr;
            *cmr = Camera { center, radius, ..Camera::default() };
        }
        let a = [egui::Key::ArrowLeft, egui::Key::ArrowRight].map(|key1| ui.input(|i| i.key_down(key1)));
        if response.has_focus() && a != [false, false]  {
            let step = ui.input(|i| i.stable_dt).min(0.1) * 2.0;
            cmr.turn += if a[0] { -step } else { step };
            ui.ctx().request_repaint();
        }
    }

    pub fn ctrls(&mut self, ui: &mut Ui, w: f32) {
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            if let Some(mtn) = self.motion.as_ref().filter(|m| m.secs() > 0.0)  {
                let label = if self.paused { tr!("Play animation") } else { tr!("Pause") };
                   if play2(ui, self.paused, label).clicked() {
                    self.paused ^= true;
                }
                let mut tm1 = self.time;
                ui.spacing_mut().slider_width = ((w - 64.0) * 0.5).clamp(60.0, 320.0);
                let new_slider = ui.add(egui::Slider::new(&mut tm1, 0.0..=mtn.secs()).show_value(false));
                new_slider.widget_info(|| egui::WidgetInfo::slider(true, f64::from(tm1), tr!("Moment of the animation")));
                 if new_slider.changed() {
                    self.time = tm1;
                    self.paused = true;
                }
            }
            let (text, new_color) = if let Some(problem) = self.problem.as_ref().or(self.skipped.as_ref()) {
                (problem.clone(), theme::ERROR)
            } else if !self.files.gm() {
                (tr!("Deadlock was not found, so animations and some textures are missing").to_owned(), theme::AMBER)
            } else if self.model.missing > 0 {
                (tr!("Some textures were not found").to_owned(),  theme::AMBER)
            } else if self.model.moves() && self.clips.is_none() {
                (tr!("Looking for animations").to_owned(), theme::MUTED)
            } else {


                (tr!("Drag to turn, scroll to zoom").to_owned(), theme::MUTED)
            };
            ui.add(egui::Label::new(muted(&text).color(new_color)).truncate()).on_hover_text(text);
        });
    }

    pub fn list(&mut self, ui: &mut Ui, h: f32, ask: &mut Ask) {
        let Some(clips) = &self.clips else { return };
        let hint = tr!("Find an animation");
        let sr  = ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text(hint).desired_width(f32::INFINITY));
          sr.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint));
        let filter = self.filter.to_lowercase();
        // meh
        let fits = |c: &Clip| fits(&c.name.to_lowercase(), filter.trim());
        //hack
        let f: Vec<usize>  = (0..clips.len()).filter(|i| fits(&clips[*i])).collect();
        if f.is_empty() {
            ui.label(muted(tr!("Nothing found")));
            return;
        }
        let at = f.iter().position(|i| Some(&clips[*i].file) == self.chosen.as_ref());
        let bs = egui::Popup::is_any_open(ui.ctx());
        let step = ui.input_mut(|i| {
            if bs {
                 return 0;
            }
            let mut prssd = |key| i.consume_key(egui::Modifiers::NONE, key);
            i32::from(prssd(egui::Key::ArrowDown)) - i32::from(prssd(egui::Key::ArrowUp))
        });
        let mut reveal_2 = std::mem::take(&mut self.reveal).then_some(at).flatten();
        if step != 0 {
            let n1 = at.map_or(0, |at| at.saturating_add_signed(step as isize).min(f.len() - 1));
              if at != Some(n1) {
                *ask =  Ask::Clip(f[n1]);
            }
            reveal_2 = Some(n1);
        }
        let rw = 28.0;
        let mut area = egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(h - 40.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        if let Some(reveal_2) = reveal_2 {
            let kek = reveal_2 as f32 * rw - (h - 40.0 - rw) / 2.0;
            area = area.vertical_scroll_offset(kek.max(0.0));
        }
        area.show_rows(ui, rw, f.len(), |ui, rws| {
            for n in rws {
                let clip  = &clips[f[n]];
                let (rct, r) = ui.allocate_exact_size(vec2(ui.available_width(), rw), Sense::click());
                let chose1 = at == Some(n);
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chose1, &clip.name));
                let ln = if r.has_focus() { Stroke::new(2.0, theme::TEXT) } else { Stroke::NONE };
                let fill_2 = if chose1 {
                    theme::ON
                } else if r.hovered() {
                    theme::HOVER
                } else {
                    theme::PANEL
                };
                ui.painter().rect(rct, 4, fill_2, ln, egui::StrokeKind::Inside);
                let mut in1 = ui.new_child(
                    egui::UiBuilder::new().max_rect(rct.shrink2(vec2(8.0, 0.0))).layout(Layout::left_to_right(Align::Center)),
                );
                in1.add(egui::Label::new(&clip.name).truncate());
                if r.clicked() {
                    *ask = Ask::Clip(f[n]);
                }
            }
        });
    }
}

pub fn play2(ui: &mut  Ui, psd: bool, label_x: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label_x));
    let look = ui.style().interact(&resp);
    let line = if resp.has_focus() { Stroke::new(2.0, theme::TEXT) } else { look.bg_stroke };
    ui.painter().rect(r, theme::RADIUS, look.bg_fill, line, egui::StrokeKind::Inside);
    let at = r.center();
    if psd {
        let p = vec![at + vec2(-4.0, -7.0), at + vec2(7.0, 0.0), at + vec2(-4.0, 7.0)];
        ui.painter().add(egui::Shape::convex_polygon(p, theme::TEXT, Stroke::NONE));
    } else {
        for x in [-4.0, 4.0] {
            ui.painter().rect_filled(egui::Rect::from_center_size(at + vec2(x, 0.0),  vec2(4.0, 13.0)), 0, theme::TEXT);
        }
    }
    resp.on_hover_text(label_x)
}
