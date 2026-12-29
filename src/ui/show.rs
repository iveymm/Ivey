use super::*;

impl App {
    pub fn show(&mut self, ui: &mut Ui) {
        let (focuse, back) = ui.input(|i| (i.focused, i.events.contains(&egui::Event::WindowFocused(true))));

        let away_x = !focuse || !self.focused || back;
        self.focused = focuse;
        if away_x && let Some(ntc) = &mut self.notice {
            ntc.since  = Instant::now();
        }
        if focuse && let Some(ntc)  = &self.notice  {
            match ntc.lasts().checked_sub(ntc.since.elapsed()) {
                Some(left) => ui.ctx().request_repaint_after(left),
                None => self.notice = None,
            }
        }


        let back = ui.input(|i| i.key_pressed(egui::Key::Escape) || i.pointer.button_pressed(egui::PointerButton::Extra1));
        let busy = self.dialog.is_some() || egui::Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.focused().is_some());
        if back && !busy {
            self.gohome();
        }
        let past =
            ui.input(|i| i.events.iter().find_map(|e| if let egui::Event::Paste(text) = e { Some(text.clone()) } else { None }));
        let tkn = self.dialog.is_some() || egui::Popup::is_any_open(ui.ctx()) || ui.ctx().text_edit_focused();

        if let Some(text) = past.filter(|_| !tkn) {
            if self.view == View::Crosshair {
                self.chpstd(&text);
            } else {

                self.pstd(&text);
            }
        }
        let br = |fll: Color32| egui::Frame::new().fill(fll).inner_margin(egui::Margin::symmetric(16, 12));
        egui::Panel::top("top")
            .frame(br(theme::BG))
            .show_separator_line(false)
            .show(ui, |ui| if self.view == View::Browse { self.topbar(ui) } else { col1(ui, |ui| self.topbar(ui)) });
        if self.notice.is_some() || !self.jobs.is_empty() {
            egui::Panel::bottom("bottom").frame(br(theme::PANEL)).show(ui, |ui| self.botto2(ui));
        }
        let page = egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin { left: 16, right: 16, top: 4, bottom: 0 });
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            if self.view != View::Browse {
                let room = ui.max_rect().expand2(vec2(16.0, 0.0));
                ivy::inmrgn(&ui.painter().with_clip_rect(room), room, (room.width() - COLUMN) / 2.0);
            }
            match self.view {
                View::Home => self.home_pg(ui),
                View::Browse => self.brws3(ui),
                View::Optimize => self.opt_pg(ui),
                View::Crosshair => self.xhair_pg(ui),
                View::Servers => self.srvs_pg(ui),
                View::Settings => self.cfgpage(ui),
            }
        });
        self.show_dlg(ui.ctx().clone());
         self.muteunsn();
        if ui.input(|i| !i.raw.hovered_files.is_empty()) {

            let rc = ui.content_rect();
             let painter = ui.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
            painter.rect(rc, 0, theme::BG.gamma_multiply(0.92), Stroke::new(2.0, theme::ACCENT), egui::StrokeKind::Inside);
            painter.text(rc.center(), egui::Align2::CENTER_CENTER, tr!("Drop to install"), theme::title(20.0), theme::TEXT);
        }
    }

    pub fn show_dlg(&mut self,  ctx: Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let id = egui::Id::unique("dialog");
        let fr = egui::Frame::new()
            .fill(theme::PANEL)
            .stroke(Stroke::new(1.0, theme::LINE))
            .corner_radius(theme::RADIUS)
            .inner_margin(20);
        let mut keep = true;
        let rspns = egui::Modal::new(id).frame(fr).show(&ctx, |ui| match &mut dialog {
            Dialog::Files(md) => keep = self.fls_dlg(ui, md),
            Dialog::Remove(md) => keep = self.delwin(ui, md),
            Dialog::Hero(md) => keep = self.hero_dlg(ui, md),
            Dialog::Rename(md, nm2) => keep = self.renwin(ui, md, nm2),
            Dialog::Details(o) => keep = self.det_win(ui, o),
            Dialog::List(o) => keep = self.list_win(ui, o),
            Dialog::Profiles(editing) => keep = self.profs_win(ui, editing),
            Dialog::Preview(o) => keep = self.prevwin(ui, o),
            Dialog::Dmm(o) => keep = self.dmmwin(ui, o),
            Dialog::Server(gng1) => keep = self.servdlg(ui, gng1),
            Dialog::Pair(a) => keep = self.pairwin(ui, a),
        });
        let mut close = rspns.should_close();
        if let Dialog::Details(o) = &mut   dialog
            && o.big()
        {
            self.bigpic(&ctx, o);
            close = false;
        }
        if let Dialog::Server(gng1)  = &dialog
            && gng1.is_getti()
        {
            close = false;
        }
        let len1 = rspns.response.rect.size();
         if len1 != self.dialog_size {
            self.dialog_size = len1;
            ctx.request_repaint();
        }
        if keep && !close && self.dialog.is_none() {
            self.dialog = Some(dialog);
        }
        self.pviewaskd();
    }

     pub fn pic3(&mut self, ui: &mut Ui, url: Option<&str>, hddn: bool, the_dim: bool, size1: egui::Vec2) {
        let (rc, _) = ui.allocate_exact_size(size1, Sense::hover());
        ui.painter().rect_filled(rc, 4, theme::PANEL);
        if hddn && url.is_some() {
            let txt = if size1.x > 150.0 { tr!("Mature preview hidden") } else { "18+" };
                let fo = egui::FontId::proportional(13.0);
            ui.painter().text(rc.center(), egui::Align2::CENTER_CENTER, txt, fo, theme::MUTED);
        } else if let Some(images::State::Ready(texture)) = url.map(|url| self.images.get(url)) {
            let im = texture.resolution_vec2();
            let sc = (rc.width() / im.x).max(rc.height() / im.y);
            let sh = rc.size() / (im * sc);
             let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), sh);
            let tint = if the_dim { Color32::WHITE.gamma_multiply(0.45) } else { Color32::WHITE };
            egui::Image::new((texture.id(), size1)).uv(uv).corner_radius(4).tint(tint).paint_at(ui, rc);
        } else {
            ivy::nopic(ui.painter(), rc);
        }
    }

    pub fn smpl(&mut self, ui: &mut Ui,  url: &str, n: &str, size: egui::Vec2) {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let plng =  self.plng(url);
        let label = if plng { tr!("Stop {0}", n) } else { tr!("Listen to {0}", n) };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true,  &label));
        let lit = resp.hovered() || resp.has_focus();
        let s = if resp.has_focus() { Stroke::new(2.0, theme::TEXT) } else { Stroke::NONE };
        ui.painter().rect(rect, 4, if lit { theme::HOVER } else { theme::PANEL }, s, egui::StrokeKind::Inside);


        let new_color = if plng { theme::ACCENT } else { theme::MUTED };
        let at = rect.center();
        if plng  {
            self.audio.seen = true;
            ui.painter().rect_filled(egui::Rect::from_center_size(at,  vec2(13.0, 13.0)), 2, new_color);
        } else {
            let poin = vec![at + vec2(-5.0, -8.0), at + vec2(8.0, 0.0), at + vec2(-5.0, 8.0)];
               ui.painter().add(egui::Shape::convex_polygon(poin,  new_color, Stroke::NONE));
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.lstn(url);
        }
    }
}
