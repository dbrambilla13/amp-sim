//! The amplifier as a plugin. All the sound is in `amp-core`; this crate maps host parameters
//! onto [`Controls`] and feeds blocks through.

use std::num::NonZeroU32;
use std::sync::Arc;

use amp_core::{Amp, Archetype, Controls};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;

mod editor;

pub struct AmpPlugin {
    params: Arc<AmpParams>,
    amp: Amp,
}

#[derive(Enum, Debug, Clone, Copy, PartialEq)]
enum Style {
    #[id = "chime"]
    #[name = "British Chime"]
    Chime,
    #[id = "clean"]
    #[name = "American Clean"]
    Clean,
    #[id = "crunch"]
    #[name = "British Crunch"]
    Crunch,
}

impl From<Style> for Archetype {
    fn from(style: Style) -> Self {
        match style {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
        }
    }
}

/// Parameter ids are stored in hosts' projects: never rename them.
#[derive(Params)]
struct AmpParams {
    /// Window size, saved with the project.
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,
    #[id = "style"]
    style: EnumParam<Style>,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "bass"]
    bass: FloatParam,
    #[id = "mid"]
    mid: FloatParam,
    #[id = "treble"]
    treble: FloatParam,
    #[id = "presence"]
    presence: FloatParam,
    #[id = "master"]
    master: FloatParam,
    #[id = "input"]
    input_db: FloatParam,
    #[id = "output"]
    output_db: FloatParam,
    #[id = "spkload"]
    speaker_load: BoolParam,
}

const DEFAULT_INPUT_DB: f32 = 12.0;

/// A 0–10 knob, as on the amp. `amp-core` smooths the changes, so no host smoother here.
fn knob(name: &str) -> FloatParam {
    FloatParam::new(
        name,
        5.0,
        FloatRange::Linear {
            min: 0.0,
            max: 10.0,
        },
    )
    .with_step_size(0.1)
    .with_value_to_string(formatters::v2s_f32_rounded(1))
}

impl Default for AmpParams {
    fn default() -> Self {
        Self {
            editor_state: editor::default_state(),
            style: EnumParam::new("Style", Style::Clean),
            gain: knob("Gain"),
            bass: knob("Bass"),
            mid: knob("Mid"),
            treble: knob("Treble"),
            presence: knob("Presence"),
            master: knob("Master"),
            // An interface's instrument input reaches 0 dBFS at about 3-5 V: with the strongest
            // strums peaking near -12 dBFS, +12 dB puts about 1 V into the amp, like a guitar.
            input_db: FloatParam::new(
                "Input",
                DEFAULT_INPUT_DB,
                FloatRange::Linear {
                    min: -12.0,
                    max: 30.0,
                },
            )
            .with_step_size(0.1)
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),
            output_db: FloatParam::new(
                "Output",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 12.0,
                },
            )
            .with_step_size(0.1)
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),
            speaker_load: BoolParam::new("Speaker load", true),
        }
    }
}

impl AmpParams {
    fn controls(&self) -> Controls {
        Controls {
            archetype: self.style.value().into(),
            gain: self.gain.value() / 10.0,
            bass: self.bass.value() / 10.0,
            mid: self.mid.value() / 10.0,
            treble: self.treble.value() / 10.0,
            presence: self.presence.value() / 10.0,
            master: self.master.value() / 10.0,
            input_db: self.input_db.value(),
            output_db: self.output_db.value(),
            speaker_load: self.speaker_load.value(),
        }
    }
}

impl Default for AmpPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(AmpParams::default()),
            amp: Amp::new(48_000.0),
        }
    }
}

impl Plugin for AmpPlugin {
    const NAME: &'static str = "Amp Sim";
    const VENDOR: &'static str = "amp-sim";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // A guitar is mono. On a stereo track the left channel is processed and copied to the right.
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone())
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.amp.set_sample_rate(buffer_config.sample_rate);
        self.amp.set_controls(self.params.controls());
        self.amp.reset();
        true
    }

    fn reset(&mut self) {
        self.amp.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.amp.set_controls(self.params.controls());
        let channels = buffer.as_slice();
        if let Some((first, rest)) = channels.split_first_mut() {
            self.amp.process(first);
            for other in rest {
                other.copy_from_slice(first);
            }
        }
        ProcessStatus::Normal
    }
}

impl ClapPlugin for AmpPlugin {
    const CLAP_ID: &'static str = "dev.amp-sim.amp";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Circuit-modeled guitar amplifier in three styles");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Distortion,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

nih_export_clap!(AmpPlugin);

#[cfg(feature = "vst3")]
impl Vst3Plugin for AmpPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"AmpSimTriArchtyp";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Distortion];
}

// The pinned vst3-sys expands to `vtable!(…;)` in expression position. Rust 1.100 reports it as
// a future-incompatibility lint here (rust-lang/rust#79813); when it becomes a hard error the
// VST3 build needs a fixed vst3-sys. `unknown_lints` keeps older compilers quiet.
#[cfg(feature = "vst3")]
#[allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
mod vst3_export {
    use super::AmpPlugin;
    nih_plug::nih_export_vst3!(AmpPlugin);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_noon() {
        let c = AmpParams::default().controls();
        assert_eq!(c.archetype, Archetype::AmericanClean);
        assert_eq!(c.gain, 0.5);
        assert_eq!(c.input_db, DEFAULT_INPUT_DB);
        assert!(c.speaker_load);
    }
}
