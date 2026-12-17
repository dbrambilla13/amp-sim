//! The amplifier as a plugin. All the sound is in `amp-core`; this crate maps host parameters
//! onto [`Controls`] and feeds blocks through.

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use amp_core::{
    Amp, Archetype, Controls, Delay, DelayControls, DelayKind, FilterControls, GateControls,
    NoiseGate, OutFilters, Pedal, Reverb, ReverbControls, ReverbKind, delay, filters, gate,
};
use amp_ui::{BlockId, BlockKind, Grid};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;

mod editor;

use amp_ir as cab;
use amp_ir::{CabShared, CabStage, LevelShared, LevelStage};

pub struct AmpPlugin {
    params: Arc<AmpParams>,
    /// The In block's gate, first.
    gate: NoiseGate,
    pedal: Pedal,
    amp: Amp,
    cab: CabStage,
    /// The delay, after the cabinet.
    delay: Delay,
    /// The reverb block, after the cabinet: mono in, stereo out on a stereo bus.
    reverb: Reverb,
    /// The Out block's filters, after the effects; the second for the right side of a stereo
    /// output.
    out_filters: OutFilters,
    out_filters_right: OutFilters,
    shared: Arc<CabShared>,
    levels: LevelStage,
    level_shared: Arc<LevelShared>,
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
    #[id = "lead"]
    #[name = "British Lead"]
    Lead,
    #[id = "boutique"]
    #[name = "Boutique Crunch"]
    Boutique,
    #[id = "modern"]
    #[name = "Modern High Gain"]
    Modern,
}

/// The delay block's kind. Ids are stored in hosts' projects: never rename them.
#[derive(Enum, Debug, Clone, Copy, PartialEq)]
enum DelayType {
    #[id = "analog"]
    #[name = "Analog"]
    Analog,
    #[id = "tape"]
    #[name = "Tape"]
    Tape,
    #[id = "digital"]
    #[name = "Digital"]
    Digital,
}

impl From<DelayType> for DelayKind {
    fn from(t: DelayType) -> Self {
        match t {
            DelayType::Analog => DelayKind::Analog,
            DelayType::Tape => DelayKind::Tape,
            DelayType::Digital => DelayKind::Digital,
        }
    }
}

impl From<DelayKind> for DelayType {
    fn from(k: DelayKind) -> Self {
        match k {
            DelayKind::Analog => DelayType::Analog,
            DelayKind::Tape => DelayType::Tape,
            DelayKind::Digital => DelayType::Digital,
        }
    }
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

/// The reverb's kinds, as the host shows them. Ids are saved in hosts' projects.
#[derive(Enum, Debug, Clone, Copy, PartialEq)]
pub(crate) enum ReverbType {
    #[id = "spring"]
    #[name = "Spring"]
    Spring,
    #[id = "room"]
    #[name = "Room"]
    Room,
    #[id = "plate"]
    #[name = "Plate"]
    Plate,
    #[id = "hall"]
    #[name = "Hall"]
    Hall,
}

impl From<ReverbType> for ReverbKind {
    fn from(t: ReverbType) -> Self {
        match t {
            ReverbType::Spring => ReverbKind::Spring,
            ReverbType::Room => ReverbKind::Room,
            ReverbType::Plate => ReverbKind::Plate,
            ReverbType::Hall => ReverbKind::Hall,
        }
    }
}

impl From<Style> for Archetype {
    fn from(style: Style) -> Self {
        match style {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
            Style::Lead => Archetype::BritishLead,
            Style::Boutique => Archetype::BoutiqueCrunch,
            Style::Modern => Archetype::ModernHighGain,
        }
    }
}

/// One amp's own controls. Each style keeps its own set, so switching style brings back its
/// settings. Parameter ids are stored in hosts' projects: never rename them.
#[derive(Params)]
struct AmpKnobs {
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
    #[id = "output"]
    output_db: FloatParam,
}

impl AmpKnobs {
    fn new() -> Self {
        Self {
            gain: knob("Gain"),
            bass: knob("Bass"),
            mid: knob("Mid"),
            treble: knob("Treble"),
            presence: knob("Presence"),
            master: knob("Master"),
            output_db: FloatParam::new(
                "Output",
                DEFAULT_OUTPUT_DB,
                FloatRange::Linear {
                    min: amp_core::OUTPUT_DB_RANGE.0,
                    max: amp_core::OUTPUT_DB_RANGE.1,
                },
            )
            .with_step_size(0.1)
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),
        }
    }
}

