use super::{Answer, App,  Msg, col1, line, muted, theme};
use crate::shortcut::{self, Place};
use crate::store::Settings;
use crate::{ingest, lang, launch, steam, update};
use eframe::egui::text::{CCursor, LayoutJob, TextFormat};
use eframe::egui::{self, Color32, FontId, RichText, Sense, Stroke, Ui, vec2};
use std::hash::{BuildHasher, RandomState};
use std::path::Path;

pub struct State {

    args: String,
    shared: usize,
    share_error: Option<String>,
}

pub struct Updater {
    pub package: update::Package,
    pub busy: bool,
    pub checked: bool,
    pub offer: Option<update::Offer>,
    pub path: Option<std::path::PathBuf>,
    pub error: Option<String>,
}

impl Default for Updater {
    fn default() -> Self {
        #[cfg(windows)]
        let package = update::Package::Windows;
        #[cfg(not(windows))]
        let package = if Path::new("/.flatpak-info").exists() || std::env::var_os("FLATPAK_ID").is_some() {
            update::Package::Flatpak
        } else if std::fs::read_to_string("/etc/os-release").is_ok_and(|s| {
            let s = s.to_ascii_lowercase();
            ["fedora", "rhel", "suse", "centos", "rocky", "alma"].iter().any(|name| s.contains(name))
        }) {
            update::Package::Rpm
        } else {
            update::Package::Deb
        };
        Self { package, busy: false, checked: false, offer: None, path: None, error: None }
    }
}

impl App {
    pub(super) fn check_update(&mut self) {
        if self.updater.busy || !self.online { return; }
        self.updater.busy = true;
        self.updater.error = None;
        self.updater.offer = None;
        self.updater.path = None;
        let package = self.updater.package;
        self.spawn(move || Msg::UpdateChecked(super::ans1(update::check(package))));
    }

    fn update_section(&mut self, ui: &mut Ui) {
        ui.label(tr!("Installed version: {0}", env!("CARGO_PKG_VERSION")));
        #[cfg(not(windows))]
        {
            let previous = self.updater.package;
            ui.add_enabled_ui(!self.updater.busy, |ui| {
                egui::ComboBox::from_id_salt("ivey-update-package")
                    .selected_text(match self.updater.package {
                        update::Package::Deb => tr!("Debian / Ubuntu (.deb)"),
                        update::Package::Rpm => tr!("Fedora / RPM (.rpm)"),
                        update::Package::Flatpak => tr!("Flatpak (.flatpak)"),
                        update::Package::Windows => tr!("Windows setup"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.updater.package, update::Package::Deb, tr!("Debian / Ubuntu (.deb)"));
                        ui.selectable_value(&mut self.updater.package, update::Package::Rpm, tr!("Fedora / RPM (.rpm)"));
                        ui.selectable_value(&mut self.updater.package, update::Package::Flatpak, tr!("Flatpak (.flatpak)"));
                    });
            });
            if previous != self.updater.package { self.check_update(); }
        }
        if ui.add_enabled(!self.updater.busy, egui::Button::new(tr!("Check for updates"))).clicked() {
            self.check_update();
        }
        if self.updater.busy { note(ui, tr!("Checking or downloading in the background…")); }
        if let Some(error) = &self.updater.error {
            ui.add(egui::Label::new(RichText::new(error).color(theme::ERROR)).wrap());
        }
        if let Some(offer) = self.updater.offer.clone() {
            ui.label(tr!("Version {0} is available", offer.version));
            if ui.button(tr!("View release details")).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(offer.page.clone()));
            }
            if self.updater.path.is_none() {
                if ui.add_enabled(!self.updater.busy, egui::Button::new(tr!("Download verified installer"))).clicked() {
                    self.updater.busy = true;
                    self.updater.error = None;
                    self.spawn(move || Msg::UpdateDownloaded(super::ans1(update::download(&offer))));
                }
            } else if let Some(path) = self.updater.path.clone() {
                ui.add(egui::Label::new(tr!("Downloaded: {0}", path.display())).wrap().selectable(true));
                #[cfg(windows)]
                {
                    note(ui, tr!("ivey will close after setup starts. Follow the setup prompts to finish updating."));
                    if ui.add_enabled(!self.updater.busy, egui::Button::new(tr!("Run setup now"))).clicked() {
                        self.updater.busy = true;
                        let offer = offer.clone();
                        self.spawn(move || Msg::UpdateStarted(super::ans1(update::handoff(&offer, &path))));
                    }
                }
                #[cfg(not(windows))]
                {
                    note(ui, match self.updater.package {
                        update::Package::Deb => tr!("Install this file with your Debian package manager (for example: sudo apt install /path/to/file.deb). Your system may require administrator approval."),
                        update::Package::Rpm => tr!("Install this file with your RPM package manager (for example: sudo dnf install /path/to/file.rpm). Your system may require administrator approval."),
                        update::Package::Flatpak => tr!("Install this file with Flatpak (for example: flatpak install --user /path/to/file.flatpak). Choose the installation scope you use."),
                        update::Package::Windows => tr!("Use the Windows setup program."),
                    });
                    if ui.button(tr!("Copy installer path")).clicked() { ui.ctx().copy_text(path.display().to_string()); }
                }
            }
            note(ui, tr!("SHA-256 checks the download against GitHub release metadata; it does not authenticate the publisher. Review the release before running an installer."));
        } else if self.updater.checked && self.updater.error.is_none() {
            note(ui, tr!("You have the latest stable version."));
        }
    }
}

