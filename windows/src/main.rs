#![windows_subsystem = "windows"]

mod sdf;
mod sound;
mod theme;
mod ui;

use chrono::Datelike;
use eframe::egui;
use std::{fs, path::PathBuf, time::{Duration, Instant, SystemTime}};

pub const NAMES: [&str; 3] = ["Focus", "Short break", "Long break"];
pub const TRACKS: [&str; 3] = ["Rainfall", "Brown noise", "Ocean waves"];

pub struct App {
    pub mode: usize,
    pub minutes: [u32; 3],
    pub total: Duration,
    pub left: Duration,
    pub end: Option<SystemTime>,
    pub done: u32,
    pub alarm: Option<PathBuf>,
    pub volume: f32,
    pub ambience: f32,
    pub track: usize,
    pub playing: bool,
    pub dnd: bool,
    pub dark: bool,
    pub streak: u32,
    streak_day: i32,
    pub settings: bool,
    pub born: Instant,
    pub audio: sound::Audio,
    pub pill: Option<(bool, egui::TextureHandle)>,
    pub art: Option<egui::TextureHandle>,
    pub phase: f32,
    /// 0 = analog dial, 1..=4 = digital shapes
    pub face: usize,
    pub meditating: bool,
    pub med_minutes: u32,
    pub pattern: usize,
    pub med_end: Option<SystemTime>,
    pub med_start: Instant,
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(base).join("pomo").join("config.txt"))
}

