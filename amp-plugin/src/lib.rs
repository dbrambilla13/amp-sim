//! The amplifier as a plugin. All the sound is in `amp-core`; this crate maps host parameters
//! onto [`Controls`] and feeds blocks through.

use std::num::NonZeroU32;
use std::sync::atomic::Ordering;
use std::sync::{Arc, RwLock};

use amp_core::{Amp, Archetype, Cabinet, Controls, Smoothed};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;

mod cab;
mod editor;

use cab::CabShared;

pub struct AmpPlugin {
    params: Arc<AmpParams>,
    amp: Amp,
    cab: Option<Box<Cabinet>>,
    shared: Arc<CabShared>,
    /// 1 with the cabinet in, 0 bypassed: a short crossfade, so the switch does not click.
    cab_mix: Smoothed,
    /// The cabinet was skipped while bypassed: clear its history before it plays again.
    cab_stale: bool,
    dry: Vec<f32>,
    /// The layout has two inputs, so Input channel chooses between them.
    stereo_in: bool,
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

/// Which of a stereo input's two channels carries the guitar. The amp is mono: the other one is
/// ignored. On a mono track there is only one, and this does nothing.
#[derive(Enum, Debug, Clone, Copy, PartialEq)]
enum InputChannel {
    #[id = "in1"]
    #[name = "Input 1"]
    One,
    #[id = "in2"]
    #[name = "Input 2"]
    Two,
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
    #[id = "inch"]
    input_channel: EnumParam<InputChannel>,
    #[id = "input"]
    input_db: FloatParam,
    #[id = "output"]
    output_db: FloatParam,
    #[id = "spkload"]
    speaker_load: BoolParam,
    #[id = "cab"]
    cab: BoolParam,
    /// The cabinet IR's file name in [`cab::ir_dir`], saved with the project.
    #[persist = "cab-ir"]
    cab_ir: Arc<RwLock<String>>,
}

const DEFAULT_INPUT_DB: f32 = 12.0;
const CAB_FADE_MS: f32 = 10.0;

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
            input_channel: EnumParam::new("Input channel", InputChannel::One),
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
            cab: BoolParam::new("Cab", true),
            cab_ir: Arc::new(RwLock::new(String::new())),
        }
    }
}

impl AmpParams {
    fn cab_ir(&self) -> String {
        self.cab_ir
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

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
            cab: None,
            shared: Arc::new(CabShared::default()),
            cab_mix: Smoothed::new(1.0, CAB_FADE_MS, 48_000.0),
            cab_stale: false,
            dry: Vec::new(),
            stereo_in: false,
        }
    }
}

impl Plugin for AmpPlugin {
    const NAME: &'static str = "Amp Sim";
    const VENDOR: &'static str = "amp-sim";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // A guitar is mono. On a stereo track (or the app on a two-input interface) one channel,
    // chosen with Input channel, is processed and copied to every output.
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
        // An interface that shows one input and two outputs (the app needs an exact match).
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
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
        editor::create(self.params.clone(), self.shared.clone())
    }

    fn initialize(
        &mut self,
        layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.stereo_in = layout.main_input_channels.map(NonZeroU32::get) == Some(2);
        self.amp.set_sample_rate(buffer_config.sample_rate);
        self.amp.set_controls(self.params.controls());
        self.amp.reset();
        self.dry = vec![0.0; buffer_config.max_buffer_size as usize];
        self.cab_mix = Smoothed::new(1.0, CAB_FADE_MS, buffer_config.sample_rate);
        self.load_cab(buffer_config.sample_rate as u32);
        true
    }

    fn reset(&mut self) {
        self.amp.reset();
        if let Some(cab) = &mut self.cab {
            cab.reset();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.amp.set_controls(self.params.controls());
        self.take_new_cab();
        let channels = buffer.as_slice();
        if let Some((first, rest)) = channels.split_first_mut() {
            if self.stereo_in && self.params.input_channel.value() == InputChannel::Two {
                if let Some(second) = rest.first() {
                    first.copy_from_slice(second);
                }
            }
            self.amp.process(first);
            self.process_cab(first, self.params.cab.value());
            for other in rest {
                other.copy_from_slice(first);
            }
        }
        ProcessStatus::Normal
    }
}

