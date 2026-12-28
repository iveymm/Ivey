use super::{App, Dialog, line, muted, theme};
use crate::library::Source;
use eframe::egui::{self, Align, Layout, RichText, Ui};

const LONGEST: usize  = 40;

#[derive(Default)]
pub struct Editing {
    name: String,
    rename: Option<(usize, String)>,
    delete: Option<usize>,
    focus: bool,
}

impl App {
    pub(super) fn cansw(&self) -> bool {
        self.library.search.is_none() && self.queue.is_none() && self.jobs.is_empty()
    }

    pub(super) fn profchc(&mut self, ui: &mut Ui) {
        let shw = self.library.profiles[self.library.profile].title().to_owned();
        let mut chosen = self.library.profile;
        let (mut edit, mut tmp) = (false, false);
        let enbld = self.cansw();
        ui.add_enabled_ui(enbld, |ui| {
            ui.set_max_width(180.0);
            let combo2 =
                egui::ComboBox::from_id_salt("profile").width(140.0).height(440.0).truncate().selected_text(&shw).show_ui(
                    ui,
                    |ui| {
                        ui.set_max_width(220.0);
                        for (i, prof_tmp) in self.library.profiles.iter().enumerate() {


                            ui.selectable_value(&mut chosen, i, prof_tmp.title());
                        }
                        ui.separator();
                        let label_val = if self.library.profiles.len() > 1 { tr!("Edit profiles") } else { tr!("New profile") };


                        edit  = ui.selectable_label(false, label_val).clicked();
                        tmp = ui.selectable_label(false, tr!("Import from DMM")).clicked();
                    },
                );
            combo2.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enbld, tr!("Profile: {0}", shw)));
        });
        if edit {


               self.dialog = Some(Dialog::Profiles(Editing { focus: true, ..Editing::default() }));
        }


        if tmp {
            self.open_dmm();
        }
        if chosen != self.library.profile {
            let chck2 = self.library.sw(chosen);
            self.savelib();
            if !chck2.is_empty() {
                self.fail(tr!("Check which files are on: {0}", chck2.join(", ")));
            }
        }
    }

    pub(super) fn prof_of(&mut self, wanted: &[(Source, Option<String>)]) -> Vec<Source> {
        let n = |(sourc, id): &(Source, Option<String>)| {
            let mut id = id.as_ref();
            while let Some(next) = id.and_then(|id| self.mods.renamed.get(id)) {
                id = Some(next);
            }
            let n = self.library.mods.iter().find(|m| Some(&m.id) == id).and_then(|m| m.source.as_ref());
            n.unwrap_or(sourc).clone()
        };
        let ff: Vec<Source> = wanted.iter().map(n).collect();
        let nm_2  = self.library.freename(tr!("Shared"));
        self.library.add_pro(&nm_2);
        self.library.turn_on_fls(&ff);
        self.library.putfirst(&ff);
        self.savelib();
        ff
    }

    pub(super) fn profs_win(&mut self, ui: &mut Ui, e: &mut Editing) -> bool {
        if (e.rename.is_some() || e.delete.is_some()) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
             (e.rename,  e.delete) = (None, None);
        }
        ui.set_width(460.0);

        ui.label(RichText::new(tr!("Profiles")).font(theme::title(20.0)));
        let abc = tr!("Each profile has its own mods on, in its own order. A new one starts as a copy of the one in use.");
        ui.add(egui::Label::new(muted(abc)).wrap());
        ui.add_space(4.0);
        let max = (ui.ctx().content_rect().height() - 300.0).max(100.0);
        egui::ScrollArea::vertical().max_height(max).show(ui, |ui| {
            ui.set_width(ui.available_width() - 12.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in 0..self.library.profiles.len() {
                if i >= self.library.profiles.len()  {
                    break;
                }
                ui.push_id(i, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 6)).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.prof_row(ui, e, i));
                        });
                    });
                });
                line(ui);
            }
        });
        ui.add_space(4.0);
        let mut tkn = false;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = e.name.trim().to_owned();


                tkn = self.library.hasprof(&name, None);
                let r = !name.is_empty() && !tkn && self.cansw();
                let crt = ui.add_enabled(r, egui::Button::new(tr!("Create"))).clicked();
                let field = egui::TextEdit::singleline(&mut e.name)
                    .hint_text(tr!("Name of the new profile"))
                    .char_limit(LONGEST)
                    .desired_width(ui.available_width());
                let field = ui.add(field);
                field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Name of the new profile")));
                if e.rename.is_none() && std::mem::take(&mut e.focus) {
                    field.request_focus();
                }
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (crt || enter) && r {
                    self.library.add_pro(&name);
                    self.savelib();
                    *e = Editing::default();
                }
            });
        });
        let rnmd = e.rename.as_ref().is_some_and(|(i, name)| self.library.hasprof(name.trim(), Some(*i)));
        if tkn || rnmd {
            ui.label(muted(tr!("Another profile has this name.")));
        }
        ui.add_space(8.0);
        !ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.button(tr!("Close")).clicked()).inner)
            .inner
    }

    fn prof_row(&mut self, ui: &mut Ui, edtng: &mut Editing, i: usize) {
        let title = self.library.profiles[i].title().to_owned();
        let t2 = |ui: &mut Ui, actn: &str| {
            let t2 = ui.button(actn);
            t2.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button,  true, format!("{actn} {title}")));
            t2.clicked()
        };
        if let Some((_,   tmp2)) = edtng.rename.as_mut().filter(|(of, _)| *of == i) {
            let n = tmp2.trim().to_owned();
            let ready = !n.is_empty() && !self.library.hasprof(&n, Some(i));
            let sv = ui.add_enabled(ready, egui::Button::new(tr!("Save"))).clicked();
            let cancel = ui.button(tr!("Cancel")).clicked();
            let field = egui::TextEdit::singleline(tmp2).char_limit(LONGEST).desired_width(ui.available_width());
            let field = ui.add(field);
            field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Name")));
            let enter =  field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if std::mem::take(&mut edtng.focus) {
                field.request_focus();
            }
            if (sv || enter) && ready {
                self.library.renprof(i, &n);
                self.savelib();
            }
            if cancel || ((sv || enter) && ready) {
                edtng.rename = None;
            }
            return;
        }
        if edtng.delete == Some(i) {
            if ui.button(tr!("Cancel")).clicked() {
                edtng.delete  = None;
            } else if t2(ui, tr!("Delete")) {
                self.library.rm_prof(i);
                self.savelib();
                edtng.delete = None;
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(tr!("Delete {0}?", title)).truncate());
            });
            return;
        }
        let used = i == self.library.profile;
        if !used && t2(ui, tr!("Delete")) {
            (edtng.delete, edtng.rename) = (Some(i), None);
        }
        if t2(ui, tr!("Rename")) {
            (edtng.delete, edtng.rename, edtng.focus) = (None, Some((i, title.clone())), true);
        }
        if used {
            ui.label(muted(tr!("In use")));
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.add(egui::Label::new(format!("{title} ({})", super::lists::mods(self.library.cnt_on(i)))).truncate());
        });
    }
}