fn today() -> i32 {
    chrono::Local::now().num_days_from_ce()
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        for (name, data) in [
            ("regular", &include_bytes!("../assets/Geist-Regular.ttf")[..]),
            ("medium", &include_bytes!("../assets/Geist-Medium.ttf")[..]),
        ] {
            fonts.font_data.insert(name.into(), egui::FontData::from_static(data));
            fonts.families.insert(egui::FontFamily::Name(name.into()), vec![name.into()]);
        }
        cc.egui_ctx.set_fonts(fonts);

        let mut app = App {
            mode: 0,
            minutes: [25, 5, 15],
            total: Duration::from_secs(1500),
            left: Duration::from_secs(1500),
            end: None,
            done: 0,
            alarm: None,
            volume: 0.8,
            ambience: 0.6,
            track: 0,
            playing: false,
            dnd: false,
            dark: false,
            streak: 0,
            streak_day: 0,
            settings: false,
            born: Instant::now(),
            audio: sound::Audio::start(cc.egui_ctx.clone()),
            pill: None,
            art: None,
            phase: 0.0,
            face: 0,
            meditating: false,
            med_minutes: 10,
            pattern: 0,
            med_end: None,
            med_start: Instant::now(),
        };
        if let Some(text) = config_path().and_then(|p| fs::read_to_string(p).ok()) {
            for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
                match key {
                    "focus" => app.minutes[0] = value.parse().unwrap_or(25).clamp(1, 180),
                    "short" => app.minutes[1] = value.parse().unwrap_or(5).clamp(1, 180),
                    "long" => app.minutes[2] = value.parse().unwrap_or(15).clamp(1, 180),
                    "volume" => app.volume = value.parse().unwrap_or(0.8),
                    "ambience" => app.ambience = value.parse().unwrap_or(0.6),
                    "track" => app.track = value.parse().unwrap_or(0) % TRACKS.len(),
                    "face" => app.face = value.parse().unwrap_or(0) % 5,
                    "med" => app.med_minutes = value.parse().unwrap_or(10).clamp(1, 60),
                    "pattern" => app.pattern = value.parse().unwrap_or(0) % 3,
                    "dark" => app.dark = value == "true",
                    "streak" => app.streak = value.parse().unwrap_or(0),
                    "streak_day" => app.streak_day = value.parse().unwrap_or(0),
                    "alarm" if !value.is_empty() => app.alarm = Some(value.into()),
                    _ => {}
                }
            }
        }
        // a missed day ends the streak
        if today() - app.streak_day > 1 {
            app.streak = 0;
        }
        app.set_mode(0);
        app
    }

    pub fn save(&self) {
        let Some(path) = config_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let alarm = self.alarm.as_ref().and_then(|p| p.to_str()).unwrap_or("");
        let [f, s, l] = self.minutes;
        let text = format!(
            "face={}\nmed={}\npattern={}\nfocus={f}\nshort={s}\nlong={l}\nvolume={}\nambience={}\ntrack={}\ndark={}\nstreak={}\nstreak_day={}\nalarm={alarm}\n",
            self.face, self.med_minutes, self.pattern, self.volume, self.ambience, self.track, self.dark, self.streak, self.streak_day
        );
        let _ = fs::write(path, text);
    }

    pub fn set_mode(&mut self, mode: usize) {
        self.mode = mode;
        self.end = None;
        self.total = Duration::from_secs(self.minutes[mode] as u64 * 60);
        self.left = self.total;
        self.audio.send(sound::Cmd::Cancel(0));
    }

    /// (Re)arm the alarm thread after the deadline or the sound settings changed.
    pub fn schedule(&self) {
        if let Some(end) = self.end {
            let volume = if self.dnd { 0.0 } else { self.volume };
            self.audio.send(sound::Cmd::Schedule(0, end, self.alarm.clone(), volume));
        }
    }

    pub fn toggle(&mut self) {
        self.audio.send(sound::Cmd::Stop);
        match self.end.take() {
            Some(end) => {
                self.left = end.duration_since(SystemTime::now()).unwrap_or_default();
                self.audio.send(sound::Cmd::Cancel(0));
            }
            None => {
                self.end = Some(SystemTime::now() + self.left);
                self.schedule();
            }
        }
    }

    pub fn add_five(&mut self) {
        let five = Duration::from_secs(300);
        self.total += five;
        self.left += five;
        if let Some(end) = self.end.as_mut() {
            *end += five;
        }
        self.schedule();
    }

    /// Shorten the block by 5 minutes, but always leave at least one minute.
    pub fn take_five(&mut self) {
        if let Some(end) = self.end {
            self.left = end.duration_since(SystemTime::now()).unwrap_or_default();
        }
        let cut = Duration::from_secs(300).min(self.left.saturating_sub(Duration::from_secs(60)));
        self.total -= cut;
        self.left -= cut;
        if let Some(end) = self.end.as_mut() {
            *end -= cut;
        }
        self.schedule();
    }

    pub fn sound_ambience(&self) {
        let kind = (self.playing && !self.dnd).then_some(self.track);
        self.audio.send(sound::Cmd::Ambience(kind, self.ambience));
    }

    /// Every 4th focus session is followed by a long break.
    pub fn next_mode(&mut self) -> usize {
        if self.mode != 0 {
            return 0;
        }
        self.done += 1;
        if self.done % 4 == 0 { 2 } else { 1 }
    }

    pub fn meditate(&mut self) {
        self.audio.send(sound::Cmd::Stop);
        if self.med_end.take().is_some() {
            self.audio.send(sound::Cmd::Cancel(1));
            return;
        }
        // 4-7-8 is limited to four breaths (4 x 19 s); the others last as long as chosen
        let secs = if self.pattern == 2 { 76 } else { self.med_minutes as u64 * 60 };
        let end = SystemTime::now() + Duration::from_secs(secs);
        self.med_end = Some(end);
        self.med_start = Instant::now();
        self.audio.send(sound::Cmd::Schedule(1, end, None, if self.dnd { 0.0 } else { self.volume * 0.6 }));
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let Some(end) = self.end else { return };
        match end.duration_since(SystemTime::now()) {
            Ok(left) => self.left = left,
            Err(_) => {
                // the audio thread plays the alarm; don't send Cancel here
                if self.mode == 0 && self.streak_day != today() {
                    self.streak = if today() - self.streak_day == 1 { self.streak + 1 } else { 1 };
                    self.streak_day = today();
                    self.save();
                }
                self.end = None;
                self.mode = self.next_mode();
                self.total = Duration::from_secs(self.minutes[self.mode] as u64 * 60);
                self.left = self.total;
                if !self.dnd {
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                        egui::UserAttentionType::Informational,
                    ));
                }
            }
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        theme::Theme::new(self.dark).bg.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.tick(ctx);
        if self.med_end.is_some_and(|e| SystemTime::now() >= e) {
            self.med_end = None;
        }
        ui::draw(self, ctx);
        // animate only when there is something moving on screen
        let intro = self.born.elapsed().as_secs_f32() < ui::INTRO + 0.2;
        let live = self.end.is_some() || self.playing || self.med_end.is_some();
        if intro {
            ctx.request_repaint();
        } else if live {
            let minimised = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            ctx.request_repaint_after(Duration::from_millis(if minimised { 500 } else { 33 }));
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([348.0, 690.0])
            .with_min_inner_size([290.0, 570.0])
            .with_decorations(false)
            .with_icon(egui::IconData { rgba: include_bytes!("../assets/icon.rgba").to_vec(), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native("Pomo", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
