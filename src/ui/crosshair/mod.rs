mod sets;

use super::optimize::clsd;
use super::{Answer, App, Msg, col1, line, muted, prim, quiet, theme};
use crate::crosshair::{self, BORDER, Crosshair, DOT, GAP, LENGTH, PART, Shared};
use eframe::egui::{self, Align, Color32, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
pub use sets::*;
use std::ops::RangeInclusive;

const SOME: usize = 30;

#[derive(Default)]
pub struct State {
    pub(super) now: Crosshair,
    saved: Option<Crosshair>,
    shared: Vec<Shared>,
    loading: bool,
    error: Option<String>,
    filter: String,
    shown: usize,
}

const BACKS: [Color32; 3] =
    [Color32::from_rgb(0x1d, 0x22, 0x2b), Color32::from_rgb(0x77, 0x6b, 0x5c), Color32::from_rgb(0xd2, 0xc7, 0xae)];

const COLORS: [[u8; 3]; 7] =
    [[255, 255, 255], [0, 255, 80], [0, 255, 255], [255, 240, 0], [255, 140, 0], [255, 40, 40], [255, 70, 220]];

fn draw(paint2: &egui::Painter, rct: Rect, c: &Crosshair,  zoom: f32) {
    let paint2 = paint2.with_clip_rect(rct.intersect(paint2.clip_rect()));
    let a_color = |[r, g, b]: [u8; 3], a1: f32| Color32::from_rgba_unmultiplied(r, g, b, (a1 * 255.0).round() as u8);
    let (fll, middle) = (a_color(c.color, c.opacity), rct.center());
    if c.width > 0.0 && c.height > 0.0 {
        let zz = c.gap + if c.still { 4.0 } else { 11.0 };
        for drctn in [vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, -1.0)] {
            let the_size = if drctn.x == 0.0 { vec2(c.width, c.height) } else { vec2(c.height, c.width) };
            let bar_x = Rect::from_center_size(middle + drctn * zz * zoom, the_size * zoom);
            paint2.rect_filled(bar_x, 0, fll);
            let brdr = Stroke::new(c.border * zoom, a_color(c.border_color, c.border_opacity));
            paint2.rect_stroke(bar_x.expand(c.border_gap * zoom), 0, brdr, StrokeKind::Outside);
        }
    }
    if c.dot > 0.0 {
        let rds = c.dot / 2.0;
        paint2.circle_filled(middle, rds * zoom, a_color(c.color, c.dot_opacity));
        let brdr = Stroke::new(c.dot_border * zoom, a_color(c.border_color, c.dot_border_opacity));
        let rds = rds + c.dot_border_gap + c.dot_border / 2.0;
        if rds > 0.0 && c.dot_border > 0.0 {
            paint2.circle_stroke(middle, rds * zoom, brdr);
        }
    }
}

impl App {
    pub(super) fn open_cross(&mut self) {
        self.view = super::View::Crosshair;
        self.crosshair.shown = SOME;
        let saved = self.game.as_ref().ok().and_then(crosshair::cur3);
        if saved.is_some() && saved != self.crosshair.saved {
            self.crosshair.now = saved.unwrap_or_default().pln4();
        }
        self.crosshair.saved = saved;
        if self.crosshair.shared.is_empty() && !self.crosshair.loading {
            self.load_xhairs(false);
        }
    }

    fn load_xhairs(&mut self, rfrsh: bool) {
        self.crosshair.loading = true;
        self.crosshair.error = None;
        self.spawn(move || Msg::Crosshairs(super::ans1(crosshair::lib4(rfrsh))));
    }

    pub(super) fn xhairs_got(&mut self, res: Answer<Vec<Shared>>) {
        self.crosshair.loading = false;
        match res {
            Ok(sh)   => {
                 if sh.iter().any(|s| super::ndsfallb(&s.name) || super::ndsfallb(&s.author)) {
                    self.fntwant();
                }
                self.crosshair.shared = sh;
            }
            Err(e) => self.crosshair.error = Some(e),
        }
    }

    fn appl_ch(&mut self) {
        let y = self.game.clone().and_then(|game| {
            clsd()?;
            super::ans1(crosshair::set1(&game, self.crosshair.now))
        });
        match y {
            Ok(()) => {
                self.crosshair.saved = Some(self.crosshair.now);
                self.say(tr!("The crosshair is set. Deadlock shows it at the next start"));
            }
            Err(e) => self.fail(e),
        }
    }

    fn rest2(&mut self) {
        match clsd().and_then(|()| super::ans1(crosshair::unset())) {
            Ok(a1)  => {
                self.crosshair.saved = self.game.as_ref().ok().and_then(crosshair::cur3);
                self.crosshair.now = self.crosshair.saved.unwrap_or_default().pln4();
                self.say(if a1 {
                    tr!("Your earlier crosshair is back")
                }  else {
                    tr!("Your earlier crosshair is back, except for what you changed in Deadlock since then")
                });
            }
            Err(e)  => self.fail(e),
        }
    }

