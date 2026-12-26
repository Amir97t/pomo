//! The screen, laid out in the coordinates of the reference video (580 x 1140 units).
use crate::sdf::{self, Shape};
use crate::theme::{self, alpha, mix, Theme, ORANGE, PEACH};
use crate::{sound::Cmd, App, NAMES, TRACKS};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Painter, Pos2, Rect, Rounding, Sense, Shape as Draw, Stroke};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const INTRO: f32 = 1.3;
const ORIGIN: Pos2 = Pos2::new(70.0, 66.0);
const SIZE: egui::Vec2 = egui::Vec2::new(580.0, 1148.0);
const BAR: f32 = 34.0;

/// Converts design units to screen points.
struct Canvas<'a> {
    ui: &'a mut egui::Ui,
    t: Theme,
    s: f32,
    off: egui::Vec2,
    /// opacity of texts and icons (fades in after the intro)
    fade: f32,
}

impl Canvas<'_> {
    fn p(&self) -> Painter {
        self.ui.painter().clone()
    }
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        pos2(x * self.s + self.off.x, y * self.s + self.off.y)
    }
    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.pt(x, y), self.pt(x + w, y + h))
    }
    fn text(&self, x: f32, y: f32, align: Align2, text: &str, size: f32, medium: bool, color: Color32) {
        // small labels are enlarged the most
        let size = if size < 15.0 { size * 1.35 } else if size < 24.0 { size * 1.18 } else { size * 1.05 };
        let family = FontFamily::Name(if medium { "medium" } else { "regular" }.into());
        let font = FontId::new(size * self.s, family);
        self.p().text(self.pt(x, y), align, text, font, color.gamma_multiply(self.fade));
    }
    fn line(&self, a: (f32, f32), b: (f32, f32), w: f32, color: Color32) {
        self.p().line_segment([self.pt(a.0, a.1), self.pt(b.0, b.1)], Stroke::new(w * self.s, color.gamma_multiply(self.fade)));
    }
    fn dot(&self, x: f32, y: f32, r: f32, color: Color32) {
        self.p().circle_filled(self.pt(x, y), r * self.s, color.gamma_multiply(self.fade));
    }
    fn path(&self, pts: &[(f32, f32)], w: f32, color: Color32) {
        let v = pts.iter().map(|q| self.pt(q.0, q.1)).collect();
        self.p().add(Draw::line(v, Stroke::new(w * self.s, color.gamma_multiply(self.fade))));
    }
    fn poly(&self, pts: &[(f32, f32)], color: Color32) {
        let v = pts.iter().map(|q| self.pt(q.0, q.1)).collect();
        self.p().add(Draw::convex_polygon(v, color.gamma_multiply(self.fade), Stroke::NONE));
    }
    /// Angle 0 is at 12 o'clock and grows clockwise; `turns` is a part of a full circle.
    fn arc(&self, x: f32, y: f32, r: f32, from: f32, turns: f32, w: f32, color: Color32) {
        let n = (turns.abs() * 90.0).ceil().max(1.0) as usize;
        let pts: Vec<_> = (0..=n)
            .map(|i| {
                let a = (from + turns * i as f32 / n as f32) * TAU - FRAC_PI_2;
                (x + r * a.cos(), y + r * a.sin())
            })
            .collect();
        self.path(&pts, w, color);
    }
    fn hit(&mut self, id: &str, rect: Rect) -> egui::Response {
        self.ui.interact(rect, Id::new(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand)
    }
    /// Round raised button; it sinks while the mouse is held down.
    fn button(&mut self, id: &str, x: f32, y: f32, r: f32) -> bool {
        let rect = self.r(x - r, y - r, r * 2.0, r * 2.0);
        let resp = self.hit(id, rect);
        let (p, t, s) = (self.p(), self.t, self.s);
        if resp.is_pointer_button_down_on() {
            theme::pressed(&p, &t, rect, r * s, t.bg, 9.0 * s);
        } else {
            theme::circle(&p, &t, rect.center(), r * s, if resp.hovered() { 7.0 } else { 5.0 } * s);
        }
        resp.clicked()
    }
    /// Orange liquid filling with a glossy edge.
    fn liquid(&self, rect: Rect, radius: f32) {
        let p = self.p();
        theme::drop_shadow(&p, rect, radius, vec2(0.0, 6.0 * self.s), 16.0 * self.s, alpha(ORANGE, 0.35));
        theme::gradient(&p, rect, radius, |q| mix(PEACH, ORANGE, ((q.x - rect.min.x) / rect.width() + (q.y - rect.min.y) / rect.height()) / 2.0));
        theme::inner_shadow(&p, rect, radius, 10.0 * self.s, Color32::from_rgb(200, 60, 30), Color32::from_rgb(255, 225, 210));
    }
}

