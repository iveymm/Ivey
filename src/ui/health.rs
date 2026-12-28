use super::{App, Msg, ivy, muted, quiet, theme};
use crate::library::Mod;
use crate::patch;
use eframe::egui::{self, Align, Layout, RichText, Stroke, Ui, vec2};

const NEWS: &str = "https://store.steampowered.com/news/app/1422450";

impl App {
    pub(super) fn look(&mut self) {
        let Ok(a_game)   = self.game.clone() else { return };
        if !self.online {
            return;
        }
        if self.mods.looking {
            self.mods.look_again = true;
             return;
        }
        self.mods.looking = true;
        let k = self.mods.look.as_ref().map(|lo| lo.stamp.clone());
        let x = self.library.mods.iter().flat_map(|m| &m.paks).any(|p| p.originals.is_none());
        let  mods = self.library.mods.clone();
        self.spawn(move || {
            let eq1 =  !x && k.is_some() && patch::stmp(&a_game).ok() == k;
            Msg::Looked(if eq1 { None } else { patch::look(&a_game, &mods).ok() })
        });
    }

    pub(super) fn looke(&mut self, look: Option<patch::Look>) {
        self.mods.looking = false;
        if let Some(look) = look {
            let cur_all  = self.library.mods.iter().flat_map(|m| &m.paks).all(|p| p.originals.is_none());
            if patch::acc1(&mut self.library.mods, &look.prints, false) {
                self.wrlib();
            }
            if cur_all || self.settings.game_version.is_none() {
                self.settings.game_version = Some(look.stamp.version.clone());
                self.save_opts();
            }
            let ver = Some(look.stamp.version.clone());
            let updtd = self.mods.look.replace(look).is_some_and(|old| Some(old.stamp.version) != ver);
            if updtd {
                self.chk2();
            }
        }
        if std::mem::take(&mut self.mods.look_again) {
            self.look();
        }
    }

    pub(super) fn aff(&self, m: &Mod) -> bool {
        self.mods.look.as_ref().is_some_and(|look| patch::aff(m, &look.prints))
    }

    fn aff_cnt(&self) -> usize {
        self.library.mods.iter().filter(|m| self.aff(m)).count()
    }

    fn ver_new(&self) -> bool {
        self.mods.look.as_ref().is_some_and(|lo| {
            self.settings.game_version.as_ref().is_some_and(|sn| *sn != lo.stamp.version) && !self.library.mods.is_empty()
        })
    }

    pub(super) fn upd_seen(&mut self) {
        if self.ver_new() && self.aff_cnt() == 0 {
            self.dism_upd();
        }
    }

    fn dism_upd(&mut self) {
        let Some(look) = &self.mods.look else { return };
        self.settings.game_version = Some(look.stamp.version.clone());
        if patch::acc1(&mut self.library.mods, &look.prints, true) {
            self.wrlib();
        }
        self.save_opts();
    }

    pub(super) fn hlth(&mut self, ui: &mut Ui) {
        if self.library.search.is_some() {
            self.find_pnl(ui);
        } else if self.ver_new() || self.aff_cnt() > 0 {
            self.upd2(ui);
        }
    }

    fn upd2(&mut self, ui: &mut Ui) {
        let mut t =  match self.aff_cnt() {
            0 => tr!("Mods made for the older version may have stopped working.").to_owned(),
            n => trn!(
                n,
                "It changed files that one of your mods replaces, so that mod may not work.",
                "It changed files that {0} of your mods replace, so they may not work."
            ),
        };
        let updts = self.mods.updates.len();
        t.push(' ');
        t += &match (self.mods.check, updts) {
            (super::mods::Check::Running, _) => tr!("Looking for mod updates.").to_owned(),
            (super::mods::Check::Failed, 0) => tr!("Mod updates could not be checked.").to_owned(),
            (_, 0) => tr!("No mod updates found yet.").to_owned(),
            (_, n) => trn!(n, "One mod has an update.", "{0} mods have an update."),
        };
        let hz = self.mods.check == super::mods::Check::Failed;
        let seconds1 = if hz { tr!("Try again") } else { tr!("What changed") };
        match pnl(ui, true, tr!("Deadlock was updated"), &t, &[tr!("Dismiss"), seconds1]) {
            Some(0) => self.dism_upd(),
            Some(_) if hz => self.chk2(),
            Some(_) => ui.ctx().open_url(egui::OpenUrl::new_tab(NEWS)),
            None => {}
        }
    }

