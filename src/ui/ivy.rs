use super::theme;
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, epaint::CubicBezierShape, pos2, vec2};

const HALF: [(f32, f32); 11] = [
    (0.0, -1.0),
    (0.16,  -0.74),
    (0.20, -0.50),
    (0.42, -0.56),
    (0.74, -0.60),
    (0.66,  -0.34),
    (0.46, -0.20),
    (0.56, -0.08),
    (0.50, 0.10),
    (0.26, 0.10),
    (0.0, 0.0),
];

pub fn leaf(painter: &Painter, stalk_2: Pos2, size: f32, angle: f32, color: Color32, a_vein: Color32) {
    let (sn, cos) = angle.sin_cos();
    let at = |(x, y): (f32, f32)| stalk_2 + size * vec2(x * cos - y * sn, x * sn + y * cos);
    let m = HALF[1..HALF.len() - 1].iter().rev().map(|(x, y)| (-x, *y));
    let outline: Vec<Pos2> = HALF.into_iter().chain(m).map(at).collect();
    let mut xx = Mesh::default();
    xx.colored_vertex(at((0.0, -0.3)), color);
    outline.iter().for_each(|p| xx.colored_vertex(*p, color));
    let n = outline.len() as u32;
    (0..n).for_each(|i| xx.add_triangle(0, 1 + i, 1 + (i + 1) % n));
    painter.add(Shape::mesh(xx));
    painter.add(Shape::closed_line(outline, Stroke::new(1.0, color)));
    if size >= 12.0 {
        for tip in [(0.0, -0.86), (0.56, -0.5), (-0.56, -0.5)] {
            painter.line_segment([at((0.0, 0.0)), at(tip)], Stroke::new((size * 0.05).max(1.0), a_vein));
        }
    }
}

fn vn3(painter: &Painter, crv: [Pos2; 4], t2: u8, s: f32, seed: u8, qq: f32) {
       let [stm, light, dark] = [theme::STEM, theme::ACCENT, theme::LEAF_DARK].map(|c| c.gamma_multiply(qq));
    let shp = CubicBezierShape::from_points_stroke(crv, false, Color32::TRANSPARENT, Stroke::new(s * 0.11, stm));
    for i in 0..t2 {
        let t = (f32::from(i) + 0.6) / f32::from(t2);
        let frm = shp.sample(t);
        let the_along = shp.sample((t + 0.01).min(1.0)) - frm;
        let sd = if (i + seed) % 2 == 1 { 1.0 } else { -1.0 };
        let wbbl = 1.0 + 0.12 * (f32::from(i) * 2.4 + f32::from(seed)).sin();
        let s = s * (1.05 -  0.5 * t) * wbbl;
        let angl = the_along.angle() + (90.0 + sd * 62.0_f32).to_radians();
        let stalk = frm + s * 0.35 * vec2(angl.sin(), -angl.cos());
        painter.line_segment([frm, stalk], Stroke::new(1.3, stm));
        let (colo, vn) = if i % 3 == 0 { (dark, stm) } else { (light, dark) };
        leaf(painter, stalk, s, angl, colo, vn);
    }
    painter.add(shp);
}

pub fn on_play(pnt: &Painter, b: Rect, alv: bool) {
    let k = b.height() / 76.0;
    let at = |x: f32, y: f32| b.right_top() + k * vec2(x, y);
    let crv = [at(6.0, 80.0), at(-30.0, 62.0), at(-44.0, 16.0), at(-150.0, 8.0)];
    vn3(&pnt.with_clip_rect(b), crv, 7, 17.0 * k, 0, if alv { 1.0 } else { 0.45 });
}

pub fn inmrgn(pntr: &Painter, w: Rect, margin_tmp: f32) {
    if margin_tmp < 120.0 {
        return;
    }
    let k = (margin_tmp / 150.0).min(1.6);
    let at = |x: f32, y: f32| w.left_bottom() + k * vec2(x, y);
    vn3(pntr, [at(0.0, 0.0), at(16.0, -110.0), at(62.0, -150.0), at(44.0, -270.0)], 9, 22.0 * k, 0, 1.0);
    vn3(pntr, [at(0.0, 0.0), at(40.0, -26.0), at(70.0, -14.0), at(100.0, -34.0)], 4, 16.0 * k, 1, 1.0);
}

pub fn nopic(p: &Painter, r: Rect) {
    let len1 = (r.height() * 0.42).min(48.0);
    leaf(p, r.center() + Vec2::new(0.0, len1 * 0.45), len1, 0.0, theme::LINE, theme::PANEL);
}

pub fn slab(rect: Rect, cut: f32, fill: Color32,  s: Stroke) -> Shape {
    let (l, r, t, b) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    let points = [(l + cut, t), (r - cut, t), (r, t + cut), (r,  b - cut), (r - cut, b), (l + cut,  b), (l, b - cut), (l, t + cut)];
      Shape::convex_polygon(points.map(|(x, y)| pos2(x, y)).to_vec(), fill, s)
}

pub fn crack(pp: &Painter, slb1: Rect) {
    let pp = &pp.with_clip_rect(slb1);
    let k = slb1.height() / 56.0;
    let at = |(x, y): (f32,  f32)| slb1.left_top() + vec2(x, y * k);
    let m = [(13.0, -2.0), (20.0, 10.0), (13.0, 18.0), (24.0, 30.0), (18.0,   38.0), (26.0, 58.0)];
    pp.add(Shape::line(m.map(at).to_vec(), Stroke::new(2.0, theme::AMBER)));
    let branc = [(24.0, 30.0), (31.0, 35.0), (33.0, 42.0)];
    pp.add(Shape::line(branc.map(at).to_vec(),  Stroke::new(1.3, theme::AMBER)));
}
