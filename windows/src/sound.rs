//! Audio thread. It keeps the alarm deadline, so the alarm also fires while the window is minimised.
use eframe::egui;
use rodio::{source::SineWave, Decoder, OutputStream, Sink, Source};
use std::{fs::File, io::BufReader, path::PathBuf, sync::mpsc, thread, time::{Duration, SystemTime}};

pub enum Cmd {
    Schedule(usize, SystemTime, Option<PathBuf>, f32),
    Cancel(usize),
    Play(Option<PathBuf>, f32),
    Stop,
    /// Start (or restart) a background sound, `None` turns it off.
    Ambience(Option<usize>, f32),
    AmbienceVolume(f32),
}

pub struct Audio(mpsc::Sender<Cmd>);

/// Endless rain or brown noise, generated on the fly (no audio files needed).
struct Noise {
    rain: bool,
    seed: u32,
    low: f32,
    low2: f32,
    drop: f32,
    ocean: bool,
    n: u32,
}

impl Noise {
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

impl Iterator for Noise {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let w = self.random();
        if self.rain {
            self.low += 0.25 * (w - self.low);
            self.low2 += 0.02 * (self.low - self.low2);
            if self.random() > 0.9994 {
                self.drop = self.random().abs();
            }
            self.drop *= 0.992;
            Some((self.low - self.low2) * 0.45 + self.drop * w * 0.25)
        } else {
            self.low = (self.low + 0.02 * w) / 1.002;
            // slow swell like waves on a shore
            self.n = self.n.wrapping_add(1);
            let swell = if self.ocean { 0.25 + 0.75 * (self.n as f32 / 44_100.0 * 0.6).sin().powi(2) } else { 1.0 };
            Some(self.low * 1.2 * swell)
        }
    }
}

impl Source for Noise {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { 44_100 }
    fn total_duration(&self) -> Option<Duration> { None }
}

// Output devices are opened only while something is playing.
type Playing = Option<(Sink, OutputStream)>;

fn open(volume: f32) -> Playing {
    let (stream, handle) = OutputStream::try_default().ok()?;
    let sink = Sink::try_new(&handle).ok()?;
    sink.set_volume(volume);
    Some((sink, stream))
}

fn play(file: Option<PathBuf>, volume: f32) -> Playing {
    let playing = open(volume)?;
    let custom = file
        .and_then(|p| File::open(p).ok())
        .and_then(|f| Decoder::new(BufReader::new(f)).ok());
    match custom {
        // a long song is cut off after 30 seconds
        Some(src) => playing.0.append(src.take_duration(Duration::from_secs(30))),
        None => {
            for _ in 0..3 {
                for freq in [659.25, 783.99, 1046.5] {
                    let note = SineWave::new(freq).take_duration(Duration::from_millis(220));
                    playing.0.append(note.amplify(0.35).fade_in(Duration::from_millis(15)));
                }
                let gap = SineWave::new(440.0).take_duration(Duration::from_millis(500));
                playing.0.append(gap.amplify(0.0));
            }
        }
    }
    Some(playing)
}

impl Audio {
    pub fn start(ctx: egui::Context) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut plan: [Option<(SystemTime, Option<PathBuf>, f32)>; 2] = [None, None];
            let mut alarm: Playing = None;
            let mut ambience: Playing = None;
            loop {
                let cmd = if plan.iter().any(Option::is_some) || alarm.is_some() {
                    match rx.recv_timeout(Duration::from_millis(200)) {
                        Ok(c) => Some(c),
                        Err(mpsc::RecvTimeoutError::Timeout) => None,
                        Err(_) => break,
                    }
                } else {
                    match rx.recv() {
                        Ok(c) => Some(c),
                        Err(_) => break,
                    }
                };
                match cmd {
                    Some(Cmd::Schedule(i, t, f, v)) => plan[i] = Some((t, f, v)),
                    Some(Cmd::Cancel(i)) => plan[i] = None,
                    Some(Cmd::Play(f, v)) => alarm = play(f, v),
                    Some(Cmd::Stop) => alarm = None,
                    Some(Cmd::Ambience(kind, v)) => {
                        ambience = kind.and_then(|k| {
                            let p = open(v)?;
                            p.0.append(Noise { rain: k == 0, seed: 0x9e37_79b9, low: 0.0, low2: 0.0, drop: 0.0, ocean: k == 2, n: 0 });
                            Some(p)
                        });
                    }
                    Some(Cmd::AmbienceVolume(v)) => {
                        if let Some(p) = &ambience {
                            p.0.set_volume(v);
                        }
                    }
                    None => {}
                }
                for slot in plan.iter_mut() {
                    if slot.as_ref().is_some_and(|p| SystemTime::now() >= p.0) {
                        if let Some((_, f, v)) = slot.take() {
                            alarm = play(f, v);
                            ctx.request_repaint();
                        }
                    }
                }
                if alarm.as_ref().is_some_and(|p| p.0.empty()) {
                    alarm = None;
                }
            }
        });
        Audio(tx)
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.0.send(cmd);
    }
}