impl State {
    pub fn new(sttngs2: &Settings) -> Self {
        Self { args: sttngs2.launch_args.clone(), shared: 0, share_error: None }
    }
    pub fn cntshrd(&mut self) {
        self.shared = ingest::shrdcnt();
    }
    pub fn shrd(&mut self, re: Answer<usize>) {
        self.share_error = re.err();
        self.cntshrd();
    }
}

fn sect(ui: &mut Ui, ttl: &str, foo: impl FnOnce(&mut Ui)) {
    ui.label(RichText::new(ttl).font(theme::title(18.0)));
    foo(ui);
    ui.add_space(8.0);
    line(ui);
    ui.add_space(8.0);
}

fn note(ui: &mut Ui, str1: &str) {
    ui.add(egui::Label::new(muted(str1)).wrap());
}

const VIDS: [&str; 7] =
    ["Ob_EDY9Eiis", "tE_aglWDP-I", "r58VsASyOco", "2SPBl2o7qH8", "fyvJ2wCTpas", "rwAg0klZlAA", "w-fdt6nyGyA"];

fn madeby(ui: &mut Ui) {
    let f = |strike: bool| TextFormat {
        font_id: FontId::proportional(13.0),
        color: Color32::PLACEHOLDER,
        strikethrough: Stroke::new(if strike { 1.0 } else { 0.0 }, theme::MUTED),
        ..TextFormat::default()
    };
    let mut job = LayoutJob::default();
    job.append("made with", 0.0, f(false));
    job.append("by ", 30.0, f(false));
    job.append("Alvin and the Chipmunks", 0.0, f(true));
    job.append(" Ivey developers", 0.0, f(false));
    let g = ui.painter().layout_job(job);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x, 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, "made with ivy by Ivey developers"));
    let lit = resp.hovered() || resp.has_focus();
    let at = r.left_center() - vec2(0.0, g.size().y / 2.0);
    let x = at.x + g.pos_from_cursor(CCursor::new(9)).left() - 15.0;
    ui.painter().galley(at, g, if lit { theme::TEXT } else { theme::MUTED });
    super::ivy::leaf(ui.painter(), egui::pos2(x, r.center().y + 7.0), 14.0, 0.0, theme::ACCENT, theme::LEAF_DARK);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        let n = RandomState::new().hash_one(0) as usize % VIDS.len();
        ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://youtu.be/{}", VIDS[n])));
    }
}