/// Output level every style starts from, in dB: each archetype's own output level
/// ([`amp_core::Chain::level_db`]) already brings it to [`amp_core::OUTPUT_TARGET_LUFS`] at noon.
const DEFAULT_OUTPUT_DB: f32 = 0.0;

/// Parameter ids are stored in hosts' projects: never rename them. American Clean keeps the
/// ids every style shared before each had its own set.
#[derive(Params)]
struct AmpParams {
    /// Window size, saved with the project. A new key for the rack window: sizes saved for the
    /// old one-column window would cut it.
    #[persist = "editor-state-rack"]
    editor_state: Arc<EguiState>,
    #[id = "style"]
    style: EnumParam<Style>,
    #[nested(group = "American Clean")]
    clean: AmpKnobs,
    #[nested(id_prefix = "crunch", group = "British Crunch")]
    crunch: AmpKnobs,
    #[nested(id_prefix = "chime", group = "British Chime")]
    chime: AmpKnobs,
    #[nested(id_prefix = "lead", group = "British Lead")]
    lead: AmpKnobs,
    #[nested(id_prefix = "boutique", group = "Boutique Crunch")]
    boutique: AmpKnobs,
    #[nested(id_prefix = "modern", group = "Modern High Gain")]
    modern: AmpKnobs,
    #[id = "inch"]
    input_channel: EnumParam<InputChannel>,
    #[id = "input"]
    input_db: FloatParam,
    #[id = "spkload"]
    speaker_load: BoolParam,
    #[id = "jumped"]
    jumped: BoolParam,
    #[id = "od_on"]
    od_on: BoolParam,
    #[id = "od_drive"]
    od_drive: FloatParam,
    #[id = "od_tone"]
    od_tone: FloatParam,
    #[id = "od_level"]
    od_level: FloatParam,
    #[id = "cab"]
    cab: BoolParam,
    /// The amp block on, or bypassed (the guitar passes clean).
    #[id = "amp_on"]
    amp_on: BoolParam,
    /// The In block's noise gate.
    #[id = "gate_on"]
    gate_on: BoolParam,
    #[id = "gate_thr"]
    gate_threshold: FloatParam,
    #[id = "gate_rel"]
    gate_release: FloatParam,
    /// The Out block's filters.
    #[id = "hpf_on"]
    high_pass_on: BoolParam,
    #[id = "hpf_hz"]
    high_pass_hz: FloatParam,
    #[id = "lpf_on"]
    low_pass_on: BoolParam,
    #[id = "lpf_hz"]
    low_pass_hz: FloatParam,
    /// The delay, after the cabinet.
    #[id = "dly_on"]
    dly_on: BoolParam,
    #[id = "dly_type"]
    dly_type: EnumParam<DelayType>,
    #[id = "dly_time"]
    dly_time: FloatParam,
    #[id = "dly_fb"]
    dly_feedback: FloatParam,
    #[id = "dly_tone"]
    dly_tone: FloatParam,
    #[id = "dly_mix"]
    dly_mix: FloatParam,
    /// The reverb block, after the cabinet. Off by default.
    #[id = "rev_on"]
    reverb_on: BoolParam,
    #[id = "rev_type"]
    reverb_type: EnumParam<ReverbType>,
    #[id = "rev_decay"]
    reverb_decay: FloatParam,
    #[id = "rev_tone"]
    reverb_tone: FloatParam,
    #[id = "rev_mix"]
    reverb_mix: FloatParam,
    /// The cabinet IR's file name in [`cab::ir_dir`], saved with the project.
    #[persist = "cab-ir"]
    cab_ir: Arc<RwLock<String>>,
    /// The five-slot rack of projects saved before the grid: read only to open them.
    #[persist = "rack"]
    rack: Arc<AtomicU64>,
    /// The block grid ([`Grid::encode`]), saved with the project; empty in projects saved with
    /// the rack.
    #[persist = "grid"]
    grid: Arc<RwLock<String>>,
    /// Which blocks are in the grid ([`Blocks`]), for the audio thread: set with the grid and
    /// in `initialize`, after a project loads.
    blocks: Arc<AtomicU64>,
}

