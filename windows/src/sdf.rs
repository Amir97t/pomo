//! Soft "liquid" shapes: rounded boxes melted together and shaded into a texture.
use crate::theme::{mix, Theme};
use eframe::egui::{Color32, ColorImage, Pos2, Rect};

pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

fn distance(shapes: &[Shape], x: f32, y: f32, k: f32) -> f32 {
    let mut d = 1e5_f32;
    for s in shapes {
        let c = s.rect.center();
        let r = s.radius.min(s.rect.width() / 2.0).min(s.rect.height() / 2.0);
        let qx = (x - c.x).abs() - s.rect.width() / 2.0 + r;
        let qy = (y - c.y).abs() - s.rect.height() / 2.0 + r;
        let b = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
        let h = (k - (d - b).abs()).max(0.0) / k.max(0.001);
        d = d.min(b) - h * h * k * 0.25;
    }
    d
}

/// `area` and the shapes are in design units; `res` is pixels per design unit.
pub fn render(t: &Theme, shapes: &[Shape], area: Rect, res: f32, k: f32, depth: f32) -> ColorImage {
    let w = (area.width() * res).ceil() as usize;
    let h = (area.height() * res).ceil() as usize;
    let mut img = ColorImage::new([w, h], Color32::TRANSPARENT);
    let soft = depth * 2.0;
    for j in 0..h {
        for i in 0..w {
            let q = Pos2::new(area.min.x + i as f32 / res, area.min.y + j as f32 / res);
            let d = distance(shapes, q.x, q.y, k);
            let fall = |d: f32| (1.0 - (d + soft) / (soft * 2.0)).clamp(0.0, 1.0).powi(2);
            let dark = fall(distance(shapes, q.x - depth, q.y - depth * 1.2, k)) * 0.75;
            let light = fall(distance(shapes, q.x + depth, q.y + depth, k)) * if t.dark { 0.45 } else { 0.95 };
            let mut c = mix(t.bg, t.lo, dark);
            c = mix(c, t.hi, light);
            let inside = (0.5 - d * res).clamp(0.0, 1.0);
            c = mix(c, mix(t.bg, t.hi, 0.08), inside);
            // away from every shadow the texture stays transparent
            let cover = (dark + light).max(inside).min(1.0) * 8.0;
            img.pixels[j * w + i] = mix(Color32::TRANSPARENT, c, cover);
        }
    }
    img
}
