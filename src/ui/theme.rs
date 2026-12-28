use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Theme, vec2,
};
use skrifa::MetadataProvider as _;
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x12, 0x19, 0x1a);
pub const PANEL: Color32 = Color32::from_rgb(0x19, 0x23, 0x24);
pub const RAISED: Color32 = Color32::from_rgb(0x21, 0x30, 0x31);
pub const HOVER: Color32 = Color32::from_rgb(0x2a, 0x3d, 0x3d);
pub const FIELD: Color32 = Color32::from_rgb(0x0c, 0x11, 0x12);
pub const LINE: Color32 = Color32::from_rgb(0x2f, 0x45, 0x44);
pub const CONTROL_LINE: Color32 = Color32::from_rgb(0x66, 0x85, 0x7f);
pub const TEXT: Color32 = Color32::from_rgb(0xea, 0xe3, 0xd3);
pub const MUTED: Color32 = Color32::from_rgb(0xb3, 0xad, 0x9e);
pub const PLAY: Color32 = Color32::from_rgb(0x8a, 0x33, 0x50);
pub const PLAY_HOVER: Color32 = Color32::from_rgb(0x9c, 0x3e, 0x5c);
pub const ACCENT: Color32 = Color32::from_rgb(0x8d, 0xaa, 0x45);
pub const LEAF_DARK: Color32 = Color32::from_rgb(0x5f, 0x7a, 0x34);
pub const STEM: Color32 = Color32::from_rgb(0x6a, 0x73, 0x32);
pub const ON: Color32 = Color32::from_rgb(0x4e, 0x66, 0x28);
pub const AMBER: Color32 = Color32::from_rgb(0xe0, 0xc6, 0x5c);
pub const ERROR: Color32 = Color32::from_rgb(0xf0, 0x9a, 0x86);

pub const RADIUS: u8  = 6;

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn title(s: f32) -> FontId {
    FontId::new(s,  FontFamily::Name("title".into()))
}

#[derive(Clone, Default)]
pub struct Extra {
    pub fallback: Option<Arc<FontData>>,
    pub title: Option<Arc<FontData>>,
}

pub fn fnt3(byte: Vec<u8>, y: u32) -> Option<FontData> {
    let font = skrifa::FontRef::from_index(&byte, y).ok()?;
    let letter = font.charmap().map('a')?;
    font.outline_glyphs().get(letter)?;
    let m = font.metrics(skrifa::instance::Size::unscaled(), skrifa::instance::LocationRef::default());
    if m.units_per_em == 0 || m.ascent <= 0.0 {
        return None;
    }
    Some(FontData {   index: y, ..FontData::from_owned(byte) })
}

pub fn fnts3(extra: &Extra) -> FontDefinitions {
    let mut f = FontDefinitions::empty();
    let mut add = |s: &str,  data: Arc<FontData>| f.font_data.insert(s.into(), data);
    add("regular", FontData::from_static(include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf")).into());
    add("semibold", FontData::from_static(include_bytes!("../../assets/fonts/IBMPlexSans-SemiBold.ttf")).into());
    // fix
    add("signs", FontData::from_static(include_bytes!("../../assets/fonts/signs.ttf")).into());
    for (s, font) in [("fallback", &extra.fallback), ("title", &extra.title)] {
        if let Some(font) = font {
            add(s, font.clone());
        }
    }
    for (fami, arr) in [
        (FontFamily::Proportional, &["regular", "fallback", "signs"][..]),
        (FontFamily::Monospace, &["regular", "fallback"]),
        (FontFamily::Name("semibold".into()), &["semibold",  "fallback"]),
        (FontFamily::Name("title".into()), &["title", "semibold", "fallback"]),
    ] {
        let known = arr.iter().filter(|s| f.font_data.contains_key(**s)).map(|s| (*s).to_owned()).collect();
        f.families.insert(fami, known);
    }
    f
}

pub fn inst3(ctx: &egui::Context) {
    ctx.set_fonts(fnts3(&Extra::default()));
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |s| {
        s.text_styles = [
            (TextStyle::Heading, title(20.0)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Small, FontId::proportional(13.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        //???
        s.spacing.interact_size.y = 32.0;
        s.spacing.icon_width = 18.0;
        s.spacing.icon_width_inner = 10.0;
        s.spacing.icon_spacing = 8.0;
        s.spacing.indent = 26.0;
         s.visuals.indent_has_left_vline = false;
        s.spacing.menu_margin = Margin::same(4);
        // ok
        s.interaction.selectable_labels = false;
        s.animation_time = 0.1;

        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke =  Stroke::new(1.0, LINE);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;
        v.window_corner_radius = CornerRadius::same(RADIUS);

        v.menu_corner_radius = CornerRadius::same(RADIUS);
        v.extreme_bg_color = FIELD;
        v.faint_bg_color =  RAISED;
        v.selection.bg_fill = ON;
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.hyperlink_color = ACCENT;
        v.weak_text_color = Some(MUTED);
        v.error_fg_color  = ERROR;
        for (w, fll, line) in [
            (&mut v.widgets.noninteractive, PANEL, LINE),
            (&mut v.widgets.inactive, RAISED, CONTROL_LINE),
            (&mut v.widgets.hovered, HOVER, ACCENT),
            (&mut v.widgets.active, HOVER, ACCENT),
            (&mut v.widgets.open, HOVER, ACCENT),
        ] {
            w.bg_fill = fll;
            w.weak_bg_fill = fll;
            w.bg_stroke = Stroke::new(1.0, line);
            w.fg_stroke = Stroke::new(1.0, TEXT);
            w.corner_radius = CornerRadius::same(RADIUS);
            w.expansion = 0.0;
        }
        s.spacing.scroll.fade.strength = 0.0;
    });
}