    pub(super) fn chpstd(&mut self, t: &str) {
        match crosshair::get3(t) {
            Some(aa) => self.crosshair.now  = aa.pln4(),
            None => self.fail(tr!("There is no crosshair code in the clipboard")),
        }
    }

    pub(super) fn xhair_pg(&mut self, ui: &mut Ui) {
        let low = ui.ctx().content_rect().height() < 520.0;
        col1(ui, |ui| {
            let (a_rect, _) =  ui.allocate_exact_size(vec2(ui.available_width(), if low { 110.0 } else { 190.0 }), Sense::hover());
            let wi = a_rect.width() / BACKS.len() as f32;
            for (i, back) in BACKS.into_iter().enumerate() {
                let part = Rect::from_min_size(a_rect.min + vec2(wi * i as f32, 0.0), vec2(wi, a_rect.height()));
                ui.painter().rect_filled(part, 0, back);
                draw(ui.painter(), part, &self.crosshair.now, if low { 1.5 } else { 2.0 });
            }
            ui.horizontal(|ui| {
                let cur_chan = self.crosshair.saved != Some(self.crosshair.now);
                let apply =  |ui: &mut Ui| ui.add(prim(tr!("Use in Deadlock"))).clicked();
                if ui.add_enabled_ui(cur_chan && self.game.is_ok(), apply).inner {
                    self.appl_ch();
                }
                if ui.button(tr!("Copy code")).clicked() {
                    ui.ctx().copy_text(self.crosshair.now.code());
                    self.say(tr!("Copied. In Deadlock: Settings, Game, Reticle, Paste & apply code"));
                }
                if ui.button(tr!("Paste code")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if crosshair::hasbak() {
                        if ui.add(quiet(tr!("Restore my earlier one"))).clicked() {
                            self.rest2();
                        }
                    } else if ui.add(quiet(tr!("Reset"))).clicked() {
                        self.crosshair.now = Crosshair::default();
                    }
                });
            });
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("crosshair").auto_shrink(false).show(ui, |ui| {
            col1(ui, |ui| {
                crosssett(ui, &mut self.crosshair.now);
                ui.add_space(4.0);
                ui.add(egui::Label::new(muted(tr!("The picture is enlarged and close to what the game draws, not exact. Heroes with a crosshair of their own in Deadlock's settings keep it. If the game doesn't take the crosshair over, copy the code and paste it there."))).wrap());
                ui.add_space(8.0);
                line(ui);
                ui.add_space(8.0);
                self.shrdxhairs(ui);
                ui.add_space(16.0);
            })
        });
    }

       fn shrdxhairs(&mut self, ui: &mut Ui) {

        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("Made by other players")).font(theme::title(18.0)));
            if !self.crosshair.shared.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let fiel =
                        egui::TextEdit::singleline(&mut self.crosshair.filter).hint_text(tr!("Search")).desired_width(180.0);
                    let fiel = ui.add(fiel);
                    fiel.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Search")));
                    if fiel.changed() {
                        self.crosshair.shown = SOME;
                    }
                });
            }
        });
        if self.crosshair.loading {
            ui.label(RichText::new(tr!("Loading crosshairs")).color(theme::MUTED));
        }
        if let Some(e) = &self.crosshair.error {
            ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
            if ui.button(tr!("Try again")).clicked() {
                   self.load_xhairs(true);
            }
        }
        let q = self.crosshair.filter.trim().to_lowercase();
        let ht_2 = |s:  &&Shared| [&s.name, &s.author].iter().any(|t| t.to_lowercase().contains(&q));
        let found: Vec<&Shared> = self.crosshair.shared.iter().filter(ht_2).take(self.crosshair.shown + 1).collect();
        if found.is_empty() && !self.crosshair.shared.is_empty() {
            ui.label(muted(tr!("No crosshair matches.")));
        }
        let gap = 8.0;
        let columns = ((ui.available_width() + gap) / (100.0 + gap)).floor().max(1.0);
        let wdth_2 = ((ui.available_width() + gap) / columns - gap).floor();
        let mut chosen = None;
        for rw in found[..found.len().min(self.crosshair.shown)].chunks(columns as usize) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(gap, 2.0);
                for new_shared in rw {
                    ui.vertical(|ui| {
                        ui.set_width(wdth_2);
                        if smpl(ui, new_shared, vec2(wdth_2, 76.0), new_shared.crosshair == self.crosshair.now).clicked() {
                            chosen = Some(new_shared.crosshair);
                        }
                        ui.add(egui::Label::new(RichText::new(&new_shared.name).size(13.0)).truncate());
                        if !new_shared.author.is_empty() {
                            ui.add(egui::Label::new(muted(&new_shared.author)).truncate());
                        }
                    });

                }
            });
        }
        let more = found.len() > self.crosshair.shown;
        if let Some(chosen) = chosen {
            self.crosshair.now = chosen;
        }
        if more && ui.button(tr!("Show more")).clicked() {
            self.crosshair.shown += SOME;
        }
        if !self.crosshair.shared.is_empty() {
            ui.label(muted(tr!("From the Deadlock Mod Manager library")));
        }
    }
}
