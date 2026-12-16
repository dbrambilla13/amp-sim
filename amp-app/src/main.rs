//! Amp Sim as a standalone app: the amp and its cabinet between an audio interface's input and
//! output, with its own audio settings (devices, the guitar's input, the output pair, sample
//! rate, buffer), as amp simulator apps have. Settings are saved and reopened at start.
//!
//! The sound is the plugin's: `amp_core::Amp` and the cabinet from `amp_ir`. The window shares the
//! plugin's rack interface (`amp-ui` and `amp-ui-egui`), drawn with egui (`eframe`), and the
//! audio runs on CoreAudio (WASAPI on Windows) through cpal (see `audio.rs`).

// No console window behind the app on Windows (release builds; debug ones keep it for logs).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod settings;

use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use amp_core::{Archetype, Calibration};
use amp_ir::CalibrationState;
use amp_ui::{AmpControl, Binding, Host, Rack};
use amp_ui_egui::theme::{ACCENT, BLACK, GREY, WHITE};
use eframe::egui::{self, Color32, RichText};

use audio::{DeviceInfo, Engine, Shared};
use settings::{BUFFERS, DEFAULT_INPUT_DB, Settings};

const GREEN: Color32 = Color32::from_rgb(0x6c, 0xc0, 0x6c);
const RED: Color32 = Color32::from_rgb(0xe0, 0x5a, 0x4a);
const DEFAULT_DEVICE: &str = "System default";
const BAR_H: f32 = 48.0;
const STATUS_H: f32 = 30.0;
const MARGIN: f32 = 16.0;
const SLIDER_WIDTH: f32 = 180.0;
/// How long the calibration's result stays on screen.
const MESSAGE_TIME: Duration = Duration::from_secs(6);
/// Pause after stopping audio streams before reopening them, so CoreAudio/drivers settle.
const RESTART_DELAY: Duration = Duration::from_secs(2);

