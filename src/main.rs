// src/main.rs
// Rustona — GUI Music Player (final fixed version)
// Compatible with egui 0.29 / eframe 0.29
// --------------------------------------------------

use eframe::{egui, App, Frame, NativeOptions};
use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use walkdir::WalkDir;

struct Track {
    path: PathBuf,
    title: String,
}

impl Track {
    fn new(path: PathBuf) -> Self {
        let title = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();
        Self { path, title }
    }
}

struct MusicApp {
    tracks: Vec<Track>,
    current_index: Option<usize>,
    sink: Option<Sink>,
    _stream: Option<rodio::OutputStream>,
    volume: f32,
    status: String,
    start_time: Option<Instant>,
    total_duration: Option<Duration>,
}

impl MusicApp {
    fn new(music_dir: &Path) -> Self {
        let mut tracks = Vec::new();
        for entry in WalkDir::new(music_dir)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension().and_then(|s| s.to_str()) {
                    if matches!(ext.to_lowercase().as_str(), "mp3" | "wav" | "flac" | "ogg" | "m4a")
                    {
                        tracks.push(Track::new(entry.path().to_path_buf()));
                    }
                }
            }
        }
        tracks.sort_by_key(|t| t.title.clone());

        Self {
            tracks,
            current_index: None,
            sink: None,
            _stream: None,
            volume: 0.5,
            status: String::from("Ready"),
            start_time: None,
            total_duration: None,
        }
    }

    fn play(&mut self, idx: usize) {
        if idx >= self.tracks.len() {
            return;
        }
        let file_path = self.tracks[idx].path.clone();
        match OutputStream::try_default() {
            Ok((_stream, handle)) => {
                if let Ok(file) = File::open(file_path.clone()) {
                    let buf = BufReader::new(file);
                    if let Ok(decoder) = Decoder::new(buf) {
                        let duration = decoder.total_duration();
                        let sink = Sink::try_new(&handle).unwrap();
                        sink.append(decoder);
                        sink.set_volume(self.volume);

                        self.sink = Some(sink);
                        self._stream = Some(_stream);
                        self.current_index = Some(idx);
                        self.start_time = Some(Instant::now());
                        self.total_duration = duration;
                        self.status = format!("▶️ Playing: {}", self.tracks[idx].title);
                    } else {
                        self.status = "Failed to decode file".into();
                    }
                }
            }
            Err(_) => self.status = "Audio output error".into(),
        }
    }

    fn toggle_play_pause(&mut self) {
        if let Some(ref sink) = self.sink {
            if sink.is_paused() {
                sink.play();
                if self.start_time.is_none() {
                    self.start_time = Some(Instant::now());
                }
                self.status = "▶️ Resumed".into();
            } else {
                sink.pause();
                self.status = "⏸ Paused".into();
            }
        }
    }

    fn next(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let next_index = match self.current_index {
            Some(i) => (i + 1) % self.tracks.len(),
            None => 0,
        };
        self.play(next_index);
    }

    fn prev(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let prev_index = match self.current_index {
            Some(0) | None => self.tracks.len() - 1,
            Some(i) => i - 1,
        };
        self.play(prev_index);
    }

    fn elapsed(&self) -> Duration {
        if let Some(start) = self.start_time {
            if let Some(ref sink) = self.sink {
                if !sink.is_paused() {
                    return start.elapsed();
                }
            }
        }
        Duration::ZERO
    }
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    let m = secs / 60;
    let s = secs % 60;
    format!("{:02}:{:02}", m, s)
}

impl App for MusicApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🎵 Rustona — Music Player");
            ui.label(&self.status);
            ui.separator();

            // Horizontal control buttons
            ui.horizontal(|ui| {
                if ui.button("⏮ Prev").clicked() {
                    self.prev();
                }
                if ui.button("▶️ / ⏸ Play/Pause").clicked() {
                    self.toggle_play_pause();
                }
                if ui.button("⏭ Next").clicked() {
                    self.next();
                }
            });

            ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0).text("Volume"));
            if let Some(ref sink) = self.sink {
                sink.set_volume(self.volume);
            }

            ui.separator();

            // Progress bar and time
            if let Some(total) = self.total_duration {
                let elapsed = self.elapsed().min(total);
                let progress = elapsed.as_secs_f32() / total.as_secs_f32().max(1.0);
                ui.add(egui::ProgressBar::new(progress).text(format!(
                    "{} / {}",
                    format_duration(elapsed),
                    format_duration(total)
                )));
            }

            ui.separator();
            ui.label("Tracks:");

            // ✅ fixed borrow conflict by iterating over indices
            egui::ScrollArea::vertical().show(ui, |ui| {
                for i in 0..self.tracks.len() {
                    let playing = Some(i) == self.current_index;
                    let title = self.tracks[i].title.clone();
                    if ui.selectable_label(playing, title).clicked() {
                        self.play(i);
                    }
                }
            });
        });

        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

fn main() -> eframe::Result<()> {
    let music_dir = std::env::current_dir().unwrap();
    let app = MusicApp::new(&music_dir);
    let native_options = NativeOptions::default();
    eframe::run_native(
        "Rustona — Music Player",
        native_options,
        Box::new(|_| Ok(Box::new(app))),
    )
}
