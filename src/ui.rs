use crate::core::ops::{
    audio_ext_for_codec, build_audio_demux_args, build_crush_pass1_args, build_crush_pass2_args,
    build_gif_args, build_trim_args, calc_crush_bitrates,
};
use crate::core::parse::{parse_target_mb, parse_timestamp};
use crate::core::probe::{probe_file, MediaProbe};
use crate::core::runner::{run_ffmpeg, PassLogGuard};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const ACCENT_INDIGO: egui::Color32 = egui::Color32::from_rgb(0, 120, 212);
const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 183, 195);
const EMERALD: egui::Color32 = egui::Color32::from_rgb(16, 185, 129);
const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 185, 0);
const ROSE: egui::Color32 = egui::Color32::from_rgb(232, 17, 35);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Audio,
    Trim,
    Gif,
    Crush,
}

enum WorkerMsg {
    Probed(Result<(PathBuf, MediaProbe), String>),
    JobDone(Result<PathBuf, String>),
}

pub struct MediaforgeApp {
    dark_mode: bool,
    visuals_applied: Option<bool>,
    tab: Tab,
    input_path: Option<PathBuf>,
    probe: Option<MediaProbe>,
    busy: bool,

    // Audio
    transcode_mp3: bool,
    // Trim
    trim_start: String,
    trim_end: String,
    // GIF
    gif_fps: u32,
    gif_width: u32,
    // Crush
    crush_target_mb: String,

    rx: Option<Receiver<WorkerMsg>>,
    status_msg: String,
    status_err: bool,
}

impl MediaforgeApp {
    pub fn new(initial: Option<PathBuf>, ctx: &egui::Context) -> Self {
        let mut app = Self {
            dark_mode: true,
            visuals_applied: None,
            tab: Tab::Audio,
            input_path: None,
            probe: None,
            busy: false,
            transcode_mp3: false,
            trim_start: "00:00:00".to_string(),
            trim_end: "00:00:10".to_string(),
            gif_fps: 15,
            gif_width: 480,
            crush_target_mb: "8MB".to_string(),
            rx: None,
            status_msg: "Drop a video/audio file or click Open Media...".to_string(),
            status_err: false,
        };
        if let Some(p) = initial {
            app.load_media(p, ctx);
        }
        app
    }

    fn load_media(&mut self, path: PathBuf, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        self.rx = Some(rx);
        self.busy = true;
        self.status_msg = format!("Probing {}...", path.display());
        self.status_err = false;
        thread::spawn(move || {
            let res = probe_file(&path).map(|p| (path, p));
            let _ = tx.send(WorkerMsg::Probed(res));
            ctx_clone.request_repaint();
        });
    }

