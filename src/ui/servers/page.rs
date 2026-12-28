use super::*;

impl App {
    pub fn srvs_pg(&mut self, ui: &mut Ui) {
        if !self.servers.loading && ui.input(|i| i.focused) {
            match self.servers.asked.and_then(|t| FRESH.checked_sub(t.elapsed())) {
                Some(l) => ui.ctx().request_repaint_after(l),
                None => self.load_ser(),
            }
        }

        let mut sel = None;
        let mut reload = false;
        col1(ui, |ui| {
            ui.add(
                egui::Label::new(muted(tr!(
                    "Servers that players run with Deadworks, for modes and maps of their own. Your mods come along."
                )))
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let h = tr!("Search, or enter an address");
                let bb = ui.add(egui::TextEdit::singleline(&mut self.servers.filter).hint_text(h).desired_width(260.0));
                bb.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, h));
                ui.checkbox(&mut self.servers.busy, tr!("With players"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    reload = ui.add_enabled(!self.servers.loading, quiet(tr!("Refresh"))).clicked();
                });
            });
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("servers").auto_shrink(false).show(ui, |ui| {
            col1(ui, |ui| self.srv_lis(ui, &mut sel, &mut reload));
        });
        if reload {
            self.load_ser();
        }
        if let Some(srvr_2)   = sel {
            self.goto(srvr_2);
        }
    }

    pub fn srv_lis(&mut self, ui: &mut Ui, chosen: &mut Option<Server>, reload: &mut bool) {
        let ready = self.game.is_ok() && !self.strtng();
        let stat = &mut self.servers;
        if let Some(e) = &stat.error {
            ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
            *reload |= ui.add_enabled(!stat.loading, egui::Button::new(tr!("Try again"))).clicked();
        } else if stat.list.is_empty() {
            // hz
            let text = if stat.loading { tr!("Loading servers") } else { tr!("No servers are online right now.") };
            ui.label(RichText::new(text).color(theme::MUTED));
        }
        let xx = stat.filter.trim().to_lowercase();
        let tpd = servers::rd_addr(&stat.filter);
        if let Some(addr_tmp) = &tpd
            && !stat.list.iter().any(|s| s.address == *addr_tmp)
        {
            let server = Server { name: addr_tmp.clone(), address: addr_tmp.clone(), ..Server::default() };
            serv_row(ui, &server, None, ready, chosen);
        }
        let ht = |s: &&Server| {
            let f = match &tpd {
                Some(addr_tmp) => s.address == *addr_tmp,
                None => [&s.name, &s.map, &s.region].iter().any(|t| t.to_lowercase().contains(&xx)),
            };
            f && (tpd.is_some() || !stat.busy || s.players > 0)
        };
        let f: Vec<&Server> = stat.list.iter().filter(ht).collect();
        let a = stat.unnamed || !xx.is_empty();
        let shown2 = f.iter().filter(|s| a || s.named());

        // works
        for server in shown2.clone() {
            serv_row(ui, server, stat.pings.get(&server.address).copied(), ready, chosen);
        }
        if f.is_empty() && tpd.is_none() && !stat.list.is_empty() {
            ui.label(muted(tr!("No server matches.")));
        }
        let h = f.len() - shown2.count();
        if h > 0 {
            ui.add_space(4.0);
            if ui.button(trn!(h as u64, "Show {0} server without a name", "Show {0} servers without a name")).clicked() {
                self.servers.unnamed = true;
                self.pingservs();
            }
        }
        ui.add_space(16.0);
    }
}
