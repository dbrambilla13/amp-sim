//! The plugin window: the input channel, the style, one row per control in the amp's order, then
//! the cabinet. Every control is a host parameter, so automation, undo and the host's generic
//! view stay in step with it; the IR choice is saved with the project instead. Each style has
//! its own knobs and Output, so the rows show the chosen style's. Auto next to Input listens to
//! the guitar and sets Input.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nih_plug::prelude::*;
use nih_plug_egui::egui::{self, Color32, RichText};
use nih_plug_egui::{EguiState, create_egui_editor, widgets::ParamSlider};

use crate::{AmpParams, InputChannel, Style};
use amp_core::Calibration;
use amp_ir::{self as cab, CabShared, CalibrationState, LevelShared};

pub const WIDTH: u32 = 480;
pub const HEIGHT: u32 = 700;

const AMBER: Color32 = Color32::from_rgb(0xe8, 0xb0, 0x4a);
const NO_IR: &str = "None";
const SLIDER_WIDTH: f32 = 240.0;
/// How long the calibration's result stays on screen.
const MESSAGE_TIME: Duration = Duration::from_secs(6);

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(WIDTH, HEIGHT)
}

/// The window's own state: the IR folder and the files found in it.
struct Gui {
    dir: PathBuf,
    irs: Vec<String>,
    /// The last calibration's outcome, and when it came.
    message: Option<(String, Instant)>,
}

impl Gui {
    fn rescan(&mut self) {
        self.irs = cab::list_irs(&self.dir);
    }
}

/// A row of buttons for an enum parameter, one per choice.
fn choices<T: Enum + PartialEq + Copy + Send + Sync + 'static>(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    param: &EnumParam<T>,
    options: &[(T, &str)],
) {
    for &(value, label) in options {
        let selected = param.value() == value;
        if ui.selectable_label(selected, label).clicked() && !selected {
            setter.begin_set_parameter(param);
            setter.set_parameter(param, value);
            setter.end_set_parameter(param);
        }
    }
}

fn checkbox(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    param: &BoolParam,
    label: &str,
) -> egui::Response {
    let mut value = param.value();
    let response = ui.checkbox(&mut value, label);
    if response.changed() {
        setter.begin_set_parameter(param);
        setter.set_parameter(param, value);
        setter.end_set_parameter(param);
    }
    response
}

/// Open `dir` in the Finder (or the desktop's file manager).
fn reveal(dir: &std::path::Path) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener).arg(dir).spawn();
}

/// What the window says about a finished calibration.
fn calibration_message(result: Calibration) -> String {
    match result {
        Calibration::InputDb(db) => format!("Input set to {db:+.1} dB"),
        Calibration::Silent => "No signal: check the input and play during the count".into(),
    }
}