fn main() -> eframe::Result {
    let rack = amp_ui_egui::natural_size();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Amp Sim")
            .with_inner_size([
                rack.x + 2.0 * MARGIN,
                rack.y + 2.0 * BAR_H + STATUS_H + 2.0 * MARGIN,
            ])
            .with_min_inner_size([800.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Amp Sim",
        options,
        Box::new(|cc| {
            amp_ui_egui::theme::apply(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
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
    /// When to reopen the audio streams after stopping them on a settings change.
    pending_restart: Option<Instant>,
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
            pending_restart: None,
            meters: (-90.0, -90.0),
        };
        if app.settings.amp.cab_ir.is_empty() {
            if let Some(first) = app.irs.first() {
                app.settings.amp.cab_ir = first.clone();
            }
        }
        app.rescan();
        app.start_engine();
        // Without working audio the settings are the first thing to see.
        app.show_audio = app.engine.is_none();
        app
    }

    fn rescan(&mut self) {
        self.inputs = audio::inputs();
        self.outputs = audio::outputs();
    }

    fn stop_engine(&mut self) {
        self.engine = None;
        self.engine_error = None;
        self.shared
            .dropouts
            .store(0, std::sync::atomic::Ordering::Relaxed);
        if let Ok(mut e) = self.shared.error.lock() {
            *e = None;
        }
    }

    /// Stop the streams and open them again with the current audio settings, then load the IR
    /// for the (possibly new) sample rate.
    fn start_engine(&mut self) {
        self.stop_engine();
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

    /// Stop the running streams now and schedule reopening them after `RESTART_DELAY`,
    /// debouncing rapid changes and giving the audio driver time to settle.
    fn schedule_restart(&mut self) {
        self.stop_engine();
        self.pending_restart = Some(Instant::now() + RESTART_DELAY);
        self.applied = self.settings.clone();
        self.settings.save();
    }

    /// Hand the window's changes to the audio thread and save them.
    fn apply(&mut self) {
        if self.settings == self.applied {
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
        if self.settings.audio != self.applied.audio {
            self.schedule_restart();
            return;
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

    fn update_meters(&mut self) {
        let (inp, out) = self.shared.take_peaks();
        let db = |p: f32| 20.0 * p.max(1e-5).log10();
        // Peak hold with a fall of about 20 dB a second at 20 frames a second.
        self.meters.0 = db(inp).max(self.meters.0 - 1.0);
        self.meters.1 = db(out).max(self.meters.1 - 1.0);
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        let stream_error = self.shared.error.lock().ok().and_then(|e| e.clone());
        let error = self.engine_error.clone().or(stream_error);
        let dropouts = self
            .shared
            .dropouts
            .load(std::sync::atomic::Ordering::Relaxed);
        ui.horizontal_centered(|ui| {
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
                        .small()
                        .color(GREEN),
                    );
                    ui.label(
                        RichText::new(format!(
                            "·  In: {} (input {} of {})  ·  Out: {} (outputs {}–{})",
                            r.input,
                            self.settings.audio.input_channel + 1,
                            r.input_channels,
                            r.output,
                            self.settings.audio.output_channel + 1,
                            (self.settings.audio.output_channel + 2)
                                .min(r.output_channels as usize),
                        ))
                        .small()
                        .color(GREY),
                    );
                }
                (_, Some(err)) => {
                    ui.label(RichText::new(format!("No audio: {err}")).small().color(RED));
                }
                (None, None) if self.pending_restart.is_some() => {
                    ui.label(RichText::new("Restarting audio…").small().color(GREY));
                }
                (None, None) => {}
            }
            if dropouts > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{dropouts} dropouts: if you hear clicks, choose a larger buffer"
                        ))
                        .small()
                        .color(ACCENT),
                    );
                });
            }
        });
    }

    fn audio_settings(&mut self, ui: &mut egui::Ui) {
        let a = &mut self.settings.audio;
        let device_combo = |ui: &mut egui::Ui,
                            id: &str,
                            list: &[DeviceInfo],
                            value: &mut Option<String>,
                            width: f32| {
            let shown = value.clone().unwrap_or_else(|| DEFAULT_DEVICE.into());
            egui::ComboBox::from_id_salt(id)
                .width(width)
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
            .num_columns(6)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                caption(ui, "INPUT DEVICE");
                device_combo(ui, "in-dev", &self.inputs, &mut a.input, 180.0);

                caption(ui, "OUTPUT DEVICE");
                device_combo(ui, "out-dev", &self.outputs, &mut a.output, 180.0);

                caption(ui, "SAMPLE RATE");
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
                    .width(130.0)
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut a.sample_rate, None, "Device default");
                        for r in rates {
                            ui.selectable_value(&mut a.sample_rate, Some(r), format!("{r} Hz"));
                        }
                    });
                ui.end_row();

                caption(ui, "GUITAR ON");
                egui::ComboBox::from_id_salt("in-ch")
                    .width(180.0)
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

                caption(ui, "OUTPUTS");
                let pair = |first: usize| {
                    if first + 1 < out_channels {
                        format!("{}–{}", first + 1, first + 2)
                    } else {
                        format!("{}", first + 1)
                    }
                };
                egui::ComboBox::from_id_salt("out-ch")
                    .width(180.0)
                    .selected_text(pair(a.output_channel))
                    .show_ui(ui, |ui| {
                        for first in (0..out_channels).step_by(2) {
                            ui.selectable_value(&mut a.output_channel, first, pair(first));
                        }
                    });

                caption(ui, "BUFFER");
                egui::ComboBox::from_id_salt("buffer")
                    .width(130.0)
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
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Rescan devices").clicked() {
                self.rescan();
            }
            if ui.button("Restart audio").clicked() {
                self.schedule_restart();
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Lower buffer: less latency, more CPU. If you hear clicks, raise it. \
                     macOS asks for microphone access the first time: allow it.",
                )
                .small()
                .color(GREY),
            );
        });
    }

    /// Take a finished calibration: set Input or Output and say what happened.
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
}

impl Host for App {
    fn value(&self, binding: Binding) -> f32 {
        let amp = &self.settings.amp;
        let k = amp.knobs();
        match binding {
            Binding::Amp(control) => match control {
                AmpControl::Gain => k.gain / 10.0,
                AmpControl::Bass => k.bass / 10.0,
                AmpControl::Mid => k.mid / 10.0,
                AmpControl::Treble => k.treble / 10.0,
                AmpControl::Presence => k.presence / 10.0,
                AmpControl::Master => k.master / 10.0,
            },
            Binding::Jumped => f32::from(u8::from(amp.jumped)),
            Binding::PedalOn => f32::from(u8::from(amp.pedal.on)),
            Binding::PedalDrive => amp.pedal.drive / 10.0,
            Binding::PedalTone => amp.pedal.tone / 10.0,
            Binding::PedalLevel => amp.pedal.level / 10.0,
            Binding::CabOn => f32::from(u8::from(amp.cab)),
        }
    }

    fn default_value(&self, binding: Binding) -> f32 {
        match binding {
            Binding::Jumped | Binding::PedalOn => 0.0,
            Binding::CabOn => 1.0,
            _ => 0.5,
        }
    }

    fn begin(&mut self, _: Binding) {}

