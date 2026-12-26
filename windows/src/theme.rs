//! Neumorphic drawing primitives.
use eframe::egui::{self, epaint::Shadow, pos2, vec2, Color32, Mesh, Painter, Pos2, Rect, Rounding, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color32,
    pub hi: Color32,
    pub lo: Color32,
    pub ink: Color32,
    pub dim: Color32,
    pub track: Color32,
    pub well: Color32,
}

pub const ORANGE: Color32 = Color32::from_rgb(255, 92, 50);
pub const PEACH: Color32 = Color32::from_rgb(255, 146, 104);

impl Theme {
    pub fn new(dark: bool) -> Self {
        let c = Color32::from_rgb;
        if dark {
            Theme { dark, bg: c(38, 43, 42), hi: c(72, 80, 78), lo: c(14, 17, 16), ink: c(232, 237, 235), dim: c(139, 150, 146), track: c(60, 67, 65), well: c(33, 38, 37) }
        } else {
            Theme { dark, bg: c(223, 228, 225), hi: c(255, 255, 255), lo: c(160, 174, 168), ink: c(29, 35, 33), dim: c(108, 120, 115), track: c(204, 211, 207), well: c(206, 214, 210) }
        }
    }
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Outline of a rounded rectangle as (point, outward normal).
fn outline(r: Rect, radius: f32) -> Vec<(Pos2, Vec2)> {
    let rad = radius.min(r.width() / 2.0).min(r.height() / 2.0);
    let corners = [
        (pos2(r.max.x - rad, r.min.y + rad), -FRAC_PI_2),
        (pos2(r.max.x - rad, r.max.y - rad), 0.0),
        (pos2(r.min.x + rad, r.max.y - rad), FRAC_PI_2),
        (pos2(r.min.x + rad, r.min.y + rad), PI),
    ];
    let mut out = Vec::with_capacity(68);
    for (centre, start) in corners {
        for i in 0..=16 {
            let a = start + FRAC_PI_2 * i as f32 / 16.0;
            let n = vec2(a.cos(), a.sin());
            out.push((centre + n * rad, n));
        }
    }
    out
}

/// Rounded rectangle whose colour depends on the position.
pub fn gradient(p: &Painter, r: Rect, radius: f32, color: impl Fn(Pos2) -> Color32) {
    let pts = outline(r, radius);
    let mut m = Mesh::default();
    // concentric rings, so that the gradient stays smooth
    let steps = 8;
    let n = pts.len() as u32;
    for k in 0..steps {
        let s = 1.0 - k as f32 / steps as f32;
        for (q, _) in &pts {
            let v = r.center() + (*q - r.center()) * s;
            m.colored_vertex(v, color(v));
        }
    }
    m.colored_vertex(r.center(), color(r.center()));
    for k in 0..steps as u32 {
        for i in 0..n {
            let (a, b) = (k * n + i, k * n + (i + 1) % n);
            if k + 1 < steps as u32 {
                m.add_triangle(a, b, b + n);
                m.add_triangle(a, b + n, a + n);
            } else {
                m.add_triangle(a, b, steps as u32 * n);
            }
        }
    }
    p.add(m);
    // thin outline smooths the jagged mesh edge
    let edge = color(r.center());
    p.rect_stroke(r.shrink(0.5), Rounding::same(radius), Stroke::new(1.0_f32, alpha(edge, 0.35)));
}

pub fn drop_shadow(p: &Painter, r: Rect, radius: f32, offset: Vec2, blur: f32, color: Color32) {
    let s = Shadow { offset, blur, spread: 0.0, color };
    p.add(s.as_shape(r, Rounding::same(radius.min(r.height() / 2.0))));
}

/// A surface that sticks out of the background. `d` is its height.
pub fn raised(p: &Painter, t: &Theme, r: Rect, radius: f32, d: f32) {
    let radius = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    drop_shadow(p, r, radius, vec2(d, d * 1.2), d * 2.6, alpha(t.lo, if t.dark { 0.85 } else { 0.75 }));
    drop_shadow(p, r, radius, vec2(-d, -d), d * 2.4, alpha(t.hi, if t.dark { 0.45 } else { 0.95 }));
    let lift = mix(t.bg, t.hi, if t.dark { 0.10 } else { 0.16 });
    let fall = mix(t.bg, t.lo, 0.03);
    gradient(p, r, radius, |q| mix(lift, fall, ((q.x - r.min.x) / r.width() + (q.y - r.min.y) / r.height()) / 2.0));
}

/// Inner shadow: dark on the top-left edge and light on the bottom-right edge.
pub fn inner_shadow(p: &Painter, r: Rect, radius: f32, depth: f32, dark: Color32, light: Color32) {
    let radius = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    let pts = outline(r, radius);
    let mut m = Mesh::default();
    let layers = [(0.0, 1.0), (0.35, 0.55), (0.65, 0.2), (1.0, 0.0)];
    // the bright side stays softer than the shaded side
    let bright = light.r() > 240 && light.g() > 240;
    for (inset, strength) in layers {
        for (q, n) in &pts {
            let turn = ((n.x + n.y) * std::f32::consts::FRAC_1_SQRT_2 + 1.0) / 2.0;
            let c = mix(alpha(dark, 0.85), alpha(light, if bright { 0.6 } else { 0.8 }), turn);
            m.colored_vertex(*q - *n * depth * inset, mix(Color32::TRANSPARENT, c, strength));
        }
    }
    let n = pts.len() as u32;
    for k in 0..3u32 {
        for i in 0..n {
            let (a, b) = (k * n + i, k * n + (i + 1) % n);
            m.add_triangle(a, b, b + n);
            m.add_triangle(a, b + n, a + n);
        }
    }
    p.add(m);
}

/// A groove pressed into the surface.
pub fn pressed(p: &Painter, t: &Theme, r: Rect, radius: f32, fill: Color32, depth: f32) {
    let radius = radius.min(r.height() / 2.0).min(r.width() / 2.0);
    p.rect_filled(r, Rounding::same(radius), fill);
    inner_shadow(p, r, radius, depth, t.lo, t.hi);
}

pub fn circle(p: &Painter, t: &Theme, c: Pos2, radius: f32, d: f32) {
    raised(p, t, Rect::from_center_size(c, egui::Vec2::splat(radius * 2.0)), radius, d);
}