pub fn create(
    params: Arc<AmpParams>,
    shared: Arc<CabShared>,
    levels: Arc<LevelShared>,
) -> Option<Box<dyn Editor>> {
    let gui = Gui {
        dir: cab::ir_dir(),
        irs: Vec::new(),
        message: None,
    };
    create_egui_editor(
        params.editor_state.clone(),
        gui,
        |_, gui| gui.rescan(),
        move |ctx, setter, gui| {
            shared.collect();
            if let Some(result) = levels.take_calibration() {
                if let Calibration::InputDb(db) = result {
                    setter.begin_set_parameter(&params.input_db);
                    setter.set_parameter(&params.input_db, db);
                    setter.end_set_parameter(&params.input_db);
                }
                gui.message = Some((calibration_message(result), Instant::now()));
            }
            let listening = match levels.state() {
                CalibrationState::Listening(progress) => Some(progress),
                _ => None,
            };
            if listening.is_some() {
                ctx.request_repaint();
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(4.0);
                ui.heading(RichText::new("Amp Sim").color(AMBER).strong());
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Guitar on");
                    choices(
                        ui,
                        setter,
                        &params.input_channel,
                        &[
                            (InputChannel::One, "Input 1"),
                            (InputChannel::Two, "Input 2"),
                        ],
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    choices(
                        ui,
                        setter,
                        &params.style,
                        &[
                            (Style::Chime, "British Chime"),
                            (Style::Clean, "American Clean"),
                            (Style::Crunch, "British Crunch"),
                            (Style::Lead, "British Lead"),
                            (Style::Boutique, "Boutique Crunch"),
                            (Style::Modern, "Modern High Gain"),
                        ],
                    );
                });
                ui.add_space(10.0);

                egui::Grid::new("controls")
                    .num_columns(3)
                    .spacing([16.0, 10.0])
                    .show(ui, |ui| {
                        let slider = |ui: &mut egui::Ui, name: &str, param: &FloatParam| {
                            ui.label(name);
                            ui.add(ParamSlider::for_param(param, setter).with_width(SLIDER_WIDTH));
                        };
                        let row = |ui: &mut egui::Ui, name: &str, param: &FloatParam| {
                            slider(ui, name, param);
                            ui.end_row();
                        };
                        slider(ui, "Input", &params.input_db);
                        match listening {
                            Some(progress) => {
                                let left = amp_core::CALIBRATION_SECONDS * (1.0 - progress);
                                if ui
                                    .button(format!("Play! {left:.0} s"))
                                    .on_hover_text("Strum as hard as you play")
                                    .clicked()
                                {
                                    levels.start_calibration();
                                }
                            }
                            None => {
                                if ui
                                    .button("Auto")
                                    .on_hover_text(
                                        "Listen for a few seconds and set Input: \
                                         strum as hard as you play",
                                    )
                                    .clicked()
                                {
                                    gui.message = None;
                                    levels.start_calibration();
                                }
                            }
                        }
                        ui.end_row();
                        let k = params.knobs(params.style.value());
                        row(ui, "Gain", &k.gain);
                        row(ui, "Bass", &k.bass);
                        row(ui, "Mid", &k.mid);
                        row(ui, "Treble", &k.treble);
                        row(ui, "Presence", &k.presence);
                        row(ui, "Master", &k.master);
                        row(ui, "Output", &k.output_db);
                    });
                let note = match &gui.message {
                    Some((text, at)) if at.elapsed() < MESSAGE_TIME => Some(text.clone()),
                    _ => None,
                };
                if let Some(note) = note {
                    ui.label(RichText::new(note).small().color(AMBER));
                }
                ui.add_space(10.0);
                checkbox(
                    ui,
                    setter,
                    &params.speaker_load,
                    "Speaker load (off with a real cabinet)",
                );
                if params.style.value() == Style::Crunch {
                    checkbox(ui, setter, &params.jumped, "Jumped inputs (both channels)");
                }

                ui.add_space(12.0);
                ui.separator();
                checkbox(
                    ui,
                    setter,
                    &params.od_on,
                    "Green overdrive (in front of the amp)",
                );
                if params.od_on.value() {
                    egui::Grid::new("pedal")
                        .num_columns(2)
                        .spacing([16.0, 10.0])
                        .show(ui, |ui| {
                            for (name, param) in [
                                ("Drive", &params.od_drive),
                                ("Tone", &params.od_tone),
                                ("Level", &params.od_level),
                            ] {
                                ui.label(name);
                                ui.add(
                                    ParamSlider::for_param(param, setter).with_width(SLIDER_WIDTH),
                                );
                                ui.end_row();
                            }
                        });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.horizontal(|ui| {
                    checkbox(ui, setter, &params.cab, "Cabinet");
                    let current = params.cab_ir();
                    let shown = if current.is_empty() { NO_IR } else { &current };
                    let mut chosen = None;
                    egui::ComboBox::from_id_salt("cab-ir")
                        .width(220.0)
                        .selected_text(shown)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(current.is_empty(), NO_IR).clicked() {
                                chosen = Some(String::new());
                            }
                            for name in &gui.irs {
                                if ui.selectable_label(*name == current, name).clicked() {
                                    chosen = Some(name.clone());
                                }
                            }
                        });
                    if ui
                        .button("↻")
                        .on_hover_text("Read the folder again")
                        .clicked()
                    {
                        gui.rescan();
                    }
                    if ui
                        .button("Folder")
                        .on_hover_text("Open the IR folder")
                        .clicked()
                    {
                        reveal(&gui.dir);
                    }
                    if let Some(name) = chosen.filter(|n| *n != current) {
                        shared.select(&gui.dir, &name);
                        *params.cab_ir.write().unwrap_or_else(|e| e.into_inner()) = name;
                    }
                });
                let hint = if gui.irs.is_empty() {
                    format!("No IR yet: put .wav files in {}", gui.dir.display())
                } else {
                    shared.status()
                };
                ui.label(RichText::new(hint).small().weak());
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Double-click a slider to reset it.")
                        .small()
                        .weak(),
                );
            });
        },
    )
}
