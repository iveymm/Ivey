use super::*;

pub fn osa<T: Default>(r: Result<T>, f: &Path, aa: &mut Option<String>) -> T {
    r.unwrap_or_else(|e| {
        let _ = std::fs::rename(f, f.with_extension("damaged.json"));
        aa.get_or_insert(tr!("{0}. It was set aside and ivey started fresh", format!("{e:#}")));
        T::default()
    })
}

pub fn mb(bytes: u64) -> String {
    if bytes < 1_000_000 {
        tr!("{0} KB", bytes.div_ceil(1000))
    } else {
        tr!("{0} MB", format!("{:.1}", bytes as f64 / 1e6).replace('.', crate::lang::cur3().decimal))
    }
}

pub fn thous(n: u64) -> String {
    let digit3 = n.to_string();
    let mut res = String::new();
    for (i, c) in digit3.chars().enumerate() {
        if i > 0 && (digit3.len() - i).is_multiple_of(3) {
            res.push_str(crate::lang::cur3().thousands); //todo
        }
        res.push(c);
    }
    res
}

pub fn muted(text2: impl Into<String>) -> RichText {
    RichText::new(text2).size(13.0).color(theme::MUTED)
}

pub fn bigplay(ui: &mut Ui, len1: egui::Vec2, lbl: &str, fnt: f32, ready: bool) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(len1, if ready { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ready, lbl));
    let (fll, s, color) = if !ready {
        (theme::PANEL, Stroke::new(1.0, theme::LINE), theme::MUTED)
    } else if response.has_focus() {
        (theme::PLAY_HOVER, Stroke::new(2.0, theme::TEXT), theme::TEXT)
    } else if response.hovered()  {
        (theme::PLAY_HOVER, Stroke::NONE, theme::TEXT)
    } else {
        (theme::PLAY, Stroke::NONE, theme::TEXT)
    };
    ui.painter().add(ivy::slab(r.shrink(s.width / 2.0), 8.0, fll, s));
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, lbl, theme::title(fnt), color);
    ivy::on_play(ui.painter(), r, ready);
    if ready { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

pub struct Primary {
    pub text: RichText,
    pub size: egui::Vec2,
}

pub fn prim(str1: &str) -> Primary {
    Primary { text: RichText::new(str1).font(theme::bold(15.0)).color(theme::TEXT), size: egui::Vec2::ZERO }
}

impl egui::Widget for Primary {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        ui.scope(|ui| {
            let xx = &mut ui.visuals_mut().widgets;
            xx.inactive.weak_bg_fill = theme::PLAY;
            xx.inactive.bg_stroke = Stroke::NONE;
            xx.hovered.weak_bg_fill = theme::PLAY_HOVER;
            xx.hovered.bg_stroke = Stroke::NONE;
            xx.active.weak_bg_fill = theme::PLAY_HOVER;
            xx.active.bg_stroke  = Stroke::new(2.0, theme::TEXT);
            let size_val = self.size.max(vec2(0.0, 32.0));
            if size_val.x == 0.0 {
                return ui.add(egui::Button::new(self.text));
            }
            ui.add_sized(size_val, egui::Button::new(self.text))
        })
        .inner
    }
}

pub struct Quiet(pub String);

pub fn quiet(t: &str) -> Quiet {
    Quiet(t.to_owned())
}

impl egui::Widget for Quiet {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let s = ui.painter().layout_no_wrap(self.0.clone(), egui::TextStyle::Button.resolve(ui.style()), Color32::PLACEHOLDER);
         let (rc, rspns) = ui.allocate_exact_size(vec2(s.size().x, 32.0), Sense::click());
        rspns.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &self.0));
        let lt = rspns.hovered() || rspns.has_focus();
        let clr2 = if lt { theme::TEXT } else { theme::MUTED };
        let at = rc.center() - s.size() / 2.0;
        if lt {
            let y = at.y + s.size().y;
            ui.painter().hline(rc.x_range(), y, Stroke::new(if rspns.has_focus() { 2.0 } else   { 1.0 }, clr2));
        }
        ui.painter().galley(at, s, clr2);
        rspns.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

pub fn line(ui: &mut Ui) {
    let (re, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    ui.painter().hline(re.x_range(), re.center().y, Stroke::new(1.0, theme::RAISED));
}

pub fn col1<R>(ui: &mut Ui, a1: impl FnOnce(&mut Ui) -> R) -> R {
    let mut rc = ui.available_rect_before_wrap();
    let w = rc.width().min(COLUMN);

    rc.min.x += ((rc.width() - w) / 2.0).floor();
    rc.max.x = rc.min.x + w;
    ui.scope_builder(egui::UiBuilder::new().max_rect(rc), a1).inner
}