pub fn draw(app: &mut App, ctx: &egui::Context) {
    let t = Theme::new(app.dark);
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    if app.playing || app.end.is_some() {
        app.phase += dt;
    }
    egui::CentralPanel::default().frame(egui::Frame::none().fill(t.bg)).show(ctx, |ui| {
        let mut screen = ui.max_rect();
        title_bar(ui, &t, screen);
        screen.min.y += BAR;
        let s = (screen.width() / SIZE.x).min(screen.height() / SIZE.y);
        let off = screen.center() - (ORIGIN.to_vec2() + SIZE / 2.0) * s;
        let age = app.born.elapsed().as_secs_f32();
        let fade = ((age - INTRO * 0.75) / (INTRO * 0.25)).clamp(0.0, 1.0);
        let mut c = Canvas { ui, t, s, off: off.to_vec2(), fade };
        if age < INTRO * 0.75 {
            intro(&mut c, age / (INTRO * 0.75));
        } else if app.meditating {
            meditation(app, &mut c);
        } else if app.settings {
            settings(app, &mut c);
        } else {
            header(app, &mut c);
            clock(app, &mut c);
            focus_bar(app, &mut c);
            player(app, &mut c);
            small_cards(app, &mut c);
        }
    });
    resize_edges(ctx);
}

