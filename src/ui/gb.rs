use super::*;
use crate::oneclick::{self, Ask};
use crate::remote::{self, Pair};

pub struct Asked {
    request: u64,
    pair: Pair,
    who: Option<Answer<gamebanana::Member>>,
}

#[derive(Default)]
pub struct State {
    pair: Option<Pair>,
    error: Option<String>,
    checked: bool,
    wake: Option<mpsc::Sender<()>>,
}

impl App {
    pub fn gb_on(&mut self) {
        let (wake, rx) = mpsc::channel();
        self.gb = State { wake: Some(wake), ..State::default() };
        match remote::load() {
            Ok(p) => self.gb.pair = p,
            Err(e) => self.gb.error = Some(format!("{e:#}")),
        }
        if self.settings.links {
            self.spawn(|| Msg::Links(true, ans1(oneclick::on())));
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            loop {
                if tx.send(Msg::Queued(ans1(lists::queued()))).is_err() {
                    return;
                }
                ctx.request_repaint();
                if let Err(mpsc::RecvTimeoutError::Disconnected) = rx.recv_timeout(remote::EVERY) {
                    return;
                }
            }
        });
    }

    pub fn byurl(&mut self, txt: &str) {
        match oneclick::read(txt) {
            Some(Ask::Get(l)) => self.click(l),
            Some(Ask::Pair { member, key }) => {
                let request = self.next();
                let pair = Pair { member, key, name: String::new() };
                self.dialog = Some(Dialog::Pair(Box::new(Asked { request, pair, who: None })));
                self.spawn(move || Msg::Member(request, ans1(gamebanana::member(member))));
            }
            None => self.fail(tr!("ivey can't read this GameBanana link")),
        }
    }

    pub fn who(&mut self, r: u64, res: Answer<gamebanana::Member>) {
        if res.as_ref().is_ok_and(|m| ndsfallb(&m.name)) {
            self.fntwant();
        }
        if let Some(Dialog::Pair(a)) = &mut self.dialog
            && a.request == r
        {
            a.who = Some(res);
        }
    }

    pub fn far(&mut self, r: Answer<Option<lists::Clicked>>) {
        self.gb.error = None;
        match r {
            Ok(None) => {}
            Ok(Some(_)) if self.gb.pair.is_none() => {}
            Ok(Some(o)) => {
                self.gb.checked = true;
                self.clickdone(o, true);
            }
            Err(e) => self.gb.error = Some(e),
        }
    }

    pub fn links(&mut self, on: bool, r: Answer<()>) {
        if let Err(e) = r {
            self.settings.links = !on;
            self.fail(tr!("The links could not be changed: {0}", e));
        }
        self.save_opts();
    }

    pub fn pairwin(&mut self, ui: &mut Ui, a: &mut Asked) -> bool {
        ui.set_width(420.0);
        ui.label(RichText::new(tr!("Link this GameBanana account?")).font(theme::title(20.0)));
        match &a.who {
            None => {
                ui.label(muted(tr!("Loading from GameBanana")));
            }
            Some(Err(e)) => {
                ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap());
            }
            Some(Ok(m)) => {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    self.pic3(ui, m.pic.as_deref(), false, "", false, vec2(48.0, 48.0));
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(&m.name).font(theme::bold(18.0))).truncate());
                        ui.label(muted(tr!("Member {0}", a.pair.member)));
                    });
                });
                ui.add_space(4.0);
            }
        }
        let txt = tr!("Mods queued from this account install here by themselves. If you did not just press Pair, or this is not you, cancel.");
        ui.add(egui::Label::new(txt).wrap());
        ui.add_space(8.0);
        let mut stay = true;
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let who = a.who.as_ref().and_then(|w| w.as_ref().ok());
                if ui.add_enabled_ui(who.is_some(), |ui| ui.add(prim(tr!("Link")))).inner.clicked()
                    && let Some(m) = who
                {
                    a.pair.name = m.name.clone();
                    match remote::unpair().and_then(|()| remote::save(&a.pair)) {
                        Ok(()) => {
                            self.say(tr!("Linked to {0}", m.name));
                            self.gb.pair = Some(a.pair.clone());
                            self.poke();
                        }
                        Err(e) => self.fail(format!("{e:#}")),
                    }
                    stay = false;
                }
                stay &= !ui.button(tr!("Cancel")).clicked();
            })
        });
        stay
    }

    fn poke(&mut self) {
        self.gb.checked = false;
        self.gb.error = None;
        if let Some(w) = &self.gb.wake {
            let _ = w.send(());
        }
    }

    pub fn gbsect(&mut self, ui: &mut Ui) {
        let note = |ui: &mut Ui, s: &str| ui.add(egui::Label::new(muted(s)).wrap());
        if ui.checkbox(&mut self.settings.links, tr!("Install with one click from the site")).changed() {
            let on = self.settings.links;
            self.spawn(move || Msg::Links(on, ans1(if on { oneclick::on() } else { oneclick::off() })));
        }
        note(ui, tr!("Press the 1-click button for ivey on a mod's page, and the mod installs here."));
        let Some(name) = self.gb.pair.as_ref().map(|p| p.name.clone()) else {
            if self.settings.links {
                ui.add_space(8.0);
                ui.label(tr!("Queue mods from your phone"));
                note(
                    ui,
                    tr!(
                        "On a mod's page on this computer, press the arrow next to the 1-click button, choose Enroll & Pair, then Enroll and Pair. After that, Remote Install on any device sends mods here."
                    ),
                );
            }
            return;
        };
        ui.add_space(8.0);
        ui.add(egui::Label::new(tr!("Remote install is linked to {0}", name)).wrap());
        match &self.gb.error {
            Some(e) => ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap()),
            None if !self.gb.checked => note(ui, tr!("Checking the queue")),
            None => note(ui, tr!("While this window is open, ivey looks for new mods every 5 minutes.")),
        };
        ui.horizontal(|ui| {
            if ui.button(tr!("Check now")).clicked() {
                self.poke();
            }
            if ui.button(tr!("Unlink")).clicked() {
                match remote::unpair() {
                    Ok(()) => (self.gb.pair, self.gb.error) = (None, None),
                    Err(e) => self.fail(format!("{e:#}")),
                }
            }
        });
    }
}
