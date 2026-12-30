use super::*;

impl App {
    pub fn opendet(&mut self, kinds1: Kind, id: u64, rplcs: Option<String>) {
        self.open(kinds1, id, rplcs, false);
    }

    pub fn open(&mut self, t: Kind, id: u64, replac: Option<String>, drct: bool) {
        let r = self.next();
        self.dialog = Some(Dialog::Details(Box::new(Open {
            kind: t,
            id,
            request: r,
            details: None,
            replaces: replac,
            direct: drct,
            picture: 0,
            large: false,
        })));
        self.spawn(move || Msg::Details { request: r, result: super::super::ans1(gamebanana::det2(t, id)) });
    }

    pub fn det_done(&mut self, r: u64,  result: Answer<Details>) {
        let Some(Dialog::Details(open)) = &mut self.dialog else { return };
        if open.request != r {
            return;
        }
        if open.direct
            && let Ok(dt) = &result
            && let [file] =  &dt.files[..]
            && !file.flagged
        {
            let (aa, file) = (dt.item.clone(), file.clone());
            self.dialog = None;
            self.inst3(&aa, file, true, None);
            return;
        }
        open.details = Some(result);
    }

    pub fn det_win(&mut self,  ui: &mut Ui, opn: &mut Open) -> bool {
        let scree2 = ui.ctx().content_rect();
        ui.set_width((scree2.width() - 100.0).min(620.0));
        let mut stay = true;
        let  mut insta: Option<(Item, Download, bool)> = None;
        match &opn.details {
            None => {
                ui.label(RichText::new(tr!("Loading from GameBanana")).color(theme::MUTED));
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
            }
            Some(Ok(details3)) => {
                ui.add(egui::Label::new(RichText::new(&details3.item.name).font(theme::bold(18.0))).wrap());
                let max  = (scree2.height() - 230.0).max(160.0);
                let tmp = if scree2.height() < 520.0 { vec2(160.0, 90.0) } else { vec2(288.0, 162.0) };
                egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(max).show(ui, |ui| {
                    ui.set_max_width(ui.available_width() - 12.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                            if !details3.images.is_empty() {
                            opn.large |= self.gal(ui, &details3.images, &mut opn.picture, details3.item.kind, details3.item.id, details3.item.mature, tmp);
                        }
                        ui.vertical(|ui| {
                            let item = &details3.item;
                            ui.add(egui::Label::new(orig4(item)).wrap());
                            let numbe =
                                tr!("Downloads: {0}, likes: {1}", thous(details3.downloads), thous(details3.item.likes));
                            ui.add(egui::Label::new(muted(numbe)).wrap());
                            if item.obsolete {
                                ui.label(tr!("The author marked this mod as outdated"));
                            }
                            if !details3.short.is_empty() {
                                ui.add(egui::Label::new(&details3.short).wrap());
                            }
                            if let Some(link1) = &item.audio {
                                self.lstn_btn(ui, link1, &item.name); // hz
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if details3.files.is_empty() {
                        ui.label(tr!("This mod has no files to download."));
                    } else {
                        ui.label(
                            RichText::new(if details3.files.len() == 1 { tr!("File") } else { tr!("Choose a file") })
                                .font(theme::bold(15.0)),
                        );
                    }
                    for file in &details3.files {
                        self.file_row(ui, details3, file, opn.replaces.is_some(), &mut insta);
                        line(ui);
                    }
                    if !details3.text.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(tr!("Description")).font(theme::bold(15.0)));
                        ui.add(egui::Label::new(&details3.text).wrap().selectable(true));
                    }
                });
            }
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(tr!("Open on GameBanana")).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(opn.kind.page(opn.id)));

            }
            if let Some(id) = opn.replaces.as_ref().filter(|id| self.mods.visible.contains(*id))
                && ui.button(tr!("Show in 3D")).clicked()
            {
                self.openprev(id);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| stay = !ui.button(tr!("Close")).clicked());
        });
        if let Some((item, file, only_x)) = insta {
            self.inst3(&item, file, only_x, opn.replaces.clone());
            stay = false;
        }
        stay
    }

    pub fn gal(&mut self, ui: &mut Ui, imgs1: &[Picture], shown_val: &mut usize, kind: Kind, id: u64, mature: bool, abc: egui::Vec2) -> bool {
        let rect_2 = egui::Rect::from_min_size(ui.next_widget_position(), abc);
        let whole = ui.interact(rect_2, ui.scope_id().with("enlarge"), Sense::click()).on_hover_cursor(egui::CursorIcon::ZoomIn);
        self.pic3(ui, imgs1.get(*shown_val).map(|p| p.small.as_str()), mature, &Self::mature_key(kind, id), false, abc);
        let count = imgs1.len();
          whole.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Enlarge the picture")));
        if whole.has_focus() {
            let l = egui::Stroke::new(2.0, theme::TEXT);
            ui.painter().rect_stroke(rect_2, 4, l, egui::StrokeKind::Inside);
        }
        if count < 2 {
            return whole.clicked();
        }
        let s = vec2(32.0, 32.0);
        let mut cur_step = |at: egui::Pos2, sign: &str, name: &str| {
            let button = ui.put(egui::Rect::from_min_size(at, s), egui::Button::new(sign));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            button.clicked()
        };
        if cur_step(rect_2.left_bottom() + vec2(4.0, -36.0), "\u{2039}", tr!("Previous picture")) {
            *shown_val = (*shown_val + count - 1) % count;
        }
        if cur_step(rect_2.right_bottom() - vec2(36.0, 36.0), "\u{203a}", tr!("Next picture")) {
            *shown_val = (*shown_val + 1) % count;
        }
        let text = tr!("{0} of {1}", *shown_val + 1, count);
        let text = ui.painter().layout_no_wrap(text, egui::FontId::proportional(13.0), theme::TEXT);
        let plt = egui::Rect::from_center_size(rect_2.center_bottom() - vec2(0.0, 20.0), text.size() + vec2(16.0, 8.0));
        ui.painter().rect_filled(plt, theme::RADIUS, theme::RAISED);
        ui.painter().galley(plt.center() - text.size() / 2.0, text, theme::TEXT);
        whole.clicked()
    }

    pub fn bigpic(&mut self, ctx: &egui::Context, o: &mut Open) {
        let ims = match &o.details {
            Some(Ok(the_deta)) if o.large => &the_deta.images,
            _ => return,
        };
        let (count2, room) = (ims.len(), ctx.content_rect());
        let Some(picture) = ims.get(o.picture) else { return };
        let mature = o.details.as_ref().is_some_and(|d| d.as_ref().is_ok_and(|d| d.item.mature));
        let key = Self::mature_key(o.kind, o.id);
        let frame_x = egui::Frame::new().fill(theme::BG);
        let moda = egui::Modal::new(egui::Id::unique("large picture")).frame(frame_x).show(ctx, |ui| {
            let (rct, whole)   = ui.allocate_exact_size(room.size(), Sense::click());
            if mature && whole.secondary_clicked() {
                self.toggle_mature(&key);
            }
            let hidden = self.mature_hidden(mature, &key);
            let mut texture = match self.images.getbig(&picture.full, hidden) {
                Shown::Ready(_, blurred) if hidden => blurred.clone().ok_or(tr!("Loading")),
                Shown::Ready(clear, _) => Ok(clear.clone()),
                Shown::Loading => Err(tr!("Loading")),
                Shown::Failed => Err(tr!("The large picture could not be loaded")),
            };
            let note =   texture.as_ref().err().copied();

            if let (Err(_), Shown::Ready(clear, blurred)) = (&texture, self.images.get(&picture.small, hidden)) {
                texture = if hidden { blurred.clone().ok_or(tr!("Loading")) } else { Ok(clear.clone()) };
            }
            if let Ok(texture) = &texture {
                    let len1   = texture.resolution_vec2();
                let scale = (rct.width() / len1.x).min(rct.height() / len1.y);
                let scale = if note.is_none() { scale.min(2.0 / ui.ctx().pixels_per_point()) } else { scale };
                let at = egui::Rect::from_center_size(rct.center(), len1 * scale);
                egui::Image::new((texture.id(), at.size())).paint_at(ui, at);
            }
            let   plate = |ui: &Ui, at: egui::Align2, words: String| {
                 let text = ui.painter().layout_no_wrap(words.clone(), egui::FontId::proportional(13.0), theme::TEXT);
                let pl = at.align_size_within_rect(text.size() + vec2(16.0, 12.0), rct.shrink(12.0));
                ui.painter().rect_filled(pl, theme::RADIUS, theme::RAISED);
                ui.painter().galley(pl.center() - text.size() / 2.0, text, theme::TEXT);
                let a1 = ui.interact(pl, ui.scope_id().with(&words), Sense::hover());
                a1.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
            };
            if let Some(note) = note {
                plate(ui, egui::Align2::LEFT_BOTTOM, note.to_owned());
            }
            if mature {
                plate(ui, egui::Align2::CENTER_TOP, if hidden { tr!("Right-click to reveal") } else { tr!("Right-click to hide") }.to_owned());
            }
            let pl = egui::Rect::from_min_size(rct.right_top() + vec2(-48.0, 12.0), vec2(36.0, 36.0));
            let cls = ui.put(pl, egui::Button::new("\u{00d7}"));
            cls.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Close the picture")));
            let mut step = 0;
            if count2 > 1 {
                plate(ui, egui::Align2::CENTER_BOTTOM, tr!("{0} of {1}", o.picture + 1, count2));
                let mut bttn = |x: f32, sign: &str, name: &str, by: usize| {
                    let pl = egui::Rect::from_min_size(egui::pos2(x, rct.center().y - 24.0), vec2(36.0, 48.0));
                    let bttn = ui.put(pl,  egui::Button::new(sign));
                    bttn.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                    if bttn.clicked() {
                        step = by;
                    }
                };
                bttn(rct.left() + 12.0, "\u{2039}", tr!("Previous picture"), count2 - 1);
                bttn(rct.right() - 48.0, "\u{203a}", tr!("Next picture"), 1);
                let prssd = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
                if prssd(egui::Key::ArrowLeft) {
                    step = count2 - 1;
                }
                if prssd(egui::Key::ArrowRight) {
                    step = 1;
                }
            }
            o.picture = (o.picture + step) % count2;
            !whole.clicked() && !cls.clicked()
        });
        let back = ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Extra1));
        o.large = moda.inner && !moda.should_close() && !back;
        if !o.large {
            self.images.put_away();
        }

    }

    pub fn file_row(&self, ui: &mut Ui, qq: &Details, fl: &Download, rplc: bool, i: &mut Option<(Item, Download, bool)>) {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 4)).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                 ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let knd3 = qq.item.kind;
                    let (t, ready) = if self.library.hasfile(knd3, fl.id) {
                        (tr!("Installed"), false)
                    } else if self.insting(knd3, fl.id) {
                        (tr!("Installing"), false)
                    } else {
                        (if rplc { tr!("Use this instead") } else { tr!("Install") }, true)
                    };
                    if !ready {
                        ui.add_enabled(false, egui::Button::new(t));
                    } else if ui.scope(|ui| if qq.files.len() == 1 { ui.add(prim(t)) } else { ui.button(t)   }).inner.clicked() {

                        *i  = Some((qq.item.clone(), fl.clone(), qq.files.len() == 1));
                    }
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        //todo
                        let title = if fl.note.is_empty() { &fl.name } else { &fl.note };
                        ui.add(egui::Label::new(title).wrap());
                        let mut about = tr!("{0}, downloads: {1}", mb(fl.size), thous(fl.downloads));
                        if !fl.note.is_empty() {
                            about = format!("{}, {about}", fl.name);
                        }
                        if fl.added > 0 {
                            about += ", ";
                            about += &tr!("added {0}", ago(crate::store::now().saturating_sub(fl.added)));
                        }
                        ui.add(egui::Label::new(muted(about)).truncate());
                        if fl.flagged {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(tr!("GameBanana's scan has not cleared this file"))
                                        .size(13.0)
                                        .color(theme::ERROR),
                                )
                                .wrap(),
                            );
                        }
                    });
                })
            });
        });
    }
}
