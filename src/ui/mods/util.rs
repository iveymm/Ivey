use super::*;

pub fn desc(m: &Mod, by_hero: bool) -> String {
    let mut parts: Vec<String>   = Vec::new();
    let s = by_hero && m.hero().is_some() && heroes::bynm(&m.category) == m.hero();
    if !m.category.is_empty() && !s {
        parts.push(catnm(&m.category).to_owned());
    }
    if !m.author.is_empty() {
        parts.push(tr!("by {0}", m.author));
    }
    if parts.is_empty() {
        parts.push(tr!("Added from a file").into());
    }
    if m.paks.len() > 1 {
        parts.push(tr!("{0} of {1} files on", m.paks.iter().filter(|p| p.enabled).count(), m.paks.len()));
    }
    let zz = parts.join(", ");
    if m.note.is_empty() { zz } else { format!("{zz} ({})", m.note) }
}

pub fn repl2<'a>(m: &Mod, files: &'a [Download]) -> Option<&'a Download> {
    if let [onlyx] = files
        && (m.note.is_empty() || [&onlyx.note, &onlyx.name].contains(&&m.note))
    {
        return Some(onlyx);
    }
    let mut same3 = files.iter().filter(|f| !m.note.is_empty() && f.note == m.note);
    same3.next().filter(|_| same3.next().is_none())
}

pub fn swd(ui: &Ui) {
    let Some(point2) = ui.input(|i| i.pointer.interact_pos()).filter(|_| DragAndDrop::has_payload_of_type::<usize>(ui.ctx()))
    else {
        return;
    };
    let (view, e) = (ui.clip_rect(), 40.0);
    let abv = (view.top() + e - point2.y).clamp(0.0, e);
    let cur_below = (point2.y - view.bottom() + e).clamp(0.0, e);
    let speed = (abv - cur_below) / e * 900.0;
    if speed != 0.0 {
          ui.scroll_with_delta_animation(
            vec2(0.0, speed * ui.input(|i| i.stable_dt).min(0.05)),
            egui::style::ScrollAnimation::none(),
        );
        ui.ctx().request_repaint();
    }
}

pub fn grip(ui: &mut Ui) -> egui::Response {
    let (_, respo) = ui.allocate_exact_size(vec2(16.0, 32.0), Sense::drag());
    respo.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tr!("Drag to reorder")));
    respo.on_hover_cursor(CursorIcon::Grab)
}

pub fn sw(ui: &mut Ui, on: bool, name_2: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(36.0, 32.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, name_2));
    let trck = egui::Rect::from_center_size(r.center(), vec2(36.0, 20.0));
    let a = ui.ctx().animate_bool(resp.id, on);
    let (fill, k) = if on { (theme::ON, theme::TEXT) } else { (theme::FIELD, theme::MUTED) };
    let ln = if resp.has_focus() {
        Stroke::new(2.0, theme::TEXT)
    } else if resp.hovered() {
         Stroke::new(1.0, theme::ACCENT)
    } else {
        Stroke::new(1.0, if on { theme::ACCENT } else { theme::CONTROL_LINE })
    };
    ui.painter().rect(trck, 10,  fill, ln, egui::StrokeKind::Inside);
    let x = egui::lerp(trck.left() + 10.0..=trck.right() - 10.0, a);
    ui.painter().circle_filled(egui::pos2(x, trck.center().y), 6.0, k);
    resp
}

pub fn moremenu(ui: &mut Ui, thing: &str, items: impl FnOnce(&mut Ui)) {
    let button2 = egui::Button::new("").min_size(vec2(32.0, 32.0)).frame_when_inactive(false);
    let (rspns, _) = egui::containers::menu::MenuButton::from_button(button2).ui(ui, items);
    rspns.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, thing));
    let clr1 = if rspns.hovered() || rspns.has_focus() { theme::TEXT }  else { theme::MUTED };
    for x in [-5.0, 0.0, 5.0] {
        ui.painter().circle_filled(rspns.rect.center() + vec2(x, 0.0), 1.5, clr1);
    }
}
