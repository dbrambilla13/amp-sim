//! Amp Sim as a standalone app: the amp and its cabinet between an audio interface's input and
//! output, with its own audio settings (devices, the guitar's input, the output pair, sample
//! rate, buffer), as amp simulator apps have. Settings are saved and reopened at start.
//!
//! The sound is the plugin's: `amp_core::Amp` and the cabinet from `amp_ir`. The window is egui
//! (eframe), the audio CoreAudio through cpal (see `audio.rs`).

mod audio;
mod settings;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use amp_core::Calibration;
use amp_ir::CalibrationState;
use eframe::egui::{self, Color32, RichText};

use audio::{DeviceInfo, Engine, Shared};
use settings::{BUFFERS, DEFAULT_INPUT_DB, Settings, Style};

const AMBER: Color32 = Color32::from_rgb(0xe8, 0xb0, 0x4a);
const GREEN: Color32 = Color32::from_rgb(0x6c, 0xc0, 0x6c);
const RED: Color32 = Color32::from_rgb(0xe0, 0x5a, 0x4a);
const NO_IR: &str = "None";
const DEFAULT_DEVICE: &str = "System default";
/// How long the calibration's result stays on screen.
const MESSAGE_TIME: Duration = Duration::from_secs(6);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Amp Sim")
            .with_inner_size([500.0, 760.0])
            .with_min_inner_size([460.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native("Amp Sim", options, Box::new(|_cc| Ok(Box::new(App::new()))))
}

struct App {
    settings: Settings,
    /// The last calibration's outcome, and when it came.
    message: Option<(String, Instant)>,
    /// The settings as last applied, to see what the window changed.
    applied: Settings,
    shared: Arc<Shared>,
    engine: Option<Engine>,
    engine_error: Option<String>,
    inputs: Vec<DeviceInfo>,
    outputs: Vec<DeviceInfo>,
    ir_dir: PathBuf,
    irs: Vec<String>,
    show_audio: bool,
    /// Meter readings in dBFS, falling slowly.
    meters: (f32, f32),
}

impl App {
    fn new() -> Self {
        let settings = Settings::load();
        let shared = Arc::new(Shared::new(settings.amp.live()));
        let ir_dir = amp_ir::ir_dir();
        let mut app = Self {
            applied: settings.clone(),
            settings,
            message: None,
            shared,
            engine: None,
            engine_error: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            irs: amp_ir::list_irs(&ir_dir),
            ir_dir,
            show_audio: false,
            meters: (-90.0, -90.0),
        };
        if app.settings.amp.cab_ir.is_empty() {
            if let Some(first) = app.irs.first() {
                app.settings.amp.cab_ir = first.clone();
            }
        }
        app.rescan();
        app.restart();
        // Without working audio the settings are the first thing to see.
        app.show_audio = app.engine.is_none();
        app
    }

    fn rescan(&mut self) {
        self.inputs = audio::inputs();
        self.outputs = audio::outputs();
    }

    /// Stop the streams and open them again with the current audio settings, then load the IR
    /// for the (possibly new) sample rate.
    fn restart(&mut self) {
        self.engine = None;
        if let Ok(mut e) = self.shared.error.lock() {
            *e = None;
        }
        match Engine::start(&self.settings.audio, self.shared.clone()) {
            Ok(engine) => {
                self.engine = Some(engine);
                self.engine_error = None;
            }
            Err(err) => self.engine_error = Some(err),
        }
        self.shared
            .cab
            .select(&self.ir_dir, &self.settings.amp.cab_ir);
        self.applied = self.settings.clone();
        self.settings.save();
    }

    /// Hand the window's changes to the audio thread and save them.
    fn apply(&mut self) {
        if self.settings == self.applied {
            return;
        }
        if self.settings.audio != self.applied.audio {
            self.restart();
            return;
        }
        if self.settings.amp.cab_ir != self.applied.amp.cab_ir {
            self.shared
                .cab
                .select(&self.ir_dir, &self.settings.amp.cab_ir);
        }
        if let Ok(mut c) = self.shared.controls.lock() {
            *c = self.settings.amp.live();
        }
        self.applied = self.settings.clone();
        self.settings.save();
    }

    fn device<'a>(list: &'a [DeviceInfo], name: &Option<String>) -> Option<&'a DeviceInfo> {
        match name {
            Some(n) => list.iter().find(|d| d.name == *n),
            None => None,
        }
    }

    fn status(&mut self, ui: &mut egui::Ui) {
        let (inp, out) = self.shared.take_peaks();
        let db = |p: f32| 20.0 * p.max(1e-5).log10();
        // Peak hold with a fall of about 20 dB a second at 20 frames a second.
        self.meters.0 = db(inp).max(self.meters.0 - 1.0);
        self.meters.1 = db(out).max(self.meters.1 - 1.0);

        let stream_error = self.shared.error.lock().ok().and_then(|e| e.clone());
        let error = self.engine_error.clone().or(stream_error);
        match (&self.engine, error) {
            (Some(engine), None) => {
                let r = &engine.running;
                let buffer = r
                    .buffer
                    .map_or("device buffer".to_string(), |b| format!("{b} samples"));
                ui.label(
                    RichText::new(format!(
                        "Running: {} Hz, {buffer}, about {:.0} ms",
                        r.sample_rate, r.latency_ms
                    ))
                    .color(GREEN),
                );
                ui.label(
                    RichText::new(format!(
                        "In: {} (input {} of {}). Out: {} (outputs {}–{}).",
                        r.input,
                        self.settings.audio.input_channel + 1,
                        r.input_channels,
                        r.output,
                        self.settings.audio.output_channel + 1,
                        (self.settings.audio.output_channel + 2).min(r.output_channels as usize),
                    ))
                    .small()
                    .weak(),
                );
            }
            (_, Some(err)) => {
                ui.label(RichText::new(format!("No audio: {err}")).color(RED));
            }
            (None, None) => {}
        }
        let meter = |ui: &mut egui::Ui, label: &str, level: f32| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).monospace());
                let fill = ((level + 60.0) / 60.0).clamp(0.0, 1.0);
                let color = if level >= -0.1 {
                    RED
                } else if level > -12.0 {
                    AMBER
                } else {
                    GREEN
                };
                ui.add(
                    egui::ProgressBar::new(fill)
                        .desired_width(300.0)
                        .fill(color)
                        .text(if level <= -59.0 {
                            "—".to_string()
                        } else {
                            format!("{level:.0} dB")
                        }),
                );
            });
        };
        meter(ui, "In ", self.meters.0);
        meter(ui, "Out", self.meters.1);
        let dropouts = self
            .shared
            .dropouts
            .load(std::sync::atomic::Ordering::Relaxed);
        if dropouts > 0 {
            ui.label(
                RichText::new(format!(
                    "{dropouts} dropouts: if you hear clicks, choose a larger buffer"
                ))
                .small()
                .color(AMBER),
            );
        }
    }

    fn audio_settings(&mut self, ui: &mut egui::Ui) {
        let a = &mut self.settings.audio;
        let device_combo =
            |ui: &mut egui::Ui, id: &str, list: &[DeviceInfo], value: &mut Option<String>| {
                let shown = value.clone().unwrap_or_else(|| DEFAULT_DEVICE.into());
                egui::ComboBox::from_id_salt(id)
                    .width(280.0)
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(value, None, DEFAULT_DEVICE);
                        for d in list {
                            ui.selectable_value(value, Some(d.name.clone()), &d.name);
                        }
                    });
            };
        let in_dev = Self::device(&self.inputs, &a.input).cloned();
        let out_dev = Self::device(&self.outputs, &a.output).cloned();
        let running = self.engine.as_ref().map(|e| e.running.clone());
        // Channel counts: the chosen device's, else what the running default opened, else 2.
        let in_channels = in_dev
            .as_ref()
            .map(|d| d.channels)
            .or(running.as_ref().map(|r| r.input_channels))
            .unwrap_or(2)
            .max(1) as usize;
        let out_channels = out_dev
            .as_ref()
            .map(|d| d.channels)
            .or(running.as_ref().map(|r| r.output_channels))
            .unwrap_or(2)
            .max(1) as usize;

        egui::Grid::new("audio")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.label("Input device");
                device_combo(ui, "in-dev", &self.inputs, &mut a.input);
                ui.end_row();

                ui.label("Guitar on");
                egui::ComboBox::from_id_salt("in-ch")
                    .width(280.0)
                    .selected_text(format!("Input {}", a.input_channel + 1))
                    .show_ui(ui, |ui| {
                        for ch in 0..in_channels {
                            ui.selectable_value(
                                &mut a.input_channel,
                                ch,
                                format!("Input {}", ch + 1),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Output device");
                device_combo(ui, "out-dev", &self.outputs, &mut a.output);
                ui.end_row();

                ui.label("Outputs");
                let pair = |first: usize| {
                    if first + 1 < out_channels {
                        format!("{}–{}", first + 1, first + 2)
                    } else {
                        format!("{}", first + 1)
                    }
                };
                egui::ComboBox::from_id_salt("out-ch")
                    .width(280.0)
                    .selected_text(pair(a.output_channel))
                    .show_ui(ui, |ui| {
                        for first in (0..out_channels).step_by(2) {
                            ui.selectable_value(&mut a.output_channel, first, pair(first));
                        }
                    });
                ui.end_row();

                ui.label("Sample rate");
                let rates: Vec<u32> = audio::RATES
                    .iter()
                    .copied()
                    .filter(|r| in_dev.as_ref().is_none_or(|d| d.rates.contains(r)))
                    .filter(|r| out_dev.as_ref().is_none_or(|d| d.rates.contains(r)))
                    .collect();
                let shown = a
                    .sample_rate
                    .map_or("Device default".to_string(), |r| format!("{r} Hz"));
                egui::ComboBox::from_id_salt("rate")
                    .width(280.0)
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.sample_rate, None, "Device default");
                        for r in rates {
                            ui.selectable_value(&mut a.sample_rate, Some(r), format!("{r} Hz"));
                        }
                    });
                ui.end_row();

                ui.label("Buffer");
                egui::ComboBox::from_id_salt("buffer")
                    .width(280.0)
                    .selected_text(format!("{} samples", a.buffer))
                    .show_ui(ui, |ui| {
                        for b in BUFFERS {
                            ui.selectable_value(&mut a.buffer, b, format!("{b} samples"));
                        }
                    });
                ui.end_row();
            });
        // A device with fewer channels than the saved choice: fall back to the first.
        if a.input_channel >= in_channels {
            a.input_channel = 0;
        }
        if a.output_channel >= out_channels {
            a.output_channel = 0;
        }
        ui.horizontal(|ui| {
            if ui.button("Rescan devices").clicked() {
                self.rescan();
            }
            if ui.button("Restart audio").clicked() {
                self.restart();
            }
        });
        ui.label(
            RichText::new(
                "Lower buffer: less latency, more CPU. If you hear clicks, raise it. \
                 macOS asks for microphone access the first time: allow it.",
            )
            .small()
            .weak(),
        );
    }

    /// Take a finished calibration: set Input and say what happened.
    fn collect_calibration(&mut self) {
        if let Some(result) = self.shared.levels.take_calibration() {
            let text = match result {
                Calibration::InputDb(db) => {
                    self.settings.amp.input_db = (db * 10.0).round() / 10.0;
                    format!("Input set to {db:+.1} dB")
                }
                Calibration::OutputChangeDb(db) => {
                    let (lo, hi) = amp_core::OUTPUT_DB_RANGE;
                    let k = self.settings.amp.knobs_mut();
                    k.output_db = ((k.output_db + db) * 10.0)
                        .round()
                        .clamp(lo * 10.0, hi * 10.0)
                        / 10.0;
                    format!("Output changed by {db:+.1} dB")
                }
                Calibration::Silent => {
                    "No signal: check the input and play during the count".to_string()
                }
            };
            self.message = Some((text, Instant::now()));
        }
    }

    fn amp_controls(&mut self, ui: &mut egui::Ui) {
        let amp = &mut self.settings.amp;
        let levels = &self.shared.levels;
        let message = &mut self.message;
        ui.horizontal(|ui| {
            for (style, label) in Style::ALL {
                ui.selectable_value(&mut amp.style, style, label);
            }
        });
        ui.add_space(10.0);
        ui.spacing_mut().slider_width = 280.0;
        egui::Grid::new("controls")
            .num_columns(3)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                let row = |ui: &mut egui::Ui,
                           name: &str,
                           value: &mut f32,
                           range: std::ops::RangeInclusive<f32>,
                           default: f32,
                           unit: &str| {
                    ui.label(name);
                    let r = ui.add(
                        egui::Slider::new(value, range)
                            .step_by(0.1)
                            .fixed_decimals(1)
                            .suffix(unit),
                    );
                    if r.double_clicked() {
                        *value = default;
                    }
                };
                row(
                    ui,
                    "Input",
                    &mut amp.input_db,
                    -12.0..=30.0,
                    DEFAULT_INPUT_DB,
                    " dB",
                );
                let label = match levels.state() {
                    CalibrationState::Listening(progress) => format!(
                        "Play! {:.0} s",
                        amp_core::CALIBRATION_SECONDS * (1.0 - progress)
                    ),
                    _ => "Auto".to_string(),
                };
                if ui
                    .button(label)
                    .on_hover_text(
                        "Listen for a few seconds and set Input: strum as hard as you play",
                    )
                    .clicked()
                {
                    *message = None;
                    levels.start_calibration();
                }
                ui.end_row();
                let k = amp.knobs_mut();
                for (name, value) in [
                    ("Gain", &mut k.gain),
                    ("Bass", &mut k.bass),
                    ("Mid", &mut k.mid),
                    ("Treble", &mut k.treble),
                    ("Presence", &mut k.presence),
                    ("Master", &mut k.master),
                ] {
                    row(ui, name, value, 0.0..=10.0, 5.0, "");
                    ui.end_row();
                }
                row(
                    ui,
                    "Output",
                    &mut k.output_db,
                    amp_core::OUTPUT_DB_RANGE.0..=amp_core::OUTPUT_DB_RANGE.1,
                    0.0,
                    " dB",
                );
                let label = match levels.output_state() {
                    CalibrationState::Listening(progress) => format!(
                        "Play! {:.0} s",
                        amp_core::CALIBRATION_SECONDS * (1.0 - progress)
                    ),
                    _ => "Auto".to_string(),
                };
                if ui
                    .button(label)
                    .on_hover_text(
                        "Listen for a few seconds and set Output to the common level: \
                         play as you will play",
                    )
                    .clicked()
                {
                    *message = None;
                    levels.start_output_calibration();
                }
                ui.end_row();
            });
        let note = match &*message {
            Some((text, at)) if at.elapsed() < MESSAGE_TIME => Some(text.clone()),
            _ => None,
        };
        if let Some(note) = note {
            ui.label(RichText::new(note).small().color(AMBER));
        }
        ui.add_space(8.0);
        ui.checkbox(
            &mut amp.speaker_load,
            "Speaker load (off with a real cabinet)",
        );
        if amp.style == Style::Crunch {
            ui.checkbox(&mut amp.jumped, "Jumped inputs (both channels)");
        }
    }

    /// The overdrive pedal in front of the amp.
    fn pedal(&mut self, ui: &mut egui::Ui) {
        let pedal = &mut self.settings.amp.pedal;
        ui.checkbox(&mut pedal.on, "Green overdrive (in front of the amp)");
        if !pedal.on {
            return;
        }
        egui::Grid::new("pedal")
            .num_columns(2)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                for (name, value) in [
                    ("Drive", &mut pedal.drive),
                    ("Tone", &mut pedal.tone),
                    ("Level", &mut pedal.level),
                ] {
                    ui.label(name);
                    let r = ui.add(
                        egui::Slider::new(value, 0.0..=10.0)
                            .step_by(0.1)
                            .fixed_decimals(1),
                    );
                    if r.double_clicked() {
                        *value = 5.0;
                    }
                    ui.end_row();
                }
            });
    }

    fn cabinet(&mut self, ui: &mut egui::Ui) {
        let amp = &mut self.settings.amp;
        ui.horizontal(|ui| {
            ui.checkbox(&mut amp.cab, "Cabinet");
            let shown = if amp.cab_ir.is_empty() {
                NO_IR.to_string()
            } else {
                amp.cab_ir.clone()
            };
            egui::ComboBox::from_id_salt("cab-ir")
                .width(220.0)
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut amp.cab_ir, String::new(), NO_IR);
                    for name in &self.irs {
                        ui.selectable_value(&mut amp.cab_ir, name.clone(), name);
                    }
                });
            if ui
                .button("↻")
                .on_hover_text("Read the folder again")
                .clicked()
            {
                self.irs = amp_ir::list_irs(&self.ir_dir);
            }
            if ui
                .button("Folder")
                .on_hover_text("Open the IR folder")
                .clicked()
            {
                let opener = if cfg!(target_os = "macos") {
                    "open"
                } else {
                    "xdg-open"
                };
                let _ = std::process::Command::new(opener).arg(&self.ir_dir).spawn();
            }
        });
        let hint = if self.irs.is_empty() {
            format!("No IR yet: put .wav files in {}", self.ir_dir.display())
        } else {
            self.shared.cab.status()
        };
        ui.label(RichText::new(hint).small().weak());
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shared.cab.collect();
        self.collect_calibration();
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("Amp Sim").color(AMBER).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.toggle_value(&mut self.show_audio, "Audio settings");
                    });
                });
                ui.add_space(4.0);
                self.status(ui);
                if self.show_audio {
                    ui.add_space(6.0);
                    ui.group(|ui| self.audio_settings(ui));
                }
                ui.add_space(10.0);
                self.pedal(ui);
                ui.add_space(6.0);
                ui.separator();
                self.amp_controls(ui);
                ui.add_space(10.0);
                ui.separator();
                self.cabinet(ui);
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Double-click a slider to reset it.")
                        .small()
                        .weak(),
                );
            });
        });
        self.apply();
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}
