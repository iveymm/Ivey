use super::{Answer, App, Msg, col1, line, muted, theme};
use crate::perf::{self, Active, Preset};
use eframe::egui::{self, RichText,  Ui};

#[derive(Default)]
pub struct State {
    pub presets: Vec<Preset>,
    loading: bool,
    pub error: Option<String>,
}

fn tier(id: &str) -> &str {
    match id {
        "balanced" => tr!("Balanced"),
        "pretty" => tr!("Keeps the looks"),
        "sweaty" => tr!("High frame rate"),
        "potato" => tr!("For weak computers"),
        _ => tr!("Other"),
    }
}

impl App {
    pub(super) fn opt_opnd(&mut self) {
        if self.optimize.presets.is_empty() && !self.optimize.loading {
            self.loadprsts(false);
        }
    }

    fn loadprsts(&mut self, refres: bool) {
        self.optimize.loading = true;
        self.optimize.error =  None;
        self.spawn(move || Msg::Presets(super::ans1(perf::catal(refres))));
    }

    pub(super) fn prsts_don(&mut self, result: Answer<Vec<Preset>>) {
        self.optimize.loading = false;
        match result {
            Ok(pres) => {
                let nwr = self.active.preset.as_ref().and_then(|o| pres.iter().find(|p| p.id == o.id && *p != o)).cloned();
                 self.optimize.presets = pres;
                if let Some(x2) = nwr {
                    self.chs(Some(x2));
                }
            }
            Err(e) => self.optimize.error = Some(e),
        }
    }

    fn chs(&mut self, preset: Option<Preset>) {
        let tmp = preset.as_ref().map(|p| &p.id) == self.active.preset.as_ref().map(|p| &p.id);
        let (vw, engn) = (tmp && self.active.view, tmp && self.active.engine);
        self.active = Active { preset, view: vw, engine: engn };
        self.save_activ();
    }

    fn save_activ(&mut self) {
        if self.online
            && let Err(e) = self.active.save()
        {
            self.fail(format!("{e:#}"));
        }
    }

    pub(super) fn opt_pg(&mut self, ui: &mut Ui) {
        let mut rtr = false;
        col1(ui, |ui| {
            ui.label(tr!("Presets trade looks for a higher frame rate. A change applies the next time you press Play."));
            ui.add_space(4.0);
            if self.optimize.loading {
                ui.label(RichText::new(tr!("Loading presets")).color(theme::MUTED));
            }
            if let Some(e) = &self.optimize.error {
                ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
                rtr = ui.button(tr!("Try again")).clicked();
            }
        });
        if rtr {
            self.loadprsts(true);
        }
        let mut ps = self.optimize.presets.clone();
        if let Some(cur_active) = &self.active.preset
            && ps.iter().all(|p| p.id != cur_active.id)
        {
            ps.insert(0, cur_active.clone());


        }
        egui::ScrollArea::vertical().id_salt("optimize").auto_shrink(false).show(ui, |ui| {
            col1(ui, |ui| {
                if ui.radio(self.active.preset.is_none(), RichText::new(tr!("Off")).font(theme::bold(15.0))).clicked() {
                    self.chs(None);
                }
                line(ui);

                for pr in &ps {
                    ui.push_id(&pr.id, |ui| self.prstrow(ui, pr));
                    line(ui);
                }
                if perf::has_vid_bak() {
                    if ui.button(tr!("Restore my graphics options")).clicked() {
                        let crrnt  = self.game.as_ref().ok().and_then(perf::vid2);
                        match clsd().and_then(|()| super::ans1(perf::restvid(crrnt.as_deref()))) {
                            Ok(()) => self.say(tr!("Your graphics options are back")),
                            Err(e) => self.fail(e),
                        }
                    }
                    ui.add_space(8.0);
                }
                ui.label(muted(tr!("From the Deadlock Mod Manager catalog")));
                ui.add_space(16.0);
            })
        });
    }

    fn prstrow(&mut self, ui: &mut Ui, pr: &Preset) {
        let s = self.active.preset.as_ref().is_some_and(|p| p.id == pr.id);
        let title = if pr.recommended { tr!("{0} (recommended)", pr.name) } else { pr.name.clone() };
        ui.spacing_mut().item_spacing.y = 4.0;
        if ui.radio(s, RichText::new(title).font(theme::bold(15.0))).clicked() && !s {
            self.chs(Some(pr.clone()));
        }
        ui.indent("about", |ui| {
            ui.label(muted(tr!("{0}, by {1}", tier(&pr.tier), pr.author)));
            if s {

                ui.add_space(4.0);
                ui.add(egui::Label::new(&pr.text).wrap());
                if let Some(url3) = &pr.url {
                    ui.hyperlink_to(tr!("View source"), url3);
                }
                self.prst_opti(ui, pr);
            }
        });
    }

    fn prst_opti(&mut self, ui: &mut Ui, ps: &Preset) {
        if !ps.view.is_empty() {
            ui.add_space(4.0);
            let label3 = trn!(ps.view.len(), "Also change {0} view setting", "Also change {0} view settings");
            if ui.checkbox(&mut self.active.view, label3).changed() {
                self.save_activ();
            }
            ui.add(
                egui::Label::new(muted(tr!(
                    "The shape of the picture, the camera, and which glows and names you see. Leave this off to keep Deadlock's own view."
                )))
                .wrap(),
            );
        }
        if !ps.engine.is_empty() {
            ui.add_space(4.0);
            let label3 = trn!(ps.engine.len(), "Also change {0} engine setting", "Also change {0} engine settings");
            if ui.checkbox(&mut self.active.engine, label3).changed() {
                self.save_activ();
            }
            ui.add(
                egui::Label::new(muted(tr!(
                    "Deadlock can refuse matchmaking while these are changed. Leave this off to play online."
                )))
                .wrap(),
            );
        }
        if !ps.video.is_empty() {
            ui.add_space(4.0);
            if ui.button(tr!("Apply matching graphics options")).clicked() {
                self.set1vid(ps);
            }
            ui.add(egui::Label::new(muted(tr!("Changes the options in the game's video menu once. Resolution and window mode stay, and your current options are kept so you can restore them."))).wrap());
        }
    }

    fn set1vid(&mut self, pr: &Preset) {
        let path = match &self.game {
            Ok(g) => perf::vid2(g)
                .ok_or_else(|| tr!("Start Deadlock once first, so that it saves its graphics options").to_owned()),
            Err(e) => Err(e.clone()),
        };
        match path.and_then(|path| clsd().and_then(|()| super::ans1(perf::set1vid(&path, &pr.video)))) {
            Ok(()) => self.say(tr!("Graphics options applied")),
            Err(e) => self.fail(e),
        }
    }
}

pub(super) fn clsd() -> Answer<()> {

    if crate::steam::on14()  { Err(tr!("Close Deadlock first").into()) } else { Ok(()) }
}

