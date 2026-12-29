mod click;
mod sort;
use super::{Answer, App, Dialog, Msg, muted, ndsfallb, prim, theme};
use crate::gamebanana::{self, Download, Item, Link};
use crate::library::Source;
use eframe::egui::{self, Align, Layout, RichText, Ui};
pub use click::*;
pub use sort::*;
use std::collections::VecDeque;

const MOST: usize = 100;

#[derive(Debug, Clone)]
pub struct Task {
    pub item: Item,
    pub file: Download,
    pub only_file: bool,
    pub replaces: Option<String>,
    pub choice: Vec<String>,
}

#[derive(Default)]
pub struct Queue {

    left: VecDeque<Task>,
    pub job: u64,
    pub choice: Vec<String>,
    updating: bool,
    done: usize,
    pub failed: Vec<String>,
    pub to_check: Vec<String>,
    order: Vec<Source>,
    unclear: usize,
}

impl Queue {
     pub fn wait1(&self) -> usize {
        self.left.len()
    }

    pub fn frgt(&mut self, id: &str) {
        self.left.retain(|task| task.replaces.as_deref() != Some(id));
    }
}

pub struct Pasted {
    request: u64,
    count: Option<usize>,
    found: Option<Found>,
}

#[derive(Debug, Default)]
pub struct Found  {
    tasks: Vec<Task>,
    installed: usize,

    order: Vec<(Source, Option<String>)>,
    left_out: Vec<(String, String)>,
    problem: Option<String>,
}

impl App {
    pub(super) fn runq(&mut self, tsks: Vec<Task>, updat2: bool, unclr: usize) {
        self.queue = Some(Queue { left: tsks.into(), updating: updat2, unclear: unclr, ..Queue::default() });
        self.next_q();
    }

    fn next_q(&mut self) {
        while let Some(taskx) = self.queue.as_mut().and_then(|q| q.left.pop_front()) {
            let removed = taskx.replaces.as_ref().is_some_and(|id| self.library.mods.iter().all(|m| m.id != *id));
            if removed || self.library.hasfile(taskx.item.kind, taskx.file.id) {
                continue;
            }
            if let Some(job) = self.inst3(&taskx.item, taskx.file, taskx.only_file, taskx.replaces) {
                if let Some(queues1) = &mut self.queue {
                    (queues1.job, queues1.choice) = (job, taskx.choice);

                }
                return;
            }
        }
        let Some(mut queues1) = self.queue.take() else { return };
        if !queues1.order.is_empty() {
            self.library.putfirst(&queues1.order);
            self.savelib();
        }
        let mut text3 = if queues1.updating {
            trn!(queues1.done, "{0} mod updated", "{0} mods updated")
        } else {
            trn!(queues1.done, "{0} mod installed", "{0} mods installed")
        };
        if queues1.unclear > 0 {
            text3  += ". ";
            text3 += &trn!(queues1.unclear, "One needs you to choose a file", "{0} need you to choose a file");
        }
        if !queues1.to_check.is_empty() {
            text3 += ". ";
            text3 += &tr!("Check which files are on: {0}", queues1.to_check.join(", "));
        }

        if queues1.failed.is_empty() && queues1.to_check.is_empty() {
            self.say(text3);
        } else {
            queues1.failed.insert(0, text3);
            self.fail(queues1.failed.join(". "));
        }
    }

    pub(super) fn q_step(&mut self, rslt: Result<(), String>, cancelled: bool) {
        let Some(q2) = self.queue.as_mut() else { return };
        if cancelled {
            q2.left.clear();
        }
        match rslt {
            Ok(()) => q2.done += 1,
            Err(_) if cancelled => {}
            Err(e) => q2.failed.push(e),
        }
        self.next_q();
    }

    //???
    pub(super) fn copylist(&mut self) {
        let on = self.library.mods.iter().filter(|m| m.enabled);
        let ls: Vec<String> = on
            .clone()
            .filter_map(|m| {
                let x1 = m.source.as_ref()?;
                let link = Link { kind: x1.kind, id: x1.id, file: Some(x1.file).filter(|file| *file > 0) };
                Some(format!("{}: {}", m.name, link.addr()))
            })
            .collect();
        let missing = on.count() - ls.len();
        if ls.is_empty() {
            return self.fail(tr!("None of the mods that are on come from GameBanana, so there is nothing to share"));
        }
         let mut text = tr!("Copied {0}. Paste it into another ivey to install the same mods", mods(ls.len()));
         if missing > 0 {
            text += ". ";
            text += &tr!("Left out, because it was added from a file: {0}", mods(missing));
        }
        self.ctx.copy_text(ls.join("\n"));
        self.say(text);
    }

