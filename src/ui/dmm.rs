use super::{Answer, App, Dialog, Msg, lists, mb, muted, prim, theme};
use crate::dmm::{self, Found, Import};
use eframe::egui::{self, Align, Layout, RichText, Ui};
use   std::time::Duration;

pub struct Open  {
    request: u64,
    found: Option<Answer<Found>>,
    chosen: Vec<bool>,
    sizes: Vec<u64>,
    code: String,
}

impl App  {
    pub(super) fn open_dmm(&mut self) {
        let r = self.next();
        let op = Open { request: r, found: None, chosen: Vec::new(), sizes: Vec::new(), code: String::new() };
        self.dialog = Some(Dialog::Dmm(Box::new(op)));
        let game = self.game.clone();
        self.spawn(move || Msg::Dmm(r, game.and_then(|game| super::ans1(dmm::find(&game)))));
    }

    pub(super) fn dmm_got(&mut self, request: u64, hz: Answer<Found>) {
        if let Some(Dialog::Dmm(open)) = &mut self.dialog
            && open.request == request
        {
            let prfls3 = hz.as_ref().map_or(&[][..], |f| &f.profiles);
            open.chosen = prfls3.iter().map(|p| !self.library.hasprof(&p.name, None)).collect();
            open.sizes = prfls3.iter().map(dmm::Profile::size).collect();
            open.found = Some(hz);
        }
    }

    pub(super) fn dmmwin(&mut self, ui: &mut Ui, open_val: &mut Open) -> bool {
        ui.set_width(460.0);
        ui.add(egui::Label::new(RichText::new(tr!("Import from Deadlock Mod Manager")).font(theme::title(20.0))).wrap());
        let pfs = match &open_val.found {
            None => {
                ui.label(muted(tr!("Looking for its profiles")));
                &[][..]
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
                &[]
            }


            Some(Ok(found)) if found.profiles.is_empty() => {
                ui.add(egui::Label::new(tr!("It has no profiles with mods on this computer.")).wrap());
                &[]
            }
            Some(Ok(found)) => &found.profiles[..],
        };
        if !pfs.is_empty()  {
            let text = tr!(
                "ivey copies the mods, with their order and what is on. Deadlock Mod Manager keeps its own, but they no longer load when you start the game from ivey."
            );
            ui.add(egui::Label::new(muted(text)).wrap());
            ui.add_space(4.0);
            let mx = (ui.ctx().content_rect().height() - 320.0).clamp(60.0, 320.0);


            egui::ScrollArea::vertical().max_height(mx).show(ui, |ui| {
                   ui.set_width(ui.available_width() - 12.0);
                for (new_prof, chose) in pfs.iter().zip(&mut open_val.chosen) {

                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mods = lists::mods(new_prof.mods());
                            ui.label(muted(tr!("{0}, {1} on", mods, new_prof.on())));
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                                ui.checkbox(chose, new_prof.name.as_str());
                            });
                        });
                    });
                }
            });
            let size: u64 = open_val.sizes.iter().zip(&open_val.chosen).filter(|(_, on)|  **on).map(|(size, _)| size).sum();
            ui.label(muted(if size > 0 { tr!("Takes up to {0} of disk space", mb(size)) } else { String::new() }));
        }
        ui.add_space(4.0);

        super::line(ui);
        let new_label = ui.label(tr!("Or enter the code of a profile that someone shared"));
        let mut shared = None;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {

                let code =  dmm::code(&open_val.code).map(str::to_owned);
                let look1 = ui.add_enabled(code.is_some(), egui::Button::new(tr!("Look up"))).clicked();
                let fiel = egui::TextEdit::singleline(&mut open_val.code)
                    .hint_text("profile_\u{2026}")
                    .desired_width(ui.available_width());
                let fiel = ui.add(fiel).labelled_by(new_label.id);
                if look1 || fiel.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    shared = code; //todo
                }
            })
        });
        if !open_val.code.trim().is_empty() && dmm::code(&open_val.code).is_none() {
            ui.label(muted(tr!("A code starts with profile_ and has 26 more characters.")));
        }
        if let Some(code) = shared {
            self.openshrd(code);
            return false;
        }
        ui.add_space(8.0);
        let mut kp = true;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let   sm = open_val.chosen.contains(&true);
                if !pfs.is_empty()
                    && ui.add_enabled_ui(sm && self.cansw(), |ui| ui.add(prim(tr!("Import")))).inner.clicked()
                {
                    self.impordmm(open_val);
                    kp = false;
                }


                kp &= !ui.button(if pfs.is_empty() { tr!("Close") } else { tr!("Cancel") }).clicked();
            })
        });
        // temp
        kp
    }

    fn impordmm(&mut self, opn: &Open) {
        let Some(Ok(f)) = opn.found.clone() else { return };
        let chos: Vec<usize> = (0..opn.chosen.len()).filter(|i| opn.chosen[*i]).collect();
        let (cur_job, prog) = self.gojob("Deadlock Mod Manager", None);
        if let Some(cur_job) = self.jobs.last_mut() {

            cur_job.copies = true;
        }
        let (ctx, have) = (self.ctx.clone(), self.library.mods.clone());
        self.spawn(move || {
            let wake = || ctx.request_repaint_after(Duration::from_millis(100));
            Msg::Imported(cur_job, super::ans1(dmm::imprt(&f, &chos, &have, &prog, &wake)))
        });
    }

    pub(super) fn impor(&mut self, job: u64, re: Answer<Import>) {
        self.jobs.retain(|j| j.id != job);

        match re {
            Ok(import) => self.mods.imported = Some(import),
            Err(e) if e == "cancelled" => return self.say(tr!("Nothing was imported").to_owned()),
            Err(e) => return self.fail(tr!("Nothing was imported: {0}", e)),
        }
        self.tk_impor();
    }

    pub(super) fn tk_impor(&mut self) {
        //wtf
        if !self.cansw() {
            return;
        }
        let Some(mut impor2) = self.mods.imported.take() else { return };
        impor2.profiles.iter_mut().flat_map(|(_, slts_2)| slts_2).for_each(|slot| slot.foll(&self.mods.renamed));
        let mut ids: Vec<&str> = impor2.profiles.iter().flat_map(|(_, slts_2)| slts_2).map(|s| s.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut text3  = trn!(impor2.profiles.len(), "{0} profile imported", "{0} profiles imported");
        text3 = format!("{text3}: {}", lists::mods(ids.len()));
        if impor2.left_out.is_empty() {
            self.say(text3);
        } else {
            self.fail(format!("{text3}. {}", tr!("Damaged or missing files: {0}", impor2.left_out.join(", "))));
        }
        self.library.tkover(impor2.mods, impor2.profiles, impor2.active);
        self.settings.without_dmm = true;
        self.save_opts();
        self.savelib();
        self.chk2();
    }
}
