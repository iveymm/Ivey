use super::*;

impl App {
    pub fn topbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            let title = match self.view {
                View::Home => "ivey",
                View::Browse => tr!("Browse mods"),
                View::Optimize => tr!("Optimization"),
                View::Crosshair => tr!("Crosshair"),
                View::Servers => tr!("Servers"),
                View::Settings => tr!("Settings"),
            };
            if self.view != View::Home {
                if ui.add(quiet(&format!("\u{2039} {}", tr!("Back")))).clicked() {
                    self.gohome();
                }
                ui.add_space(8.0);
            } else {
                let (r, _) = ui.allocate_exact_size(vec2(24.0, 18.0), Sense::hover());
                ivy::leaf(ui.painter(), r.center() + vec2(0.0, 7.0), 16.0, 0.0, theme::ACCENT, theme::LEAF_DARK);
            }
            ui.heading(title);
            if self.updater.offer.is_some() && self.view != View::Settings
                && ui.button(tr!("Update available")).clicked()
            {
                self.view = View::Settings;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.view != View::Home {
                    self.play2(ui, vec2(96.0, 32.0), 15.0);
                } else if ui.add(quiet(tr!("Settings"))).clicked() {
                    self.view = View::Settings;
                    self.prefs.cntshrd();
                }
            });
        });
    }

    pub fn gohome(&mut self) {
        self.view = View::Home;
    }

    pub fn strtng(&self) -> bool {
        self.starting
    }

    pub fn canplay(&self) -> bool {
        self.game.is_ok() && !self.strtng() && !self.running
    }

    pub fn play2(&mut self, ui: &mut Ui, sz: egui::Vec2, font: f32) {
        if self.strtng()  {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
        let t = match (self.running, self.strtng()) {
            (true, _) if sz.x > 200.0 => tr!("Deadlock is running"),
            (true, _) => tr!("Running"),
            (_,  true) => tr!("Starting"),
            _ => tr!("Play"),
        };
        if sz.y > 40.0 {
            if bigplay(ui, sz, t, font,  self.canplay()).clicked() && self.canplay() {
                 self.play(true);
            }
            return;
        }
        let foo = RichText::new(t).font(theme::title(font));
         if !self.canplay() {
            let button = egui::Button::new(foo.color(theme::MUTED)).sense(Sense::hover()).fill(theme::PANEL);
            let button = ui.add_sized(sz, button.stroke(Stroke::new(1.0, theme::LINE)));
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, false, t));
        } else if ui.add(Primary { text: foo.color(theme::TEXT), size: sz }).clicked() {
            self.play(true);
        }
    }

    pub fn botto2(&mut self, ui: &mut Ui) {
        for job in &self.jobs {
            ui.horizontal(|ui| {
                let done = job.progress.done.load(Ordering::Relaxed);
                let total_2 = job.progress.total.load(Ordering::Relaxed);
                let st = if job.copies && total_2 > 0 {
                    tr!("{0}% of {1}", done * 100 / total_2, mb(total_2))
                } else if job.copies {
                    tr!("Reading").to_owned()
                } else if job.file.is_none() || (total_2 > 0 && done >= total_2) {
                    tr!("Unpacking").to_owned()
                } else if let Some(my_perc) = (done * 100).checked_div(total_2) {

                    tr!("{0}% of {1}", my_perc, mb(total_2))
                } else {
                    tr!("Connecting").to_owned()
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if (job.file.is_some() || job.copies) && ui.button(tr!("Cancel")).clicked() {
                        job.progress.cancelled.store(true, Ordering::Relaxed);
                    }
                    ui.label(RichText::new(st).color(theme::MUTED));
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let waiting = self.queue.as_ref().filter(|q| q.job == job.id).map_or(0, lists::Queue::wait1);
                        let text = if waiting > 0 {
                            tr!("Installing {0}, {1} more after it", job.name, waiting)
                        } else {
                            tr!("Installing {0}", job.name)
                        };
                        ui.add(egui::Label::new(text).truncate());
                    });
                });
            });
        }
        let mut dismi =  false;
        if let Some(ntc) = &mut self.notice {
            let qq = ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let t2 = ui.button(tr!("Dismiss"));
                    dismi = t2.clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let c = if ntc.error { theme::ERROR } else { theme::TEXT };
                        ui.add(egui::Label::new(RichText::new(&ntc.text).color(c)).wrap().selectable(true));
                    });
                    t2.has_focus()
                })
                .inner
            });

            let hld_2 = ui.rect_contains_pointer(qq.response.rect.expand2(vec2(16.0, 12.0)));
            if hld_2 || qq.inner {
                ntc.since = Instant::now();
            }
        }


        if dismi {
            self.notice = None;
        }
    }
}
