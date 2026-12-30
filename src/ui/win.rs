use super::*;

fn can_spawn_quiet(online: bool, handed_over: bool, installer_started: bool) -> bool {
    online && !handed_over && !installer_started
}

fn installer_started() -> bool {
    #[cfg(windows)]
    { crate::update::installer_started() }
    #[cfg(not(windows))]
    { false }
}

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
        if self.online {
            let _ = std::fs::remove_file(call_mark());
        }
        if can_spawn_quiet(self.online, self.handed_over, installer_started())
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

pub fn listen(tx: mpsc::Sender<Msg>, ctx: Context) -> std::io::Result<()> {
    listen_at(&call_mark(), tx, ctx)
}

fn listen_at(mark: &std::path::Path, tx: mpsc::Sender<Msg>, ctx: Context) -> std::io::Result<()> {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port().to_string();
    #[cfg(unix)]
    let mode = Some(std::os::unix::fs::PermissionsExt::from_mode(0o600));
    #[cfg(not(unix))]
    let mode = None;
    crate::gameinfo::repl(mark, port.as_bytes(), mode)?;
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(12)));
                let mut len = [0; 4];
                if stream.read_exact(&mut len).is_err() { return }
                let size = u32::from_be_bytes(len) as usize;
                if size > 8192 { return }
                let mut data = vec![0; size];
                if stream.read_exact(&mut data).is_err() { return }
                let Ok(text) = String::from_utf8(data) else { return };
                let (ack, done) = mpsc::channel();
                if tx.send(Msg::Front(text, ack)).is_err() { return }
                ctx.request_repaint();
                if done.recv_timeout(Duration::from_secs(12)).is_ok() {
                    let _ = stream.write_all(&[1]);
                }
            });
        }
    });
    Ok(())
}

pub fn call(s: &str) -> bool {
    call_at(&call_mark(), s)
}

fn call_at(mark: &std::path::Path, s: &str) -> bool {
    use std::io::{Read, Write};
    if s.len() > 8192 { return false }
    for _ in 0..100 {
        if let Ok(port) = std::fs::read_to_string(mark)
            && let Ok(port) = port.parse::<u16>()
            && let Ok(mut stream) = std::net::TcpStream::connect(("127.0.0.1", port))
        {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));
            if stream.write_all(&(s.len() as u32).to_be_bytes()).is_err()
                || stream.write_all(s.as_bytes()).is_err() { return false }
            let mut ack = [0];
            return stream.read_exact(&mut ack).is_ok() && ack == [1];
        }
        std::thread::sleep(Duration::from_millis(100));
    }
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
        let text = pb.filter(|p| !crate::oneclick::is(p)).unwrap_or_else(|| tr!("ivey is already open").into());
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