/// Own title bar (the Windows one is switched off): drag, minimise, maximise, close.
fn title_bar(ui: &mut egui::Ui, t: &Theme, screen: Rect) {
    use egui::ViewportCommand as V;
    let bar = Rect::from_min_size(screen.min, vec2(screen.width(), BAR));
    let drag = ui.interact(bar, Id::new("bar"), Sense::click_and_drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(V::StartDrag);
    }
    let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    if drag.double_clicked() {
        ui.ctx().send_viewport_cmd(V::Maximized(!max));
    }
    let p = ui.painter().clone();
    p.text(bar.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, "Pomo", FontId::new(15.0, FontFamily::Name("medium".into())), t.ink);
    for (i, cmd) in [V::Close, V::Maximized(!max), V::Minimized(true)].into_iter().enumerate() {
        let c = pos2(bar.max.x - 20.0 - 30.0 * i as f32, bar.center().y);
        let r = Rect::from_center_size(c, vec2(22.0, 22.0));
        let resp = ui.interact(r, Id::new(("win", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        theme::circle(&p, t, c, 10.5, if resp.hovered() { 3.5 } else { 2.0 });
        let ink = Stroke::new(1.4_f32, if i == 0 && resp.hovered() { ORANGE } else { t.ink });
        match i {
            0 => {
                p.line_segment([c + vec2(-3.5, -3.5), c + vec2(3.5, 3.5)], ink);
                p.line_segment([c + vec2(3.5, -3.5), c + vec2(-3.5, 3.5)], ink);
            }
            1 => {
                p.rect_stroke(Rect::from_center_size(c, vec2(7.0, 7.0)), Rounding::same(1.5), ink);
            }
            _ => {
                p.line_segment([c + vec2(-4.0, 0.0), c + vec2(4.0, 0.0)], ink);
            }
        }
        if resp.clicked() {
            ui.ctx().send_viewport_cmd(cmd);
        }
    }
}

/// Without the system frame the window edges must start the resize themselves.
fn resize_edges(ctx: &egui::Context) {
    use egui::{CursorIcon as C, ResizeDirection as D};
    let Some(q) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let r = ctx.screen_rect();
    let m = 6.0;
    let (w, e) = (q.x < r.min.x + m, q.x > r.max.x - m);
    let (n, s) = (q.y < r.min.y + m, q.y > r.max.y - m);
    let (dir, cursor) = match (n, s, w, e) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNorthWest),
        (true, _, _, true) => (D::NorthEast, C::ResizeNorthEast),
        (_, true, true, _) => (D::SouthWest, C::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, C::ResizeSouthEast),
        (true, ..) => (D::North, C::ResizeNorth),
        (_, true, ..) => (D::South, C::ResizeSouth),
        (_, _, true, _) => (D::West, C::ResizeWest),
        (_, _, _, true) => (D::East, C::ResizeEast),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
    }
}

/// Liquid drops that melt into the cards, like the start of the video.
fn intro(c: &mut Canvas, t: f32) {
    let ease = 1.0 - (1.0 - t).powi(3);
    let cards = [
        (110.0, 90.0, 500.0, 533.0, 76.0),
        (110.0, 648.0, 500.0, 125.0, 62.0),
        (110.0, 824.0, 141.0, 366.0, 70.0),
        (281.0, 824.0, 158.0, 366.0, 70.0),
        (469.0, 824.0, 141.0, 166.0, 58.0),
        (469.0, 1016.0, 141.0, 174.0, 58.0),
    ];
    let shapes: Vec<Shape> = cards
        .iter()
        .map(|&(x, y, w, h, r)| {
            let full = Rect::from_min_size(pos2(x, y), vec2(w, h));
            let start = pos2(360.0, 560.0);
            let centre = start + (full.center() - start) * ease;
            let size = vec2(90.0, 90.0) + (full.size() - vec2(90.0, 90.0)) * ease;
            Shape { rect: Rect::from_center_size(centre, size), radius: 160.0 + (r - 160.0) * ease }
        })
        .collect();
    let area = Rect::from_min_size(ORIGIN, SIZE);
    let img = sdf::render(&c.t, &shapes, area, 0.45, 90.0 * (1.0 - ease) + 1.0, 14.0);
    let tex = c.ui.ctx().load_texture("intro", img, egui::TextureOptions::LINEAR);
    let rect = c.r(area.min.x, area.min.y, area.width(), area.height());
    c.p().image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

fn header(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    theme::raised(&p, &t, c.r(110.0, 90.0, 500.0, 533.0), 76.0 * s, 16.0 * s);
    theme::raised(&p, &t, c.r(130.0, 110.0, 460.0, 188.0), 56.0 * s, 9.0 * s);
    let now = chrono::Local::now();
    let date = now.format("%d/%m").to_string();
    let font = FontId::new(29.0 * 1.05 * s, FontFamily::Name("medium".into()));
    let width = p.layout_no_wrap(date.clone(), font, ORANGE).size().x / s;
    c.text(160.0, 156.0, Align2::LEFT_CENTER, &date, 29.0, true, ORANGE);
    c.text(178.0 + width, 156.0, Align2::LEFT_CENTER, &now.format("%-I:%M %p").to_string(), 29.0, false, ORANGE);
    c.ui.ctx().request_repaint_after(std::time::Duration::from_secs(15));

    // day / night switch
    let ring = Stroke::new(1.2 * s, alpha(t.dim, 0.7 * c.fade));
    let theme_button = c.hit("theme", c.r(491.0, 137.0, 38.0, 38.0));
    p.circle_stroke(c.pt(510.0, 156.0), 18.0 * s, ring);
    if app.dark {
        c.dot(510.0, 156.0, 5.5, t.ink);
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU;
            c.line((510.0 + 9.0 * a.cos(), 156.0 + 9.0 * a.sin()), (510.0 + 12.0 * a.cos(), 156.0 + 12.0 * a.sin()), 1.8, t.ink);
        }
    } else {
        c.dot(510.0, 156.0, 9.0, t.ink);
        c.dot(515.0, 151.5, 8.0, mix(t.bg, t.hi, 0.12));
    }
    if theme_button.clicked() {
        app.dark = !app.dark;
        app.save();
    }
    // settings
    let gear = c.hit("settings", c.r(528.0, 137.0, 38.0, 38.0));
    p.circle_stroke(c.pt(548.0, 156.0), 18.0 * s, ring);
    for (y, k) in [(150.0, 552.0), (156.0, 543.0), (162.0, 550.0)] {
        c.line((539.0, y), (557.0, y), 1.6, t.ink);
        c.dot(k, y, 2.8, t.ink);
    }
    if gear.clicked() {
        app.settings = true;
    }

    theme::pressed(&p, &t, c.r(144.0, 198.0, 432.0, 80.0), 40.0 * s, t.well, 14.0 * s);
    c.text(175.0, 217.0, Align2::LEFT_CENTER, "Current block", 12.5, false, t.dim);
    let block = format!("S.{:02}", app.done + 1);
    c.text(175.0, 245.0, Align2::LEFT_CENTER, &block, 30.0, true, t.ink);
    let tag = ["DEEP", "BREAK", "LONG"][app.mode];
    p.rect_filled(c.r(250.0, 238.0, 48.0, 20.0), Rounding::same(10.0 * s), alpha(t.lo, 0.3 * c.fade));
    c.text(274.0, 248.0, Align2::CENTER_CENTER, tag, 10.5, true, t.dim);

    // reset
    if c.button("reset", 485.0, 238.0, 25.0) {
        app.audio.send(Cmd::Stop);
        app.set_mode(app.mode);
    }
    c.arc(485.0, 238.0, 8.0, 0.0, 0.8, 1.8, t.ink);
    c.path(&[(480.0, 226.0), (485.0, 230.0), (481.0, 235.0)], 1.8, t.ink);
    // skip
    if c.button("skip", 543.0, 238.0, 25.0) {
        app.audio.send(Cmd::Stop);
        let mode = app.next_mode();
        app.set_mode(mode);
    }
    c.path(&[(536.0, 231.0), (545.0, 238.0), (536.0, 245.0)], 1.8, t.ink);
    c.line((550.0, 230.0), (550.0, 246.0), 1.8, t.ink);
}

fn chip(c: &mut Canvas, id: &str, rect: (f32, f32, f32, f32), text: &str, on: bool) -> bool {
    let r = c.r(rect.0, rect.1, rect.2, rect.3);
    let resp = c.hit(id, r);
    let (p, t, s) = (c.p(), c.t, c.s);
    if on {
        c.liquid(r, rect.3 / 2.0 * s);
    } else {
        theme::raised(&p, &t, r, rect.3 / 2.0 * s, 4.0 * s);
    }
    let ink = if on { Color32::WHITE } else { t.ink };
    c.text(rect.0 + rect.2 / 2.0, rect.1 + rect.3 / 2.0, Align2::CENTER_CENTER, text, 13.0, true, ink);
    resp.clicked()
}

/// Digits in one of the four digital shapes, centred on (360, 445).
fn digits(c: &Canvas, text: &str, face: usize) {
    let t = c.t;
    if face == 3 || face == 4 {
        // 3: big type, 4: flip cards
        for (i, ch) in text.chars().enumerate() {
            let x = 360.0 + (i as f32 - 2.0) * if face == 4 { 80.0 } else { 70.0 };
            if face == 4 && ch != ':' {
                theme::raised(&c.p(), &t, c.r(x - 36.0, 385.0, 72.0, 120.0), 14.0 * c.s, 6.0 * c.s);
            }
            c.text(x, 445.0, Align2::CENTER_CENTER, &ch.to_string(), 104.0, true, t.ink);
            if face == 4 && ch != ':' {
                c.line((x - 36.0, 445.0), (x + 36.0, 445.0), 2.0, t.bg);
            }
        }
        return;
    }
    // segments a b c d e f g as bits 0..6
    const SEG: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
    // 5 x 7 dot digits
    const DOT: [u64; 10] = [0x0E_11_13_15_19_11_0E, 0x04_0C_04_04_04_04_0E, 0x0E_11_01_02_04_08_1F, 0x1F_02_04_02_01_11_0E, 0x02_06_0A_12_1F_02_02, 0x1F_10_1E_01_01_11_0E, 0x06_08_10_1E_11_11_0E, 0x1F_01_02_04_08_08_08, 0x0E_11_11_0E_11_11_0E, 0x0E_11_11_0F_01_02_0C];
    let mut x = 176.0;
    for ch in text.chars() {
        let Some(d) = ch.to_digit(10) else {
            c.dot(x + 14.0, 420.0, 8.0, ORANGE);
            c.dot(x + 14.0, 470.0, 8.0, ORANGE);
            x += 40.0;
            continue;
        };
        if face == 1 {
            let lines = [(8.0, 0.0, 54.0, 0.0), (62.0, 6.0, 62.0, 54.0), (62.0, 66.0, 62.0, 114.0), (8.0, 120.0, 54.0, 120.0), (0.0, 66.0, 0.0, 114.0), (0.0, 6.0, 0.0, 54.0), (8.0, 60.0, 54.0, 60.0)];
            for (i, l) in lines.iter().enumerate() {
                let color = if SEG[d as usize] >> i & 1 == 1 { ORANGE } else { mix(t.well, t.lo, 0.22) };
                c.line((x + l.0, 385.0 + l.1), (x + l.2, 385.0 + l.3), 11.0, color);
            }
        } else {
            for row in 0..7 {
                for col in 0..5 {
                    let lit = DOT[d as usize] >> ((6 - row) * 8 + (4 - col)) & 1 == 1;
                    c.dot(x + col as f32 * 15.5, 390.0 + row as f32 * 18.5, 6.5, if lit { ORANGE } else { mix(t.well, t.lo, 0.22) });
                }
            }
        }
        x += 82.0;
    }
}

/// Analog dial or digital display, with the shape chips underneath.
fn clock(app: &mut App, c: &mut Canvas) {
    if app.face == 0 {
        dial(app, c);
    } else {
        let (p, t, s) = (c.p(), c.t, c.s);
        theme::pressed(&p, &t, c.r(140.0, 322.0, 440.0, 208.0), 44.0 * s, t.well, 14.0 * s);
        let secs = app.left.as_secs() + u64::from(app.left.subsec_nanos() > 0);
        let back = c.off.y;
        c.off.y -= 25.0 * s;
        digits(c, &format!("{:02}:{:02}", (secs / 60).min(99), secs % 60), app.face);
        c.off.y = back;
        c.text(360.0, 508.0, Align2::CENTER_CENTER, "time left", 11.0, false, t.dim);
    }
    for (i, name) in ["Analog", "LED", "Dots", "Big", "Flip"].iter().enumerate() {
        if chip(c, name, (150.0 + i as f32 * 86.0, 556.0, 76.0, 36.0), name, app.face == i) {
            app.face = i;
            app.save();
        }
    }
}

fn dial(app: &App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    let (x, y) = (360.0, 428.0);
    theme::circle(&p, &t, c.pt(x, y), 102.0 * s, 9.0 * s);
    c.arc(x, y, 79.0, 0.0, 1.0, 4.0, t.track);
    for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0_f32)] {
        c.line((x + dx * 73.0, y + dy * 73.0), (x + dx * 87.0, y + dy * 87.0), 1.6, t.ink);
    }
    let gone = app.total.saturating_sub(app.left);
    let part = gone.as_secs_f32() / app.total.as_secs_f32().max(1.0);
    let a = part * TAU - FRAC_PI_2;
    c.arc(x, y, 79.0, 0.0, part, 4.0, ORANGE);
    c.line((x, y), (x + 61.0 * a.cos(), y + 61.0 * a.sin()), 1.8, t.ink);
    c.dot(x + 79.0 * a.cos(), y + 79.0 * a.sin(), 5.5, ORANGE);
    theme::circle(&p, &t, c.pt(x, y), 9.0 * s, 3.0 * s);
    let secs = gone.as_secs();
    c.text(x, 467.0, Align2::CENTER_CENTER, &format!("{:02}:{:02}", secs / 60, secs % 60), 22.0, true, t.ink);
    c.text(x, 490.0, Align2::CENTER_CENTER, &format!("of {} min", app.total.as_secs() / 60), 11.0, false, t.dim);
}