/// Bits of [`AmpParams::blocks`]: a block out of the grid is off.
struct Blocks;

impl Blocks {
    const INPUT: u64 = 1;
    const OUTPUT: u64 = 1 << 1;
    const OVERDRIVE: u64 = 1 << 2;
    const AMP: u64 = 1 << 3;
    const CAB: u64 = 1 << 4;
    const DELAY: u64 = 1 << 5;
    const REVERB: u64 = 1 << 6;
    /// Above the flags: the main row's order ([`Grid::pack_row`]).
    const ROW_SHIFT: u32 = 32;

    fn of(grid: &Grid) -> u64 {
        let has = |kind, bit| {
            if grid.contains(BlockId::new(kind, 0)) {
                bit
            } else {
                0
            }
        };
        (u64::from(grid.pack_row()) << Self::ROW_SHIFT)
            | (u64::from(grid.has_input()) * Self::INPUT)
            | (u64::from(grid.has_output()) * Self::OUTPUT)
            | has(BlockKind::Overdrive, Self::OVERDRIVE)
            | has(BlockKind::Amp, Self::AMP)
            | has(BlockKind::Cab, Self::CAB)
            | has(BlockKind::Delay, Self::DELAY)
            | has(BlockKind::Reverb, Self::REVERB)
    }
}

const DEFAULT_INPUT_DB: f32 = 12.0;

/// A 0–10 knob starting at `default` (`0.0..=1.0`, as in `amp-core`).
fn knob_at(name: &str, default: f32) -> FloatParam {
    FloatParam::new(
        name,
        default * 10.0,
        FloatRange::Linear {
            min: 0.0,
            max: 10.0,
        },
    )
    .with_step_size(0.1)
    .with_value_to_string(formatters::v2s_f32_rounded(1))
}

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

/// A filter's corner frequency, on a logarithmic scale.
fn frequency(name: &str, default: f32, range: (f32, f32)) -> FloatParam {
    FloatParam::new(
        name,
        default,
        FloatRange::Skewed {
            min: range.0,
            max: range.1,
            factor: FloatRange::skew_factor(-2.0),
        },
    )
    .with_unit(" Hz")
    .with_value_to_string(formatters::v2s_f32_rounded(0))
}

