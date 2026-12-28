use super::*;

pub fn ago(scnds: u64) -> String {
    match scnds / (24 * 60 * 60) {
        0 => tr!("today").into(),
        1 => tr!("yesterday").into(),
        days_2 @ 2..=59 => trn!(days_2, "{0} day ago", "{0} days ago"),
        days_2 @ 60..=729 => trn!(days_2 / 30, "{0} month ago", "{0} months ago"),
        days_2 => trn!(days_2 / 365, "{0} year ago", "{0} years ago"),
    }
}

pub fn cmb3<T: PartialEq + Copy>(ui: &mut Ui, name: &str, widt: f32, vl: &mut T, o: &[(T, String)]) -> bool {
    if ui.available_size_before_wrap().x < widt + 32.0 {
        ui.end_row();
    }
    let b = *vl;

    let sh = o.iter().find(|(v, _)| v == vl).map_or(tr!("All"), |(_, text)| text);
    let resp_val = egui::ComboBox::from_id_salt(name)
        .width(widt)
        .height(440.0)
        .selected_text(sh)
        .show_ui(ui, |ui| {
            for (optn, text) in o {
                 ui.selectable_value(vl, *optn, text);

            }
        })
        .response;
    resp_val.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("{name}: {sh}")));
    b != *vl
}

pub fn orig4(it: &Item) -> String {
    if it.category.is_empty() { tr!("by {0}", it.author) } else { tr!("{0}, by {1}", catnm(&it.category), it.author) }
}