    fn find_pnl(&mut self, ui: &mut Ui) {
        let Some(search) = self.library.search.clone() else { return };
        if !search.over() {
            let tmp2 = match search.strts() {
                0 | 1 => tr!("This is the last start.").to_owned(),
                n => trn!(n, "About {0} start to go.", "About {0} starts to go."),
            };
            let sspcts = search.suspects.len();
            let on = search.testing.len();
            let on = match on {
                0 => tr!("The last suspect is off").to_owned(),
                on if on == sspcts && on > 1 => trn!(on, "The only suspect is on", "All {0} suspects are on"),
                on => trn!(on, "{0} of {1} suspects is on", "{0} of {1} suspects are on", sspcts),
            };
               let t = tr!("{0}. Press Play and see whether the problem is still there. {1}", on, tmp2);
            let clckd =
                pnl(ui, false, tr!("Finding the broken mod"), &t, &[tr!("Stop"), tr!("Problem is gone"), tr!("Still there")]);
            match clckd {
                Some(0) => self.library.end_src(None),
                Some(1) => self.library.ans_find(false),
                Some(_) => self.library.ans_find(true),
                None => return,
            }
        } else if let Some(m) = search.suspects.first().and_then(|id| self.library.mods.iter().find(|m| m.id == *id)) {
            let ttl = tr!("It is probably {0}", m.name);
            let t = tr!("The problem came with this mod and went away without it. Your other mods come back on.");
            let id = m.id.clone();
            match pnl(ui, false, &ttl, t, &[tr!("Keep it on"), tr!("Turn it off")]) {
                Some(0) => self.library.end_src(None),
                Some(_) => self.library.end_src(Some(&id)),
                None => return,
            }
        } else {
            let t = tr!("The problem may be in Deadlock itself, in two mods together or in the optimization preset.");
            if pnl(ui, false, tr!("No single mod causes it"), t, &[tr!("Turn my mods back on")]).is_none() {
                return;
            }
            self.library.end_src(None);
        }
        self.savelib();
    }
}

fn pnl(ui: &mut Ui, c: bool, title: &str,   str1: &str, a_butt: &[&str]) -> Option<usize> {
    let mut clicked = None;
    let fnt = egui::TextStyle::Button.resolve(ui.style());
    let wdth = |label: &str| ui.painter().layout_no_wrap(label.to_owned(), fnt.clone(), theme::TEXT).size().x +  24.0;
    let beside: f32 = a_butt.iter().map(|b| wdth(b) +   8.0).sum::<f32>() + 8.0;
    let lf = if c { 44 } else { 16 };
    let fram = egui::Frame::new().inner_margin(egui::Margin { left: lf, right: 12, top: 8, bottom: 10 });
    let back_val = ui.painter().add(egui::Shape::Noop);
    let row = |ui: &mut Ui, clicked: &mut Option<usize>| {
        for (i, label) in a_butt.iter().enumerate() {
            let zz = *label == tr!("What changed");
            if zz && ui.add(quiet(label)).clicked() || !zz && ui.button(*label).clicked() {
                *clicked = Some(i);
            }
        }
    };
        let ws = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(egui::Label::new(RichText::new(title).font(theme::title(16.0))).wrap());
        ui.add(egui::Label::new(muted(str1)).wrap());
    };
    let response = fram.show(ui,   |ui| {
        ui.set_width(ui.available_width());
        let room = ui.available_width() - beside;
         if room < 250.0 {
            ws(ui);
            ui.add_space(4.0);
            ui.horizontal(|ui| row(ui, &mut clicked));
            return;
        }
        let msr = |str1: &str, fnt| ui.painter().layout(str1.to_owned(), fnt,   theme::TEXT, room).size().y;
        let height = msr(title, theme::title(16.0)) + 2.0 + msr(str1, egui::FontId::proportional(13.0));
        ui.allocate_ui_with_layout(vec2(ui.available_width(), height), Layout::right_to_left(Align::Center), |ui| {
            ui.set_min_height(height);
             row(ui, &mut clicked);
            ui.add_space(8.0);
            ui.with_layout(Layout::top_down(Align::Min), ws);
        });
    });
    let r = response.response.rect;
    ui.painter().set(back_val, ivy::slab(r, 6.0, theme::RAISED,  Stroke::NONE));
    if c {
        ivy::crack(ui.painter(), r);
    }
    clicked
}
