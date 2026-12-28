use super::*;

pub fn about(server: &Server, png: Option<u32>) -> String {
    let mut arr = vec![server.map.clone(), tr!("{0} of {1} players", server.players, server.most), server.region.clone()];
    arr.extend(png.map(|ms| tr!("{0} ms", ms)));
    if server.locked {
        arr.push(tr!("with a password").into());
    }
    arr.retain(|p| !p.is_empty());
    arr.join(", ")
}

pub fn serv_row(ui: &mut Ui, srvr: &Server, ping: Option<u32>, rd:  bool, chosen: &mut Option<Server>) {
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let bttn = ui.add_enabled(rd, egui::Button::new(tr!("Join")));
            bttn.widget_info(|| {
                let n = tr!("Join {0}", srvr.name);
                egui::WidgetInfo::labeled(egui::Role::Button, rd, n)
            });
            if bttn.clicked()  {
                *chosen = Some(srvr.clone());
            }
            let kn = !srvr.map.is_empty() || srvr.most > 0;
            let layout = if kn { Layout::top_down(Align::Min) } else { Layout::left_to_right(Align::Center) };

            ui.with_layout(layout, |ui| {
                  ui.spacing_mut().item_spacing.y = 2.0;
                let n = if srvr.name.is_empty() { &srvr.address } else { &srvr.name };
                ui.add(egui::Label::new(n).truncate());
                if kn {
                    ui.add(egui::Label::new(muted(about(srvr, ping))).truncate());
                }
            });
        });
    });
    line(ui);
}