impl Default for AmpParams {
    fn default() -> Self {
        Self {
            editor_state: editor::default_state(),
            style: EnumParam::new("Style", Style::Clean),
            clean: AmpKnobs::new(),
            crunch: AmpKnobs::new(),
            chime: AmpKnobs::new(),
            lead: AmpKnobs::new(),
            boutique: AmpKnobs::new(),
            modern: AmpKnobs::new(),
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
            speaker_load: BoolParam::new("Speaker load", true),
            jumped: BoolParam::new("Jumped inputs", false),
            od_on: BoolParam::new("Overdrive", false),
            od_drive: knob("Overdrive drive"),
            od_tone: knob("Overdrive tone"),
            od_level: knob("Overdrive level"),
            cab: BoolParam::new("Cab", true),
            amp_on: BoolParam::new("Amp", true),
            gate_on: BoolParam::new("Gate", false),
            gate_threshold: FloatParam::new(
                "Gate threshold",
                gate::DEFAULT_THRESHOLD_DB,
                FloatRange::Linear {
                    min: gate::THRESHOLD_DB_RANGE.0,
                    max: gate::THRESHOLD_DB_RANGE.1,
                },
            )
            .with_step_size(0.5)
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),
            gate_release: FloatParam::new(
                "Gate release",
                gate::DEFAULT_RELEASE_MS,
                FloatRange::Skewed {
                    min: gate::RELEASE_MS_RANGE.0,
                    max: gate::RELEASE_MS_RANGE.1,
                    factor: FloatRange::skew_factor(-1.0),
                },
            )
            .with_unit(" ms")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),
            high_pass_on: BoolParam::new("High-pass", false),
            high_pass_hz: frequency(
                "High-pass frequency",
                filters::DEFAULT_HIGH_PASS_HZ,
                filters::HIGH_PASS_HZ_RANGE,
            ),
            low_pass_on: BoolParam::new("Low-pass", false),
            low_pass_hz: frequency(
                "Low-pass frequency",
                filters::DEFAULT_LOW_PASS_HZ,
                filters::LOW_PASS_HZ_RANGE,
            ),
            dly_on: BoolParam::new("Delay", false),
            dly_type: EnumParam::new("Delay type", DelayKind::default().into()),
            dly_time: FloatParam::new(
                "Delay time",
                delay::DEFAULT_TIME_MS,
                FloatRange::Skewed {
                    min: delay::TIME_MS_RANGE.0,
                    max: delay::TIME_MS_RANGE.1,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_step_size(1.0)
            .with_unit(" ms")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),
            dly_feedback: knob_at("Delay feedback", DelayControls::default().feedback),
            dly_tone: knob_at("Delay tone", DelayControls::default().tone),
            dly_mix: knob_at("Delay mix", DelayControls::default().mix),
            reverb_on: BoolParam::new("Reverb", false),
            reverb_type: EnumParam::new("Reverb type", ReverbType::Spring),
            reverb_decay: knob("Reverb decay"),
            reverb_tone: knob("Reverb tone"),
            reverb_mix: FloatParam::new(
                "Reverb mix",
                ReverbControls::default().mix * 10.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 10.0,
                },
            )
            .with_step_size(0.1)
            .with_value_to_string(formatters::v2s_f32_rounded(1)),
            cab_ir: Arc::new(RwLock::new(String::new())),
            rack: Arc::new(AtomicU64::new(amp_ui::grid::DEFAULT_RACK_BITS)),
            grid: Arc::new(RwLock::new(String::new())),
            blocks: Arc::new(AtomicU64::new(Blocks::of(&Grid::default()))),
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

    /// The controls of `style`'s own amp.
    fn knobs(&self, style: Style) -> &AmpKnobs {
        match style {
            Style::Chime => &self.chime,
            Style::Clean => &self.clean,
            Style::Crunch => &self.crunch,
            Style::Lead => &self.lead,
            Style::Boutique => &self.boutique,
            Style::Modern => &self.modern,
        }
    }

    /// The grid, or for a project saved with the rack, the rack as a grid. Not for the audio
    /// thread: it reads [`AmpParams::blocks`].
    fn grid(&self) -> Grid {
        let text = self.grid.read().unwrap_or_else(|e| e.into_inner());
        Grid::decode(&text)
            .unwrap_or_else(|| Grid::from_rack_bits(self.rack.load(Ordering::Relaxed)))
    }

    fn set_grid(&self, grid: Grid) {
        *self.grid.write().unwrap_or_else(|e| e.into_inner()) = grid.encode();
        self.blocks.store(Blocks::of(&grid), Ordering::Relaxed);
    }

    fn has(&self, bit: u64) -> bool {
        self.blocks.load(Ordering::Relaxed) & bit != 0
    }

    /// The main row's blocks, left to right. Real-time safe.
    fn row(&self) -> impl Iterator<Item = BlockKind> + use<> {
        BlockKind::unpack_row((self.blocks.load(Ordering::Relaxed) >> Blocks::ROW_SHIFT) as u32)
    }

