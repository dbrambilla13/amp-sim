//! The plugin window: one row per control, in the amp's order. Every widget is a host parameter,
//! so automation, undo and the host's generic view stay in step with it.

use std::sync::Arc;

use nih_plug::prelude::*;
use nih_plug_egui::egui::{self, Color32, RichText};
use nih_plug_egui::{EguiState, create_egui_editor, widgets::ParamSlider};

use crate::{AmpParams, Style};

pub const WIDTH: u32 = 460;
pub const HEIGHT: u32 = 430;

const AMBER: Color32 = Color32::from_rgb(0xe8, 0xb0, 0x4a);

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(WIDTH, HEIGHT)
}

pub fn create(params: Arc<AmpParams>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        (),
        |_, _| {},
        move |ctx, setter, _| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(4.0);
                ui.heading(RichText::new("Amp Sim").color(AMBER).strong());
                ui.add_space(8.0);

                // Style: three buttons, one per archetype.
                ui.horizontal(|ui| {
                    for (style, label) in [
                        (Style::Chime, "British Chime"),
                        (Style::Clean, "American Clean"),
                        (Style::Crunch, "British Crunch"),
                    ] {
                        let selected = params.style.value() == style;
                        if ui.selectable_label(selected, label).clicked() && !selected {
                            setter.begin_set_parameter(&params.style);
                            setter.set_parameter(&params.style, style);
                            setter.end_set_parameter(&params.style);
                        }
                    }
                });
                ui.add_space(10.0);

                egui::Grid::new("controls")
                    .num_columns(2)
                    .spacing([16.0, 10.0])
                    .show(ui, |ui| {
                        let row = |ui: &mut egui::Ui, name: &str, param: &FloatParam| {
                            ui.label(name);
                            ui.add(ParamSlider::for_param(param, setter).with_width(300.0));
                            ui.end_row();
                        };
                        row(ui, "Input", &params.input_db);
                        row(ui, "Gain", &params.gain);
                        row(ui, "Bass", &params.bass);
                        row(ui, "Mid", &params.mid);
                        row(ui, "Treble", &params.treble);
                        row(ui, "Presence", &params.presence);
                        row(ui, "Master", &params.master);
                        row(ui, "Output", &params.output_db);
                    });
                ui.add_space(10.0);

                let mut speaker = params.speaker_load.value();
                if ui
                    .checkbox(&mut speaker, "Speaker load (off with a real cabinet)")
                    .changed()
                {
                    setter.begin_set_parameter(&params.speaker_load);
                    setter.set_parameter(&params.speaker_load, speaker);
                    setter.end_set_parameter(&params.speaker_load);
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Double-click a slider to reset it. No cabinet: add an IR after.",
                    )
                    .small()
                    .weak(),
                );
            });
        },
    )
}