    fn set(&mut self, binding: Binding, value: f32) {
        let amp = &mut self.settings.amp;
        let knob = (value * 10.0).clamp(0.0, 10.0);
        let on = value > 0.5;
        match binding {
            Binding::Amp(control) => {
                let k = amp.knobs_mut();
                match control {
                    AmpControl::Gain => k.gain = knob,
                    AmpControl::Bass => k.bass = knob,
                    AmpControl::Mid => k.mid = knob,
                    AmpControl::Treble => k.treble = knob,
                    AmpControl::Presence => k.presence = knob,
                    AmpControl::Master => k.master = knob,
                }
            }
            Binding::Jumped => amp.jumped = on,
            Binding::PedalOn => amp.pedal.on = on,
            Binding::PedalDrive => amp.pedal.drive = knob,
            Binding::PedalTone => amp.pedal.tone = knob,
            Binding::PedalLevel => amp.pedal.level = knob,
            Binding::CabOn => amp.cab = on,
        }
    }

    fn end(&mut self, _: Binding) {}

    fn archetype(&self) -> Archetype {
        self.settings.amp.style.archetype()
    }

    fn set_archetype(&mut self, archetype: Archetype) {
        self.settings.amp.style = archetype.into();
    }

    fn rack(&self) -> Rack {
        self.settings.amp.rack()
    }

    fn set_rack(&mut self, rack: Rack) {
        self.settings.amp.rack = rack.to_bits();
    }

    fn irs(&self) -> &[String] {
        &self.irs
    }

    fn ir(&self) -> String {
        self.settings.amp.cab_ir.clone()
    }

    fn select_ir(&mut self, name: &str) {
        self.settings.amp.cab_ir = name.to_owned();
    }

    fn rescan_irs(&mut self) {
        self.irs = amp_ir::list_irs(&self.ir_dir);
    }

    fn open_ir_folder(&self) {
        amp_ir::reveal(&self.ir_dir);
    }

    fn ir_status(&self) -> String {
        if self.irs.is_empty() {
            format!("No IR yet: put .wav files in {}", self.ir_dir.display())
        } else {
            self.shared.cab.status()
        }
    }
}

fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().color(GREY));
}

fn db_slider(ui: &mut egui::Ui, value: &mut f32, range: RangeInclusive<f32>, default: f32) {
    ui.spacing_mut().slider_width = SLIDER_WIDTH;
    let response = ui
        .add(
            egui::Slider::new(value, range)
                .step_by(0.1)
                .fixed_decimals(1)
                .suffix(" dB"),
        )
        .on_hover_text("Double-click to reset");
    if response.double_clicked() {
        *value = default;
    }
}

fn auto_button(
    ui: &mut egui::Ui,
    state: CalibrationState,
    hover: &str,
    message: &mut Option<(String, Instant)>,
    start: impl FnOnce(),
) {
    let label = match state {
        CalibrationState::Listening(progress) => format!(
            "Play! {:.0} s",
            amp_core::CALIBRATION_SECONDS * (1.0 - progress)
        ),
        _ => "AUTO".to_string(),
    };
    if ui
        .button(RichText::new(label).color(ACCENT))
        .on_hover_text(hover)
        .clicked()
    {
        *message = None;
        start();
    }
}