    /// A block out of the grid is off.
    fn controls(&self) -> Controls {
        let style = self.style.value();
        let archetype = Archetype::from(style);
        let k = self.knobs(style);
        let knob = |param: &FloatParam| param.value() / 10.0;
        Controls {
            archetype,
            gain: knob(&k.gain),
            bass: knob(&k.bass),
            mid: knob(&k.mid),
            treble: knob(&k.treble),
            presence: knob(&k.presence),
            master: knob(&k.master),
            input_db: self.input_db.value(),
            output_db: k.output_db.value(),
            speaker_load: self.speaker_load.value(),
            jumped: self.jumped.value(),
            overdrive: amp_core::OverdriveControls {
                on: self.od_on.value() && self.has(Blocks::OVERDRIVE),
                drive: self.od_drive.value() / 10.0,
                tone: self.od_tone.value() / 10.0,
                level: self.od_level.value() / 10.0,
            },
            amp_on: self.amp_on.value() && self.has(Blocks::AMP),
            gate: GateControls {
                on: self.gate_on.value() && self.has(Blocks::INPUT),
                threshold_db: self.gate_threshold.value(),
                release_ms: self.gate_release.value(),
            },
        }
    }

    fn reverb(&self) -> ReverbControls {
        ReverbControls {
            on: self.reverb_on.value() && self.has(Blocks::REVERB),
            kind: self.reverb_type.value().into(),
            decay: self.reverb_decay.value() / 10.0,
            tone: self.reverb_tone.value() / 10.0,
            mix: self.reverb_mix.value() / 10.0,
        }
    }

    /// A delay out of the grid is off; repeats already sounding fade on their own.
    fn delay(&self) -> DelayControls {
        DelayControls {
            on: self.dly_on.value() && self.has(Blocks::DELAY),
            kind: self.dly_type.value().into(),
            time_ms: self.dly_time.value(),
            feedback: self.dly_feedback.value() / 10.0,
            tone: self.dly_tone.value() / 10.0,
            mix: self.dly_mix.value() / 10.0,
        }
    }

    fn filters(&self) -> FilterControls {
        let out = self.has(Blocks::OUTPUT);
        FilterControls {
            high_pass: self.high_pass_on.value() && out,
            high_pass_hz: self.high_pass_hz.value(),
            low_pass: self.low_pass_on.value() && out,
            low_pass_hz: self.low_pass_hz.value(),
        }
    }
}