/// Dark tile with slowly moving orange drops (metaballs).
fn art(phase: f32) -> egui::ColorImage {
    const N: usize = 160;
    let mut img = egui::ColorImage::new([N, N], Color32::TRANSPARENT);
    let balls = [
        (0.47 + 0.07 * (phase * 0.7).sin(), 0.40 + 0.07 * (phase * 0.9).cos(), 0.17),
        (0.68 + 0.08 * (phase * 0.8).cos(), 0.50 + 0.06 * (phase * 1.1).sin(), 0.14),
        (0.36 + 0.08 * (phase * 1.0).sin(), 0.57 + 0.07 * (phase * 0.6).sin(), 0.14),
    ];
    for j in 0..N {
        for i in 0..N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            // rounded corners
            let q = (((u - 0.5).abs() - 0.3).max(0.0)).hypot(((v - 0.5).abs() - 0.3).max(0.0));
            let cover = ((0.2 - q) * N as f32 + 0.5).clamp(0.0, 1.0);
            if cover == 0.0 {
                continue;
            }
            let glow = (1.0 - (u - 0.25).hypot(v - 0.15) * 1.3).max(0.0);
            let back = mix(Color32::from_rgb(27, 36, 32), Color32::from_rgb(98, 110, 103), glow);
            let field: f32 = balls.iter().map(|b| b.2 * b.2 / ((u - b.0).powi(2) + (v - b.1).powi(2) + 1e-4)).sum();
            let fill = mix(Color32::from_rgb(255, 208, 184), ORANGE, (u - 0.25) * 1.1 + (0.62 - v) * 1.1);
            let px = mix(back, fill, (field - 0.93) * 7.0);
            img.pixels[j * N + i] = mix(Color32::TRANSPARENT, px, cover);
        }
    }
    img
}