impl App {
    pub(super) fn cfgpage(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical().id_salt("settings").auto_shrink(false).show(ui, |ui| {
            col1(ui, |ui| {
                   sect(ui, tr!("Language"),  |ui| self.langsec(ui));
                sect(ui, tr!("Start without this window"), |ui| self.lnksec(ui));
                sect(ui, "GameBanana", |ui| self.gbsect(ui));
                sect(ui, "Discord", |ui| {

                    if ui.checkbox(&mut self.settings.discord, tr!("Show in Discord what I play")).changed() {
                        self.save_opts();
                    }
                    note(
                        ui,
                        tr!(
                            "Friends see your hero, the size of your party and whether you are in the hideout, the queue or a match. ivey reads this from the game's log, so Deadlock is started with -condebug."
                        ),
                    );
                });
                sect(ui, tr!("Deadlock API"), |ui| self.api2(ui));
                sect(ui, tr!("Catalog"), |ui| {
                    if ui.checkbox(&mut self.settings.show_mature, tr!("Show previews marked as mature")).changed() {
                        self.mature_toggled.clear();
                        self.save_opts();
                    }
                });
                sect(ui, tr!("Application updates"), |ui| self.update_section(ui));
                sect(ui, tr!("Game folder"), |ui| self.gamesect(ui));
                madeby(ui);
                ui.label(muted(format!("ivey ver {}", env!("CARGO_PKG_VERSION"))));
                ui.add_space(16.0);
            })
        });
    }

    fn gamesect(&mut self, ui: &mut Ui) {
        match &self.game {
            Ok(my_game) => ui.add(egui::Label::new(my_game.dir.display().to_string()).wrap().selectable(true)),
            Err(e) => ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap()),
        };
        self.gamebtns(ui);
        ui.horizontal(|ui| {
            if let Ok(my_game) = &self.game
                && ui.button(tr!("Open game folder")).clicked()
            {
                self.open_dir(&my_game.dir.clone());
            }
            if ui.button(tr!("Open mods folder")).clicked() {
                 self.open_dir(&crate::library::modsdir());
            }
        });