impl Default for AmpPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(AmpParams::default()),
            gate: NoiseGate::new(48_000.0),
            pedal: Pedal::new(48_000.0),
            amp: Amp::new(48_000.0),
            cab: CabStage::new(48_000.0, 0),
            delay: Delay::new(48_000.0),
            reverb: Reverb::new(48_000.0),
            out_filters: OutFilters::new(48_000.0),
            out_filters_right: OutFilters::new(48_000.0),
            shared: Arc::new(CabShared::default()),
            levels: LevelStage::new(48_000.0),
            level_shared: Arc::new(LevelShared::default()),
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
        // A mono input feeding a stereo bus.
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
        editor::create(
            self.params.clone(),
            self.shared.clone(),
            self.level_shared.clone(),
        )
    }

    fn initialize(
        &mut self,
        layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.stereo_in = layout.main_input_channels.map(NonZeroU32::get) == Some(2);
        // After a project loads: which blocks its grid holds.
        self.params
            .blocks
            .store(Blocks::of(&self.params.grid()), Ordering::Relaxed);
        let controls = self.params.controls();
        self.gate.set_sample_rate(buffer_config.sample_rate);
        self.gate.set_controls(controls.gate);
        self.gate.reset();
        self.amp.set_sample_rate(buffer_config.sample_rate);
        self.amp.set_controls(controls);
        self.amp.reset();
        self.pedal.set_sample_rate(buffer_config.sample_rate);
        self.pedal.set_oversampling(self.amp.oversampling());
        self.pedal
            .set_controls(controls.overdrive, controls.input_db);
        self.pedal.reset();
        self.cab = CabStage::new(
            buffer_config.sample_rate,
            buffer_config.max_buffer_size as usize,
        );
        self.load_cab(buffer_config.sample_rate as u32);
        self.delay.set_sample_rate(buffer_config.sample_rate);
        self.delay.set_controls(self.params.delay());
        self.delay.reset();
        self.reverb.set_sample_rate(buffer_config.sample_rate);
        self.reverb.set_controls(self.params.reverb());
        self.reverb.reset();
        for f in [&mut self.out_filters, &mut self.out_filters_right] {
            f.set_sample_rate(buffer_config.sample_rate);
            f.set_controls(self.params.filters());
            f.reset();
        }
        self.levels = LevelStage::new(buffer_config.sample_rate);
        true
    }

    fn reset(&mut self) {
        self.gate.reset();
        self.pedal.reset();
        self.amp.reset();
        self.cab.reset();
        self.delay.reset();
        self.reverb.reset();
        self.out_filters.reset();
        self.out_filters_right.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let controls = self.params.controls();
        self.gate.set_controls(controls.gate);
        self.pedal
            .set_controls(controls.overdrive, controls.input_db);
        self.amp.set_controls(controls);
        self.cab.take_new(&self.shared);
        let channels = buffer.as_slice();
        if let Some((first, rest)) = channels.split_first_mut() {
            if self.stereo_in && self.params.input_channel.value() == InputChannel::Two {
                if let Some(second) = rest.first() {
                    first.copy_from_slice(second);
                }
            }
            self.levels.before(first, &self.level_shared);
            self.gate.process(first);
            let cab_on = self.params.cab.value() && self.params.has(Blocks::CAB);
            self.delay.set_controls(self.params.delay());
            // The blocks in the grid's order; the reverb, stereo out, is always last.
            for kind in self.params.row() {
                match kind {
                    BlockKind::Overdrive => self.pedal.process(first),
                    BlockKind::Amp => self.amp.process(first),
                    BlockKind::Cab => self.cab.process(first, cab_on),
                    BlockKind::Delay => self.delay.process(first),
                    BlockKind::Reverb => {}
                }
            }
            self.reverb.set_controls(self.params.reverb());
            let filters = self.params.filters();
            self.out_filters.set_controls(filters);
            if let Some((second, others)) = rest.split_first_mut() {
                // Stereo out: the reverb gives each side its own wet signal.
                self.reverb.process_stereo(first, second);
                self.out_filters.process(first);
                self.out_filters_right.set_controls(filters);
                self.out_filters_right.process(second);
                self.levels.after(first, &self.level_shared);
                for other in others {
                    other.copy_from_slice(first);
                }
            } else {
                self.reverb.process(first);
                self.out_filters.process(first);
                self.levels.after(first, &self.level_shared);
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
        self.cab.set(None);
        if name.is_empty() {
            self.shared.set_status(String::new());
            return;
        }
        match cab::load(&dir, &name, sample_rate) {
            Ok(cab) => {
                self.shared.set_status(cab::describe(&cab, sample_rate));
                self.cab.set(Some(Box::new(cab)));
            }
            Err(err) => self.shared.set_status(format!("{name}: {err}")),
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
        assert!(!c.jumped);
    }

    #[test]
    fn each_style_keeps_its_own_settings() {
        let p = AmpParams::default();
        // Every style starts at the same Output: the archetypes match in level at noon.
        for k in [
            &p.clean,
            &p.crunch,
            &p.chime,
            &p.lead,
            &p.boutique,
            &p.modern,
        ] {
            assert_eq!(k.output_db.value(), 0.0);
        }
        // Ids: American Clean keeps the old ones, the others are prefixed.
        let ids: Vec<String> = p.param_map().into_iter().map(|(id, _, _)| id).collect();
        for id in [
            "gain",
            "output",
            "crunch_gain",
            "crunch_output",
            "chime_master",
            "lead_gain",
            "lead_output",
        ] {
            assert!(ids.iter().any(|i| i == id), "{id} missing from {ids:?}");
        }
        assert!(!ids.iter().any(|i| i == "autoout"));
    }
}
