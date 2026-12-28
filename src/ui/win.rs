use super::*;

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        while let Ok(a_msg) = self.rx.try_recv() {
            self.recv3(a_msg);
        }
        self.tk_impor();
        if self.starting && self.asked.is_some_and(|t| t.elapsed() > launch::COMING_UP)  {
            self.starting = false;
            let settings   = self.settings.clone();
            self.spawn(move || Msg::Late(launch::stuck(&settings)));
        }
        if self.leaving {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let dropp_2: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_owned()).collect());
        if !dropp_2.is_empty() {
            self.addfls(dropp_2);
        }
        if ctx.input(|i| i.events.contains(&egui::Event::WindowFocused(true))) {
            self.look();
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.dialog = None;
        self.queue  = None;
        self.jobs.clear();
        self.tk_impor();
        if self.online
            && !self.handed_over
            && launch::is_unfi(&self.settings)
            && let Err(e) = crate::quiet::hand3()
        {
            store::log(&format!("nobody looks after the way to the server: {e:#}"));
        }
    }
}

pub struct Message(pub String);

impl eframe::App for Message {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG).inner_margin(20)).show(ui, |ui| {
            ui.label(&self.0);
            ui.add_space(8.0);
            if ui.button(tr!("Close")).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }


}

pub fn call_mark() -> PathBuf {
    store::dir().join("call-window")
}

pub fn calld() -> Option<String> {
    let txt = std::fs::read_to_string(call_mark()).ok()?;
    std::fs::remove_file(call_mark()).ok().map(|()| txt)
}

pub fn call(s: &str) -> bool {
    if std::fs::write(call_mark(), s).is_err() {
        return false;
    }
    for _ in 0..100 {
        std::thread::sleep(Duration::from_millis(100));
        if !call_mark().exists() {
            return true;
        }
    }
    let _ = std::fs::remove_file(call_mark());
    false
}

pub fn isopen() -> bool  {
    matches!(store::try_lock("window.lock"), Ok(None))
}

pub fn open(pb: Option<String>) -> eframe::Result {
    let icon = image::load_from_memory(include_bytes!("../../assets/icon.png")).map(|i| i.into_rgba8()).unwrap_or_default();
    let vwprt = egui::ViewportBuilder::default().with_app_id("ivey").with_drag_and_drop(true).with_icon(egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    });
    let lock = store::try_lock("window.lock");
    if matches!(lock, Ok(None)) {
        if call(pb.as_deref().unwrap_or_default()) {
            return  Ok(());
        }
        let text = pb.unwrap_or_else(|| tr!("ivey is already open").into());
        let t2 = eframe::NativeOptions { viewport: vwprt.with_inner_size([440.0, 160.0]), ..Default::default() };
        return eframe::run_native(
            "ivey",
            t2,
            Box::new(|cc| {
                theme::inst3(&cc.egui_ctx);
                  if ndsfallb(&text) {
                    let fallb = sysfnt(None).map(Into::into);
                    cc.egui_ctx.set_fonts(theme::fnts3(&theme::Extra { fallback: fallb, title: None }));
                }
                Ok(Box::new(Message(text)))
            }),
        );
    }
       let t2 = eframe::NativeOptions {
        viewport: vwprt.with_inner_size([980.0, 680.0]).with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native("ivey", t2, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx, pb, true)))))
}
