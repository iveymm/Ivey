use super::*;

impl App {
    pub fn fls_dlg(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(i) = self.library.mods.iter().position(|m| m.id == id) else { return false };
        ui.set_width(460.0);
        ui.add(egui::Label::new(RichText::new(&self.library.mods[i].name).font(theme::bold(18.0))).wrap());
        ui.label(tr!("This download holds several files. Choose the ones to load."));
        ui.label(muted(tr!("Files that change the same things are variants: only the first one shows in the game.")));
        ui.add_space(4.0);
        let mut my_chan =  false;
        let mx = (ui.ctx().content_rect().height() - 300.0).max(120.0);
        egui::ScrollArea::vertical().max_height(mx).show(ui, |ui| {
            ui.set_width(ui.available_width());
              for pk in &mut self.library.mods[i].paks {
                my_chan |= ui.checkbox(&mut pk.enabled, pk.path.replace('/', " / ")).changed();
            }
        });
        if my_chan {
            self.savelib();
        }
        ui.add_space(8.0);
        let d = |ui:  &mut Ui| ui.add(prim(tr!("Done"))).clicked();
        !ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), d).inner).inner
    }

    pub fn renwin(&mut self, ui: &mut Ui, id: &str, name: &mut String) -> bool {
        let Some(m) = self.library.mods.iter_mut().find(|m| m.id == id) else { return false };
        ui.set_width(400.0);
        ui.label(RichText::new(tr!("Rename the mod")).font(theme::title(20.0)));
        let field_x = ui.add(egui::TextEdit::singleline(name).char_limit(120).desired_width(f32::INFINITY));
        field_x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tr!("Name")));

        let ente = field_x.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if ui.memory(|m| m.focused()).is_none() {
            let alls1 = CCursorRange::two(CCursor::new(0), CCursor::new(name.chars().count()));
            let mut s = egui::text_edit::TextEditState::load(ui.ctx(), field_x.id).unwrap_or_default();
            s.cursor.set_char_range(Some(alls1));
            s.store(ui.ctx(), field_x.id);
            field_x.request_focus();
        }
        ui.add_space(8.0);
        let (mut open, mut sv) = (true, ente);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {

                sv |=  ui.add_enabled_ui(!name.trim().is_empty(), |ui| ui.add(prim(tr!("Save")))).inner.clicked();
                open = !ui.button(tr!("Cancel")).clicked();
            })
        });
        if sv && !name.trim().is_empty() {
            if m.name != name.trim() {
                (m.name, m.renamed) = (name.trim().to_owned(), true);
                self.savelib();
            }
            open = false;
        }
        open
    }

    pub fn delwin(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(m) = self.library.mods.iter().find(|m| m.id == id) else { return false };
        ui.set_width(400.0);
        ui.add(egui::Label::new(RichText::new(tr!("Remove {0}?", m.name)).font(theme::title(20.0))).wrap());
        ui.label(tr!("Its files are deleted from ivey."));
        ui.add_space(8.0);
        let mut my_open = true;
        ui.horizontal(|ui| {

            ui.with_layout(Layout::right_to_left(Align::Center),  |ui| {
                if ui.add(prim(tr!("Remove"))).clicked() {
                    self.library.rm(id);
                     self.mods.updates.remove(id);
                    self.savelib();
                    my_open = false;
                }
                my_open &= !ui.button(tr!("Keep")).clicked();
            })
        });
        my_open
    }
}