fn player(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    theme::raised(&p, &t, c.r(110.0, 824.0, 318.0, 366.0), 66.0 * s, 13.0 * s);
    let tile = c.r(132.0, 854.0, 100.0, 100.0);
    theme::drop_shadow(&p, tile, 24.0 * s, vec2(6.0, 8.0) * s, 18.0 * s, alpha(t.lo, 0.8));
    let img = art(app.phase);
    let tex = app.art.get_or_insert_with(|| c.ui.ctx().load_texture("art", img.clone(), egui::TextureOptions::LINEAR));
    tex.set(img, egui::TextureOptions::LINEAR);
    p.image(tex.id(), tile, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    c.text(246.0, 890.0, Align2::LEFT_CENTER, TRACKS[app.track], 19.0, true, t.ink);
    c.text(246.0, 922.0, Align2::LEFT_CENTER, "ambience", 13.0, false, t.dim);

    let area = Rect::from_min_size(pos2(149.0, 968.0), vec2(240.0, 92.0));
    if app.pill.as_ref().map_or(true, |(dark, _)| *dark != t.dark) {
        let ball = |x: f32, d: f32| Shape { rect: Rect::from_center_size(pos2(x, 1014.0), vec2(d, d)), radius: d / 2.0 };
        let neck = Shape { rect: Rect::from_center_size(pos2(269.0, 1014.0), vec2(140.0, 22.0)), radius: 11.0 };
        let img = sdf::render(&t, &[ball(195.0, 58.0), neck, ball(269.0, 66.0), ball(343.0, 58.0)], area, 1.5, 22.0, 6.0);
        app.pill = Some((t.dark, c.ui.ctx().load_texture("pill", img, egui::TextureOptions::LINEAR)));
    }
    if let Some((_, tex)) = &app.pill {
        let rect = c.r(area.min.x, area.min.y, area.width(), area.height());
        p.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    let n = TRACKS.len();
    for (id, x, dir, step) in [("prev", 195.0, -1.0_f32, n - 1), ("next", 343.0, 1.0, 1)] {
        if c.hit(id, c.r(x - 29.0, 985.0, 58.0, 58.0)).clicked() {
            app.track = (app.track + step) % n;
            app.sound_ambience();
            app.save();
        }
        c.poly(&[(x + 6.0 * dir, 1014.0), (x - 5.0 * dir, 1006.0), (x - 5.0 * dir, 1022.0)], t.ink);
    }
    if c.hit("play", c.r(236.0, 981.0, 66.0, 66.0)).clicked() {
        app.playing = !app.playing;
        app.sound_ambience();
    }
    if app.playing {
        c.line((264.0, 1005.0), (264.0, 1023.0), 4.5, t.ink);
        c.line((274.0, 1005.0), (274.0, 1023.0), 4.5, t.ink);
    } else {
        c.poly(&[(262.0, 1003.0), (280.0, 1014.0), (262.0, 1025.0)], t.ink);
    }

    // horizontal volume: drag, click or scroll
    let bar = c.r(134.0, 1080.0, 270.0, 34.0);
    theme::pressed(&p, &t, bar, 17.0 * s, t.bg, 9.0 * s);
    c.liquid(c.r(134.0, 1080.0, 34.0 + 236.0 * app.ambience, 34.0), 17.0 * s);
    let resp = c.ui.interact(bar, Id::new("ambience"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    let mut value = app.ambience + if resp.hovered() { c.ui.input(|i| i.smooth_scroll_delta.y) * 0.002 } else { 0.0 };
    if let Some(q) = resp.interact_pointer_pos() {
        value = (q.x - bar.min.x) / bar.width();
    }
    let value = value.clamp(0.0, 1.0);
    if value != app.ambience {
        app.ambience = value;
        app.audio.send(Cmd::AmbienceVolume(value));
    }
    if resp.drag_stopped() || resp.clicked() {
        app.save();
    }
    c.text(280.0, 1134.0, Align2::CENTER_CENTER, &format!("volume {:.0}%", app.ambience * 100.0), 13.0, false, t.dim);
}

fn focus_bar(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    theme::raised(&p, &t, c.r(110.0, 648.0, 500.0, 125.0), 62.0 * s, 14.0 * s);
    let main = c.r(222.0, 672.0, 276.0, 78.0);
    let resp = c.hit("start", main);
    let running = app.end.is_some();
    let on = c.ui.ctx().animate_bool_with_time(Id::new("run"), running, 0.35);
    theme::pressed(&p, &t, main, 42.0 * s, t.bg, 13.0 * s);
    if on > 0.01 {
        // the orange liquid grows from the left
        let w = 78.0 + 198.0 * on;
        c.liquid(c.r(222.0, 672.0, w, 78.0), 42.0 * s);
    }
    let label = match (running, app.mode, app.left < app.total) {
        (true, 0, _) => "focusing · deep work".to_string(),
        (true, m, _) => format!("{} running", NAMES[m].to_lowercase()),
        (false, _, true) => "resume".to_string(),
        (false, 0, false) => "start focus".to_string(),
        (false, _, false) => "start break".to_string(),
    };
    let ink = if running { Color32::WHITE } else { t.ink };
    let width = c.p().layout_no_wrap(label.clone(), FontId::new(17.5 * s, FontFamily::Name("medium".into())), ink).size().x / s;
    c.text(360.0, 711.0, Align2::CENTER_CENTER, &label, 17.5, true, ink);
    if running {
        c.dot(346.0 - width * 0.59, 711.0, 4.0, ink);
    } else {
        let x = 344.0 - width * 0.59;
        c.line((x - 5.0, 711.0), (x + 5.0, 711.0), 1.6, t.dim);
        c.line((x, 706.0), (x, 716.0), 1.6, t.dim);
    }
    if resp.clicked() {
        app.toggle();
    }
    for (id, x, plus) in [("minus", 169.0, false), ("plus", 551.0, true)] {
        theme::circle(&p, &t, c.pt(x, 711.0), 39.0 * s, 8.0 * s);
        let resp = c.hit(id, c.r(x - 39.0, 672.0, 78.0, 78.0));
        let depth = if resp.is_pointer_button_down_on() { 14.0 } else { 8.0 };
        theme::pressed(&p, &t, c.r(x - 26.0, 685.0, 52.0, 52.0), 26.0 * s, t.bg, depth * s);
        c.line((x - 8.0, 711.0), (x + 8.0, 711.0), 1.8, t.ink);
        if plus {
            c.line((x, 703.0), (x, 719.0), 1.8, t.ink);
        }
        if resp.clicked() {
            if plus {
                app.add_five();
            } else {
                app.take_five();
            }
        }
    }
}

/// Right column: do not disturb, streak and the way to meditation.
fn small_cards(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    for y in [824.0, 952.0, 1080.0] {
        theme::raised(&p, &t, c.r(466.0, y, 144.0, 110.0), 40.0 * s, 10.0 * s);
    }
    c.text(539.0, 852.0, Align2::CENTER_CENTER, if app.dnd { "Muted" } else { "Do not disturb" }, 11.5, true, t.ink);
    let sw = c.r(504.0, 874.0, 70.0, 38.0);
    let resp = c.hit("dnd", sw).on_hover_text("Mutes the app. Right-click: Windows Focus assist");
    let on = c.ui.ctx().animate_bool_with_time(Id::new("dnd-anim"), app.dnd, 0.2);
    theme::pressed(&p, &t, sw, 19.0 * s, t.bg, 8.0 * s);
    if on > 0.01 {
        c.liquid(c.r(504.0, 874.0, 38.0 + 32.0 * on, 38.0), 19.0 * s);
    }
    theme::circle(&p, &t, c.pt(523.0 + 32.0 * on, 893.0), 16.0 * s, 3.0 * s);
    if resp.clicked() {
        app.dnd = !app.dnd;
        app.schedule();
        app.sound_ambience();
        app.audio.send(Cmd::Stop);
    }
    if resp.secondary_clicked() {
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg("ms-settings:quiethours").spawn();
    }
    let part = if app.done > 0 && app.done % 4 == 0 { 1.0 } else { (app.done % 4) as f32 / 4.0 };
    c.arc(539.0, 994.0, 30.0, 0.0, 1.0, 4.0, t.track);
    c.arc(539.0, 994.0, 30.0, 0.0, part, 4.0, ORANGE);
    c.text(539.0, 994.0, Align2::CENTER_CENTER, &app.streak.to_string(), 18.0, true, t.ink);
    c.text(539.0, 1044.0, Align2::CENTER_CENTER, "day streak", 10.5, false, t.dim);
    let resp = c.hit("meditate", c.r(466.0, 1080.0, 144.0, 110.0));
    for (dx, r) in [(-13.0, 9.0), (0.0, 13.0), (13.0, 9.0)] {
        c.dot(539.0 + dx, 1122.0 + (13.0 - r), r, alpha(ORANGE, 0.55));
    }
    c.text(539.0, 1162.0, Align2::CENTER_CENTER, "Meditate", 13.0, true, t.ink);
    if resp.clicked() {
        app.meditating = true;
    }
}

fn meditation(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    theme::raised(&p, &t, c.r(110.0, 90.0, 500.0, 1100.0), 76.0 * s, 16.0 * s);
    c.text(360.0, 160.0, Align2::CENTER_CENTER, "Meditation", 30.0, true, t.ink);
    let idle = app.med_end.is_none();
    // (name, inhale, hold, exhale, hold)
    let patterns = [("Coherent", 5.5, 0.0, 5.5, 0.0), ("Box", 4.0, 4.0, 4.0, 4.0), ("4-7-8", 4.0, 7.0, 8.0, 0.0)];
    for (i, q) in patterns.iter().enumerate() {
        if chip(c, q.0, (145.0 + i as f32 * 148.0, 215.0, 134.0, 56.0), q.0, app.pattern == i) && idle {
            app.pattern = i;
            app.save();
        }
    }
    if app.pattern == 2 {
        c.text(360.0, 325.0, Align2::CENTER_CENTER, "4 breaths, about 1 minute", 14.0, false, t.dim);
    } else {
        for (i, m) in [3u32, 5, 10, 20, 45].into_iter().enumerate() {
            let label = format!("{m}m");
            if chip(c, &format!("med{m}"), (140.0 + i as f32 * 90.0, 298.0, 80.0, 52.0), &label, app.med_minutes == m) && idle {
                app.med_minutes = m;
                app.save();
            }
        }
    }
    let (_, inh, h1, exh, h2) = patterns[app.pattern];
    let x = app.med_start.elapsed().as_secs_f32() % (inh + h1 + exh + h2);
    let (word, size) = if idle {
        ("ready", 0.3)
    } else if x < inh {
        ("inhale", x / inh)
    } else if x < inh + h1 {
        ("hold", 1.0)
    } else if x < inh + h1 + exh {
        ("exhale", 1.0 - (x - inh - h1) / exh)
    } else {
        ("hold", 0.0)
    };
    theme::pressed(&p, &t, c.r(195.0, 400.0, 330.0, 330.0), 165.0 * s, t.bg, 34.0 * s);
    theme::circle(&p, &t, c.pt(360.0, 565.0), (70.0 + 65.0 * size) * s, 12.0 * s);
    for i in 0..10 {
        let r = (20.0 + 40.0 * size) * (1.5 - i as f32 * 0.11);
        c.dot(360.0, 565.0, r, alpha(ORANGE, 0.06 + 0.035 * i as f32));
    }
    c.text(360.0, 785.0, Align2::CENTER_CENTER, word, 34.0, true, t.ink);
    let left = app.med_end.and_then(|e| e.duration_since(std::time::SystemTime::now()).ok()).map_or_else(
        || if app.pattern == 2 { 76 } else { app.med_minutes as u64 * 60 },
        |d| d.as_secs_f32().ceil() as u64,
    );
    c.text(360.0, 840.0, Align2::CENTER_CENTER, &format!("{:02}:{:02}", left / 60, left % 60), 26.0, false, t.dim);
    c.text(360.0, 895.0, Align2::CENTER_CENTER, "Stop if you feel dizzy.", 12.0, false, t.dim);
    if pill_button(c, "med-go", (200.0, 945.0, 320.0, 80.0), if idle { "Start" } else { "Stop" }) {
        app.meditate();
    }
    if pill_button(c, "med-back", (230.0, 1065.0, 260.0, 72.0), "Back") {
        app.meditating = false;
    }
}

fn pill_button(c: &mut Canvas, id: &str, rect: (f32, f32, f32, f32), text: &str) -> bool {
    let r = c.r(rect.0, rect.1, rect.2, rect.3);
    let resp = c.hit(id, r);
    let (p, t, s) = (c.p(), c.t, c.s);
    if resp.is_pointer_button_down_on() {
        theme::pressed(&p, &t, r, rect.3 / 2.0 * s, t.bg, 10.0 * s);
    } else {
        theme::raised(&p, &t, r, rect.3 / 2.0 * s, 7.0 * s);
    }
    c.text(rect.0 + rect.2 / 2.0, rect.1 + rect.3 / 2.0, Align2::CENTER_CENTER, text, 17.0, true, t.ink);
    resp.clicked()
}

fn settings(app: &mut App, c: &mut Canvas) {
    let (p, t, s) = (c.p(), c.t, c.s);
    theme::raised(&p, &t, c.r(110.0, 90.0, 500.0, 1100.0), 76.0 * s, 16.0 * s);
    let mut changed = false;
    c.text(360.0, 150.0, Align2::CENTER_CENTER, "Settings", 28.0, true, t.ink);
    for i in 0..3 {
        let y = 225.0 + i as f32 * 90.0;
        if pill_button(c, NAMES[i], (145.0, y - 29.0, 190.0, 58.0), NAMES[i]) {
            // start this kind of block
            app.set_mode(i);
            app.settings = false;
        }
        for (step, x, id) in [(-1i32, 390.0, "minus"), (1, 545.0, "plus")] {
            if c.button(&format!("{id}{i}"), x, y, 27.0) {
                app.minutes[i] = (app.minutes[i] as i32 + step).clamp(1, 180) as u32;
                changed = true;
                if i == app.mode && app.end.is_none() {
                    app.set_mode(i);
                }
            }
            c.line((x - 8.0, y), (x + 8.0, y), 2.0, t.ink);
            if step > 0 {
                c.line((x, y - 8.0), (x, y + 8.0), 2.0, t.ink);
            }
        }
        c.text(467.0, y, Align2::CENTER_CENTER, &format!("{} min", app.minutes[i]), 20.0, true, t.ink);
    }

    let name = match app.alarm.as_ref().and_then(|q| q.file_name()).and_then(|n| n.to_str()) {
        None => "Default chime".to_string(),
        Some(n) if n.is_ascii() => n.chars().take(32).collect(),
        Some(_) => "Custom file".to_string(),
    };
    c.text(360.0, 510.0, Align2::CENTER_CENTER, &format!("Alarm: {name}"), 18.0, false, t.dim);
    if pill_button(c, "choose", (160.0, 545.0, 400.0, 66.0), "Choose my own sound") {
        let file = rfd::FileDialog::new().add_filter("Audio", &["mp3", "wav", "ogg", "flac"]).pick_file();
        if file.is_some() {
            app.alarm = file;
            changed = true;
        }
    }
    if pill_button(c, "default", (160.0, 635.0, 400.0, 66.0), "Use default chime") {
        app.alarm = None;
        changed = true;
    }
    if pill_button(c, "test", (160.0, 725.0, 190.0, 66.0), "Test") {
        app.audio.send(Cmd::Play(app.alarm.clone(), app.volume));
    }
    if pill_button(c, "stop", (370.0, 725.0, 190.0, 66.0), "Stop") {
        app.audio.send(Cmd::Stop);
    }
    c.text(360.0, 845.0, Align2::CENTER_CENTER, &format!("Alarm volume {:.0}%", app.volume * 100.0), 18.0, false, t.dim);
    let bar = c.r(160.0, 875.0, 400.0, 36.0);
    theme::pressed(&p, &t, bar, 18.0 * s, t.bg, 9.0 * s);
    c.liquid(c.r(160.0, 875.0, 36.0 + 364.0 * app.volume, 36.0), 18.0 * s);
    let resp = c.ui.interact(bar, Id::new("volume"), Sense::click_and_drag());
    if let Some(q) = resp.interact_pointer_pos() {
        app.volume = ((q.x - bar.min.x) / bar.width()).clamp(0.0, 1.0);
        changed = true;
    }
    if pill_button(c, "back", (230.0, 1060.0, 260.0, 72.0), "Done") {
        app.settings = false;
    }
    if changed {
        app.save();
        app.schedule();
    }
}