    fn run_job(&mut self, ctx: &egui::Context) {
        let Some(input) = self.input_path.clone() else {
            return;
        };
        let Some(probe) = self.probe.clone() else {
            return;
        };
        let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("out");
        let ext = match self.tab {
            Tab::Audio => {
                if self.transcode_mp3 {
                    "mp3"
                } else {
                    audio_ext_for_codec(&probe.audio_codec)
                }
            }
            Tab::Trim => input.extension().and_then(|e| e.to_str()).unwrap_or("mp4"),
            Tab::Gif => "gif",
            Tab::Crush => "mp4",
        };
        let default_name = format!("{stem}_forge.{ext}");
        let Some(output) = rfd::FileDialog::new().set_file_name(&default_name).save_file() else {
            return;
        };

        let tab = self.tab;
        let transcode_mp3 = self.transcode_mp3;
        let trim_start = self.trim_start.clone();
        let trim_end = self.trim_end.clone();
        let gif_fps = self.gif_fps;
        let gif_width = self.gif_width;
        let crush_target_mb = self.crush_target_mb.clone();

        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        self.rx = Some(rx);
        self.busy = true;
        self.status_msg = "Running FFmpeg in background...".to_string();
        self.status_err = false;

        thread::spawn(move || {
            let res = (|| -> Result<PathBuf, String> {
                match tab {
                    Tab::Audio => {
                        let args = build_audio_demux_args(&input, &output, transcode_mp3);
                        run_ffmpeg(&args)?;
                    }
                    Tab::Trim => {
                        let s = parse_timestamp(&trim_start)?;
                        let e = parse_timestamp(&trim_end)?;
                        if e <= s {
                            return Err("End timestamp must be greater than Start.".to_string());
                        }
                        let args = build_trim_args(&input, &output, s, e);
                        run_ffmpeg(&args)?;
                    }
                    Tab::Gif => {
                        let args = build_gif_args(&input, &output, gif_fps, gif_width);
                        run_ffmpeg(&args)?;
                    }
                    Tab::Crush => {
                        let mb = parse_target_mb(&crush_target_mb)?;
                        let (v_kbps, a_kbps) = calc_crush_bitrates(probe.duration_secs, mb, 128.0)?;
                        let guard = PassLogGuard {
                            prefix: std::env::temp_dir().join("mediaforge_passlog"),
                        };
                        let p1 = build_crush_pass1_args(&input, &guard.prefix, v_kbps);
                        run_ffmpeg(&p1)?;
                        let p2 = build_crush_pass2_args(&input, &output, &guard.prefix, v_kbps, a_kbps);
                        run_ffmpeg(&p2)?;
                    }
                }
                Ok(output)
            })();
            let _ = tx.send(WorkerMsg::JobDone(res));
            ctx_clone.request_repaint();
        });
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.visuals_applied == Some(self.dark_mode) {
            return;
        }
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let sq = egui::Rounding::same(2.0);
        visuals.window_rounding = sq;
        visuals.widgets.noninteractive.rounding = sq;
        visuals.widgets.inactive.rounding = sq;
        visuals.widgets.hovered.rounding = sq;
        visuals.widgets.active.rounding = sq;
        visuals.widgets.open.rounding = sq;
        if self.dark_mode {
            visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.extreme_bg_color = egui::Color32::from_rgb(8, 11, 16);
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 54, 61));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 41, 55);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 65, 81));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248));
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 90, 158);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        } else {
            visuals.panel_fill = egui::Color32::from_rgb(243, 243, 243);
            visuals.extreme_bg_color = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(229, 231, 235);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        }
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(12.0);
        style.spacing.indent = 16.0;
        ctx.set_style(style);
        self.visuals_applied = Some(self.dark_mode);
    }
}