        ui.add_space(8.0);
        let label = ui.label(tr!("Extra launch options"));
        let fld1 = ui
            .add(egui::TextEdit::singleline(&mut  self.prefs.args).hint_text("-novid").desired_width(360.0))
            .labelled_by(label.id);
        if fld1.changed() {
            self.settings.launch_args = self.prefs.args.trim().to_owned();
            self.save_opts();
        }
        if self.settings.without_dmm || self.mods.dmm {
            ui.add_space(8.0);
            if ui.checkbox(&mut self.settings.without_dmm, tr!("Leave out what Deadlock Mod Manager loads")).changed() {
                self.save_opts();
            }
            note(ui, tr!("Otherwise its mods load too, and win over those of ivey."));
        }
        ui.add_space(8.0);
        let rd = self.game.is_ok() && !self.running;
        if ui.add_enabled(rd, egui::Button::new(tr!("Restore the game folder"))).clicked()
            && let Ok(my_game) = self.game.clone()
        {
            self.spawn(move || Msg::Restored(super::ans1(launch::unset(&my_game))));
        }
        note(ui, tr!("Takes ivey's changes out of the game. They come back the next time you press Play."));
    }

    pub(super) fn gamebtns(&mut self, ui:   &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(tr!("Choose folder")).clicked() {
                let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
                std::thread::spawn(move || {
                    if let Some(dir) = rfd::FileDialog::new().set_title(tr!("Choose the Deadlock folder")).pick_folder() {
                        let _ = tx.send(Msg::GameFolder(dir));
                        ctx.request_repaint();
                    }
                });
            }
            let l = if self.settings.game_dir.is_some() { tr!("Find it in Steam") } else { tr!("Search again") };
            // meh
            if ui.button(l).clicked() {
                self.settings.game_dir = None;
                self.save_opts();
                self.lfg();
            }
        });
    }

    fn lfg(&mut self) {
        self.game = super::ans1(steam::find(self.settings.game_dir.as_deref()));
           self.gmfnts();
        match &self.game {
            Ok(_) => {
                self.say(tr!("Deadlock was found"));
                self.look();
            }
            Err(e) => self.fail(e.clone()),
        }
    }


    pub(super) fn gm_chsn(&mut self, picked: &Path) {
        match steam::game_from(picked) {
            Some(dir)   => {
                if self.settings.game_dir.as_ref() != Some(&dir) {
                    self.settings.game_version = None;
                }
                self.settings.game_dir = Some(dir);
                self.save_opts();
                self.lfg();
            }
            None => self.fail(tr!("Deadlock is not in {0}", picked.display())),
        }
    }

    fn langsec(&mut self, ui: &mut Ui) {
        self.fntwant();
        let syste = tr!("Same as the system");
        let mut code = self.settings.language.clone();
        let shown = lang::ALL.iter().find(|l| Some(l.code) == code.as_deref()).map_or(syste, |l| l.name);
        let cmb = egui::ComboBox::from_id_salt("language").width(200.0).selected_text(shown).height(500.0).show_ui(ui, |ui| {
            ui.selectable_value(&mut code, None, syste);
            for language_2 in lang::ALL.iter().filter(|l| !self.font_missing || !super::ndsfallb(l.name)) {
                ui.selectable_value(&mut code, Some(language_2.code.to_owned()), language_2.name);
            }
        });
        let shown = shown.to_owned();
         cmb.response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("{}: {shown}", tr!("Language"))));
        if code != self.settings.language {
            lang::set(code.as_deref());


            self.settings.language = code;

            self.notice = None;
            self.prefs.share_error = None;
            self.browse.error = None;
            self.optimize.error = None;
            if self.game.is_err() {
                self.game = super::ans1(steam::find(self.settings.game_dir.as_deref()));
            }
            self.save_opts();
        }
        note(ui, tr!("Mod names and descriptions stay as their authors wrote them."));
    }

    fn lnksec(&mut self, ui: &mut Ui) {
        if ui.checkbox(&mut self.settings.quiet, tr!("Quiet mode")).changed() {
            self.save_opts();
        }
        note(
            ui,
            tr!(
                "Opening ivey starts Deadlock with your mods and leaves an icon in the tray. This window opens by itself only when something needs you: a mod that may be broken after an update, or a start that failed. Otherwise click the icon, or open ivey again while the game runs."
            ),
        );
        ui.add_space(8.0);
        note(ui, tr!("A shortcut loads your mods and starts Deadlock right away."));
        ui.horizontal(|ui| {
            for (pos1, lbl1) in [(Place::Desktop, tr!("Create desktop shortcut")), (Place::Menu, tr!("Add to applications menu"))]
            {
                if ui.button(lbl1).clicked() {
                    match shortcut::mk4(pos1)  {
                        Ok(pth) => self.say(tr!("Created {0}", pth.display())),
                        Err(e) => self.fail(tr!("The shortcut could not be created: {0}", format!("{e:#}"))),
                    }
                }
            }
        });
        if self.game.as_ref().is_ok_and(|gm_2| !steam::sndbx(gm_2))
            && let Ok(optn) = shortcut::lnchoptio()
        {
            ui.add_space(4.0);
            ui.label(tr!("Use Steam's own Play button"));
            note(ui, tr!("Paste this into Deadlock's launch options in Steam, and your mods load from there too."));
            ui.horizontal(|ui| {
                if ui.button(tr!("Copy")).clicked() {
                    ui.ctx().copy_text(optn.clone());
                    self.say(tr!("Copied"));
                }
                ui.add(egui::Label::new(RichText::new(optn).monospace()).truncate().selectable(true));
            });
        }
    }

    fn api2(&mut self, ui: &mut Ui) {
        if ui.checkbox(&mut self.settings.ingest, tr!("Share matches with the Deadlock API")).changed() {
            self.save_opts();
        }
        note(
            ui,
            tr!(
                "Sends the ID and replay key of matches you open in the game to deadlock-api.com, which stats sites use. If ivey isn't running, they are sent the next time it is, as long as Steam still has them."
            ),
        );
        ui.add_enabled_ui(self.settings.ingest, |ui| {
            if ui.checkbox(&mut self.settings.ingest_account, tr!("Include my Steam account number")).changed() {
                self.save_opts();
            }
        });
        note(ui, tr!("Lets the site credit the matches to you. Without it, no account is named."));
        if  self.settings.ingest {
            match &self.prefs.share_error {
                Some(e) => ui.add(egui::Label::new(RichText::new(e).color(theme::ERROR)).wrap()),
                None => ui.label(tr!("{0} matches shared so far", self.prefs.shared)),
            };
        }
    }
}
