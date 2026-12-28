use super::*;

pub fn smpl(ui: &mut Ui, shared: &Shared, size: egui::Vec2, chsn3: bool) -> egui::Response {
    let (x2, respo) = ui.allocate_exact_size(size,   Sense::click());
    respo.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chsn3, &shared.name));
    let [r, g, b] = shared.crosshair.color.map(u32::from);
    let d = r * 3 + g * 6 + b < 10 * 70;
    ui.painter().rect_filled(x2, 4, if d { BACKS[2] } else { BACKS[0] });
    draw(ui.painter(), x2, &shared.crosshair, 1.0);
     let frame = if respo.has_focus() {
        Stroke::new(2.0, theme::TEXT)
    } else if respo.hovered() || chsn3 {
        Stroke::new(2.0, theme::ACCENT)
    } else  {
        Stroke::NONE
    };
    ui.painter().rect_stroke(x2, 4, frame, StrokeKind::Inside);
    respo.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn crosssett(ui: &mut Ui, c: &mut Crosshair) {
    let mut mvs = !c.still;


    ui.columns(2, |new_colu| {
        let ui = &mut new_colu[0];
        ui.label(RichText::new(tr!("Lines")).font(theme::title(18.0)));
        sldr(ui, tr!("Length"), &mut c.height, LENGTH, 0.5);
        sldr(ui, tr!("Thickness"), &mut c.width, 0.0..=20.0, 0.5);
        sldr(ui, tr!("Gap"), &mut c.gap, GAP, 1.0);
           sldr(ui, tr!("Opacity"), &mut c.opacity, PART, 0.05);
        sldr(ui, tr!("Outline"), &mut c.border, 0.0..=10.0, 1.0);
        ui.add_enabled_ui(c.border > 0.0, |ui| {
            sldr(ui, tr!("Outline gap"), &mut c.border_gap, 0.0..=10.0, 0.5);
            sldr(ui, tr!("Outline opacity"), &mut c.border_opacity, PART,  0.05);
        });
        if ui.checkbox(&mut mvs, tr!("Spread when I move and shoot")).changed() {
            c.still = !mvs;
        }
        let ui = &mut new_colu[1];
        ui.label(RichText::new(tr!("Dot")).font(theme::title(18.0)));
        sldr(ui, tr!("Size"), &mut c.dot, *DOT.start()..=30.0, 0.5);
        sldr(ui, tr!("Opacity"), &mut c.dot_opacity, PART, 0.05);
        sldr(ui, tr!("Outline"), &mut c.dot_border, *BORDER.start()..=10.0, 1.0);
        ui.add_enabled_ui(c.dot_border > 0.0, |ui| {
            sldr(ui,  tr!("Outline gap"), &mut c.dot_border_gap, 0.0..=10.0, 0.5);
            sldr(ui, tr!("Outline opacity"), &mut c.dot_border_opacity, PART, 0.05);
        });
        cols(ui, tr!("Color"), &mut c.color, true);
        cols(ui, tr!("Outline color"), &mut c.border_color, false);
    });
}

pub const NAME: f32 = 144.0;

pub fn name(ui: &mut Ui, txt2: &str, wdth: f32) -> egui::Response {
    let (r, _) = ui.allocate_exact_size(vec2(wdth, 28.0), Sense::hover());
    let place = egui::UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center));
    ui.new_child(place).add(egui::Label::new(txt2).truncate())
}

pub fn sldr(ui: &mut Ui, text: &str, val: &mut f32, x: RangeInclusive<f32>, stp: f64) {
    ui.horizontal(|ui| {
        let label = name(ui, text, NAME);
        ui.spacing_mut().slider_width = (ui.available_width() - 76.0).max(60.0);
        ui.spacing_mut().interact_size = vec2(64.0, 28.0);
        let hz = x == PART;
        let mut sldr_2 = egui::Slider::new(val, x).step_by(stp).clamping(egui::SliderClamping::Edits).fixed_decimals(if hz {
            2
        } else {
            usize::from(stp < 1.0)
        });
        if hz {
            sldr_2 = sldr_2
                .custom_formatter(|n, _| format!("{:.0}%", n * 100.0))
                .custom_parser(|text| text.trim().trim_end_matches('%').trim().parse::<f64>().ok().map(|n| n / 100.0));
        }
        ui.add(sldr_2).labelled_by(label.id);
    });
}

pub fn cols(ui: &mut Ui, s: &str, v: &mut [u8; 3], choices: bool) {
    ui.horizontal(|ui| {
        let label = name(ui, s, (ui.available_width() - 190.0).min(NAME));
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().interact_size = vec2(26.0, 24.0);
        ui.color_edit_button_srgb(v).labelled_by(label.id);
        for clr in if choices { &COLORS[..] } else { &[] } {
            let (rect, the_resp) = ui.allocate_exact_size(vec2(18.0, 24.0), Sense::click());
            let [r, g, b] = *clr;
            the_resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, v == clr, format!("{s} #{r:02x}{g:02x}{b:02x}"))
            });
            let square = Rect::from_center_size(rect.center(), vec2(16.0, 16.0));
            ui.painter().rect_filled(square, 2, Color32::from_rgb(r, g, b));
            if the_resp.has_focus() || the_resp.hovered() || v == clr {
                let y = rect.bottom();
                ui.painter().line_segment([pos2(square.left(), y), pos2(square.right(), y)], Stroke::new(2.0, theme::TEXT));
            }

            if the_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *v = *clr;

            }
        }
    });
}