impl AmpPlugin {
    /// Load the saved IR (or, the first time, the first one in the folder) for `sample_rate`.
    /// Runs in `initialize`, off the audio thread.
    fn load_cab(&mut self, sample_rate: u32) {
        self.shared
            .sample_rate
            .store(sample_rate, Ordering::Relaxed);
        let dir = cab::ir_dir();
        let mut name = self.params.cab_ir();
        if name.is_empty() {
            if let Some(first) = cab::list_irs(&dir).into_iter().next() {
                name = first;
                *self
                    .params
                    .cab_ir
                    .write()
                    .unwrap_or_else(|e| e.into_inner()) = name.clone();
            }
        }
        // A load from the window that the audio thread has not taken yet is superseded.
        let pending = {
            let mut slot = self.shared.slot.lock().unwrap_or_else(|e| e.into_inner());
            slot.fresh = false;
            slot.cab.take()
        };
        drop(pending);
        self.cab = None;
        if name.is_empty() {
            self.shared.set_status(String::new());
            return;
        }
        match cab::load(&dir, &name, sample_rate) {
            Ok(cab) => {
                self.shared.set_status(cab::describe(&cab, sample_rate));
                self.cab = Some(Box::new(cab));
            }
            Err(err) => self.shared.set_status(format!("{name}: {err}")),
        }
    }

    /// Swap in a cabinet the window loaded, leaving the old one in the slot for the window to
    /// free. Never blocks: if the window holds the lock, try again next block.
    fn take_new_cab(&mut self) {
        if let Ok(mut slot) = self.shared.slot.try_lock() {
            if slot.fresh {
                slot.fresh = false;
                std::mem::swap(&mut self.cab, &mut slot.cab);
                if let Some(cab) = &mut self.cab {
                    cab.reset();
                }
            }
        }
    }

    /// Run the cabinet on `block`, crossfading towards bypass when `on` is false.
    fn process_cab(&mut self, block: &mut [f32], on: bool) {
        let Some(cab) = &mut self.cab else {
            return;
        };
        self.cab_mix.set_target(if on { 1.0 } else { 0.0 });
        if !on && self.cab_mix.next_value() < 1e-4 {
            self.cab_mix.snap();
            self.cab_stale = true;
            return;
        }
        if self.cab_stale {
            cab.reset();
            self.cab_stale = false;
        }
        let dry = &mut self.dry[..block.len()];
        dry.copy_from_slice(block);
        cab.process(block);
        for (out, &d) in block.iter_mut().zip(dry.iter()) {
            let mix = self.cab_mix.next_value();
            *out = d + mix * (*out - d);
        }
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

    #[test]
    fn cab_bypass_crossfades_and_stays_aligned() {
        let mut plugin = AmpPlugin {
            dry: vec![0.0; 64],
            cab: Some(Box::new(Cabinet::new(&[0.0, 1.0]))),
            ..Default::default()
        };
        // Cab on (default): a one-sample delay.
        let mut block: Vec<f32> = (1..=64).map(|i| i as f32).collect();
        plugin.process_cab(&mut block, true);
        assert_eq!(block[0], 0.0);
        assert_eq!(block[10], 10.0);
        // Bypassed long enough, the dry signal comes through untouched.
        for _ in 0..200 {
            let mut b = vec![1.0; 64];
            plugin.process_cab(&mut b, false);
        }
        let mut b: Vec<f32> = (0..64).map(|i| i as f32).collect();
        let expect = b.clone();
        plugin.process_cab(&mut b, false);
        assert_eq!(b, expect);
    }
}