impl eframe::App for MediaforgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);

        if let Some(rx) = &self.rx {
            if let Ok(msg) = rx.try_recv() {
                self.busy = false;
                match msg {
                    WorkerMsg::Probed(Ok((path, probe))) => {
                        self.status_msg = format!("Ready: {}", path.display());
                        self.status_err = false;
                        self.input_path = Some(path);
                        self.probe = Some(probe);
                    }
                    WorkerMsg::Probed(Err(e)) | WorkerMsg::JobDone(Err(e)) => {
                        self.status_msg = e;
                        self.status_err = true;
                    }
                    WorkerMsg::JobDone(Ok(out)) => {
                        self.status_msg = format!("Exported: {}", out.display());
                        self.status_err = false;
                    }
                }
                self.rx = None;
            }
        }

        let dropped = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()));
        if let Some(p) = dropped {
            self.load_media(p, ctx);
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("MEDIAFORGE").strong().color(ACCENT_CYAN));
                ui.separator();
                if ui.button("Open Media...").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Media", &["mp4", "mkv", "mov", "webm", "avi", "mp3", "m4a", "wav"])
                        .pick_file()
                    {
                        self.load_media(p, ctx);
                    }
                }
                ui.separator();
                for (t, lbl) in [
                    (Tab::Audio, "Extract Audio"),
                    (Tab::Trim, "Lossless Trim"),
                    (Tab::Gif, "GIF Studio"),
                    (Tab::Crush, "Target-Size Crush"),
                ] {
                    if ui.selectable_label(self.tab == t, lbl).clicked() {
                        self.tab = t;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(if self.dark_mode { "Light" } else { "Dark" }).clicked() {
                        self.dark_mode = !self.dark_mode;
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.busy {
                    ui.spinner();
                    ui.colored_label(AMBER, &self.status_msg);
                } else {
                    let c = if self.status_err { ROSE } else { EMERALD };
                    ui.colored_label(c, &self.status_msg);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(probe) = self.probe.clone() else {
                ui.centered_and_justified(|ui| {
                    ui.label("Drop a video/audio file here or click 'Open Media...'");
                });
                return;
            };

            egui::Frame::group(ui.style())
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(ACCENT_CYAN, format!("Duration: {:.2}s", probe.duration_secs));
                        ui.separator();
                        ui.label(format!("Resolution: {}x{}", probe.width, probe.height));
                        ui.separator();
                        ui.label(format!("Audio Codec: {}", probe.audio_codec));
                        ui.separator();
                        ui.label(format!("Size: {:.2} MB", probe.file_size_bytes as f64 / (1024.0 * 1024.0)));
                    });
                });

            ui.add_space(10.0);
            egui::Frame::group(ui.style())
                .inner_margin(egui::Margin::same(14.0))
                .show(ui, |ui| {
                    match self.tab {
                        Tab::Audio => {
                            ui.heading("Extract Audio (AudioStrip)");
                            ui.label(format!(
                                "Detected codec '{}' -> default container .{}",
                                probe.audio_codec,
                                audio_ext_for_codec(&probe.audio_codec)
                            ));
                            ui.checkbox(&mut self.transcode_mp3, "Transcode to 192k MP3 instead of lossless copy");
                        }
                        Tab::Trim => {
                            ui.heading("Lossless Trim (VidClip -c copy)");
                            egui::Grid::new("trim_grid").num_columns(2).show(ui, |ui| {
                                ui.label("Start (HH:MM:SS or sec):");
                                ui.text_edit_singleline(&mut self.trim_start);
                                ui.end_row();
                                ui.label("End (HH:MM:SS or sec):");
                                ui.text_edit_singleline(&mut self.trim_end);
                                ui.end_row();
                            });
                        }
                        Tab::Gif => {
                            ui.heading("GIF Studio (Lanczos + Palettegen)");
                            ui.add(egui::Slider::new(&mut self.gif_fps, 5..=30).text("FPS"));
                            ui.add(egui::Slider::new(&mut self.gif_width, 160..=1080).text("Width (px)"));
                        }
                        Tab::Crush => {
                            ui.heading("Target-Size Crush (2-Pass H.264)");
                            ui.horizontal(|ui| {
                                ui.label("Target Size (e.g. 8MB, 25MB):");
                                ui.text_edit_singleline(&mut self.crush_target_mb);
                            });
                            if let Ok(mb) = parse_target_mb(&self.crush_target_mb) {
                                if let Ok((v, a)) = calc_crush_bitrates(probe.duration_secs, mb, 128.0) {
                                    ui.colored_label(
                                        EMERALD,
                                        format!("Estimated 2-pass bitrate: {v} kbps video + {a} kbps AAC audio"),
                                    );
                                }
                            }
                        }
                    }

                    ui.add_space(14.0);
                    ui.add_enabled_ui(!self.busy, |ui| {
                        if ui
                            .add(egui::Button::new("Run & Export...").fill(ACCENT_INDIGO))
                            .clicked()
                        {
                            self.run_job(ctx);
                        }
                    });
                });
        });
    }
}

pub fn run_gui(initial: Option<PathBuf>) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MEDIAFORGE â€” FFmpeg Media Studio")
            .with_inner_size([920.0, 580.0])
            .with_min_inner_size([720.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MEDIAFORGE",
        options,
        Box::new(|cc| Ok(Box::new(MediaforgeApp::new(initial, &cc.egui_ctx)))),
    )
}