    pub(super) fn pstd(&mut self, text: &str) -> bool {
        if let Some(cd) = crate::dmm::code(text) {
            self.openshrd(cd.to_owned());
            return true;
        }
        let mut l = gamebanana::lnks4(text);
        match l[..] {
            [] => return false,
            [link1] if link1.file.is_none() => {
                self.opendet(link1.kind, link1.id, None);
                return true;
            }
            _ => {}
        }
        let drppd = l.len().saturating_sub(MOST);
        l.truncate(MOST);
        let rq = self.next();
        self.dialog = Some(Dialog::List(Box::new(Pasted { request: rq, count: Some(l.len()), found: None })));
        let inst = self.insted();
        self.spawn(move || {
            let l = l.into_iter().map(|link1| (link1, Vec::new())).collect();
            Msg::List(rq, lookup(l, drppd, &inst))
        });
        true
    }

    fn insted(&self) -> Vec<(String, Source)> {
        self.library.mods.iter().filter_map(|m| Some((m.id.clone(), m.source.clone()?))).collect()
    }

    pub(super) fn openshrd(&mut self, code1: String) {
        let r = self.next();
        self.dialog = Some(Dialog::List(Box::new(Pasted { request: r, count: None, found: None })));
        let instlld = self.insted();
        self.spawn(move || {
            let (mut wante_2, uk) = match super::ans1(crate::dmm::shrd(&code1)) {
                Ok(shared2) => shared2,
                Err(e) => return  Msg::List(r, Found { problem: Some(e), ..Found::default() }),
            };
            let drppd = wante_2.len().saturating_sub(MOST);
            wante_2.truncate(MOST);
            let mut fnd = lookup(wante_2.into_iter().map(|w| (w.link, w.files)).collect(), drppd, &instlld);
            if uk > 0 {
                fnd.left_out.push((mods(uk), tr!("not from GameBanana, so only the one who shared it has it").into()));
            }
            Msg::List(r, fnd)
        });
    }

    pub(super) fn listgot(&mut self, reques: u64, fnd: Found) {
        if fnd.tasks.iter().any(|t| ndsfallb(&t.item.name)) {
            self.fntwant();
        }
        if let Some(Dialog::List(open)) = &mut self.dialog
            && open.request == reques
        {

            open.found = Some(fnd);
        }
    }

    pub(super) fn list_win(&mut self, ui: &mut Ui, op: &Pasted) -> bool {
        ui.set_width(460.0);
        let mut stay = true;
        let tasks1 = op.found.as_ref().map_or(&[][..], |f| &f.tasks);
        let titlex = match &op.found {
            None => op.count.map_or_else(|| tr!("Looking up the profile").to_owned(), |n| tr!("Looking up {0}", mods(n))),
            Some(_) if tasks1.is_empty() => tr!("Nothing to install").to_owned(),
            Some(_) => tr!("Install {0}?", mods(tasks1.len())),
        };
        ui.add(egui::Label::new(RichText::new(titlex).font(theme::title(20.0))).wrap());
        if let Some(fnd2) = &op.found {
            if let Some(problem) = &fnd2.problem {
                ui.add(egui::Label::new(problem).wrap());
            }
            if fnd2.installed > 0 {
                ui.label(muted(tr!("Already installed: {0}", mods(fnd2.installed))));
            }
            let mx = (ui.ctx().content_rect().height() - 220.0).clamp(80.0, 360.0);
            egui::ScrollArea::vertical().max_height(mx).show(ui, |ui| {
                ui.set_width(ui.available_width() - 12.0);
                for cur_task in tasks1 {
                    ui.add(egui::Label::new(&cur_task.item.name).truncate());
                }
                for (nm, wh) in &fnd2.left_out {
                    ui.add(egui::Label::new(muted(format!("{nm}: {wh}"))).wrap());
                }
            });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {


                let ready = self.queue.is_none();
                let mut inst_x = false;
                if !tasks1.is_empty() {
                    inst_x = ui.add_enabled_ui(ready, |ui| ui.add(prim(tr!("Install")))).inner.clicked();
                }
                let s = op.found.as_ref().filter(|f| !f.order.is_empty());
                if let Some(fnd2) = s
                    && ui.add_enabled(self.cansw(), egui::Button::new(tr!("Make a new profile"))).clicked()
                {
                    let files = self.prof_of(&fnd2.order);
                    if !tasks1.is_empty() {
                        self.runq(tasks1.iter().rev().cloned().collect(), false, 0);
                        if let Some(queue) = &mut self.queue {
                            queue.order = files;
                        }
                    }
                    stay = false;
                }
                if inst_x {
                    self.runq(tasks1.iter().rev().cloned().collect(), false, 0);
                    stay = false;
                }
                stay &=  !ui.button(if op.found.is_none() { tr!("Cancel") } else { tr!("Close") }).clicked();
            })
        });
        stay
    }
}