fn meter(ui: &mut egui::Ui, label: &str, level: f32) {
    let fill = ((level + 60.0) / 60.0).clamp(0.0, 1.0);
    let color = if level >= -0.1 {
        RED
    } else if level > -12.0 {
        ACCENT
    } else {
        GREEN
    };
    ui.add(
        egui::ProgressBar::new(fill)
            .desired_width(96.0)
            .desired_height(16.0)
            .fill(color)
            .text(if level <= -59.0 {
                "—".to_string()
            } else {
                format!("{level:.0} dB")
            }),
    );
    caption(ui, label);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shared.cab.collect();
        self.collect_calibration();
        self.update_meters();

        let in_state = self.shared.levels.state();
        let out_state = self.shared.levels.output_state();
        if matches!(in_state, CalibrationState::Listening(_))
            || matches!(out_state, CalibrationState::Listening(_))
        {
            ctx.request_repaint();
        }

        let bar_frame = egui::Frame::new()
            .fill(BLACK)
            .inner_margin(egui::Margin::symmetric(MARGIN as i8, 0));

        egui::TopBottomPanel::top("input")
            .exact_height(BAR_H)
            .frame(bar_frame)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("AMP SIM").strong().size(17.0).color(WHITE));
                    ui.add_space(24.0);
                    caption(ui, "INPUT");
                    db_slider(
                        ui,
                        &mut self.settings.amp.input_db,
                        -12.0..=30.0,
                        DEFAULT_INPUT_DB,
                    );
                    auto_button(
                        ui,
                        in_state,
                        "Listen for a few seconds and set Input: strum as hard as you play",
                        &mut self.message,
                        || self.shared.levels.start_calibration(),
                    );
                    let note = match &self.message {
                        Some((text, at)) if at.elapsed() < MESSAGE_TIME => Some(text.clone()),
                        _ => None,
                    };
                    if let Some(note) = note {
                        ui.label(RichText::new(note).small().color(ACCENT));
                    }
                    // Right to left: added from the window's edge inwards.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = RichText::new("Audio settings").color(if self.show_audio {
                            ACCENT
                        } else {
                            WHITE
                        });
                        if ui.button(label).clicked() {
                            self.show_audio = !self.show_audio;
                        }
                        ui.add_space(12.0);
                        meter(ui, "OUT", self.meters.1);
                        ui.add_space(8.0);
                        meter(ui, "IN", self.meters.0);
                    });
                });
            });

        egui::TopBottomPanel::top("status")
            .exact_height(STATUS_H)
            .frame(bar_frame)
            .show(ctx, |ui| self.status_bar(ui));

        if self.show_audio {
            let settings_frame = egui::Frame::new()
                .fill(BLACK)
                .inner_margin(egui::Margin::symmetric(MARGIN as i8, 10));
            egui::TopBottomPanel::top("audio-settings")
                .frame(settings_frame)
                .show(ctx, |ui| self.audio_settings(ui));
        }

        egui::TopBottomPanel::bottom("output")
            .exact_height(BAR_H)
            .frame(bar_frame)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    caption(ui, "SPEAKER LOAD");
                    ui.checkbox(&mut self.settings.amp.speaker_load, "")
                        .on_hover_text("Off when a real cabinet follows the amp");
                    ui.add_space(24.0);
                    caption(ui, "OUTPUT");
                    let output_db = &mut self.settings.amp.knobs_mut().output_db;
                    db_slider(
                        ui,
                        output_db,
                        amp_core::OUTPUT_DB_RANGE.0..=amp_core::OUTPUT_DB_RANGE.1,
                        0.0,
                    );
                    auto_button(
                        ui,
                        out_state,
                        "Listen for a few seconds and set Output to the common level: \
                         play as you will play",
                        &mut self.message,
                        || self.shared.levels.start_output_calibration(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        caption(
                            ui,
                            "Knobs: drag up or down, Shift for finer, double-click to reset",
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BLACK).inner_margin(MARGIN))
            .show(ctx, |ui| amp_ui_egui::rack(ui, self));

        self.apply();
        if let Some(at) = self.pending_restart {
            let now = Instant::now();
            if now >= at {
                self.pending_restart = None;
                self.start_engine();
            } else {
                ctx.request_repaint_after(at - now);
            }
        }
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amp_ui::ModuleKind;

    fn test_app() -> App {
        let settings = Settings::default();
        let shared = Arc::new(Shared::new(settings.amp.live()));
        App {
            applied: settings.clone(),
            settings,
            message: None,
            shared,
            engine: None,
            engine_error: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            ir_dir: PathBuf::from("."),
            irs: vec!["cab.wav".to_owned()],
            show_audio: false,
            pending_restart: None,
            meters: (-90.0, -90.0),
        }
    }

    #[test]
    fn host_updates_knobs_archetype_rack_and_ir() {
        let mut app = test_app();
        assert_eq!(app.archetype(), Archetype::AmericanClean);

        app.set_archetype(Archetype::ModernHighGain);
        assert_eq!(app.archetype(), Archetype::ModernHighGain);

        app.set(Binding::Amp(AmpControl::Gain), 0.75);
        assert!((app.value(Binding::Amp(AmpControl::Gain)) - 0.75).abs() < 1e-6);
        assert!((app.settings.amp.modern.gain - 7.5).abs() < 1e-5);

        // Switching style preserves each style's own knobs.
        app.set_archetype(Archetype::BritishCrunch);
        assert!((app.value(Binding::Amp(AmpControl::Gain)) - 0.5).abs() < 1e-6);

        app.set(Binding::PedalOn, 1.0);
        assert!(app.settings.amp.pedal.on);
        assert!(app.settings.amp.live().controls.overdrive.on);

        let mut rack = app.rack();
        assert!(rack.remove(0));
        app.set_rack(rack);
        assert!(!app.rack().contains(ModuleKind::Overdrive));
        assert!(!app.settings.amp.live().controls.overdrive.on);

        app.select_ir("cab.wav");
        assert_eq!(app.ir(), "cab.wav");
    }
}
