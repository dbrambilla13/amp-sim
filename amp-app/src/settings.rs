//! What the app remembers between runs: the audio setup and the amp's controls, as JSON in
//! `~/Library/Application Support/Amp Sim/settings.json` (`%APPDATA%\Amp Sim` on Windows,
//! `~/.config/amp-sim` elsewhere; `AMP_SIM_SETTINGS` names another file).

use std::path::PathBuf;

use amp_core::{
    Archetype, Controls, DelayControls, DelayKind, FilterControls, GateControls, PathControls,
    ReverbControls, ReverbKind,
};
use amp_ui::grid::MAX_ROWS;
use amp_ui::{BlockId, BlockKind, Grid};

use crate::audio::Live;
use serde::{Deserialize, Serialize};

/// Buffer sizes offered, in samples.
pub const BUFFERS: [u32; 6] = [32, 64, 128, 256, 512, 1024];
pub const DEFAULT_BUFFER: u32 = 128;
pub const DEFAULT_INPUT_DB: f32 = 12.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    /// Device names; `None` is the system default.
    pub input: Option<String>,
    pub output: Option<String>,
    /// The guitar's channel on the input device, from 0.
    pub input_channel: usize,
    /// The first of the two output channels (one, on a mono output), from 0.
    pub output_channel: usize,
    /// `None`: the input device's own rate.
    pub sample_rate: Option<u32>,
    pub buffer: u32,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            input_channel: 0,
            output_channel: 0,
            sample_rate: None,
            buffer: DEFAULT_BUFFER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Style {
    Chime,
    Clean,
    Crunch,
    Lead,
    Boutique,
    Modern,
}

impl Style {
    pub fn archetype(self) -> Archetype {
        match self {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
            Style::Lead => Archetype::BritishLead,
            Style::Boutique => Archetype::BoutiqueCrunch,
            Style::Modern => Archetype::ModernHighGain,
        }
    }
}

impl From<Archetype> for Style {
    fn from(archetype: Archetype) -> Self {
        match archetype {
            Archetype::BritishChime => Style::Chime,
            Archetype::AmericanClean => Style::Clean,
            Archetype::BritishCrunch => Style::Crunch,
            Archetype::BritishLead => Style::Lead,
            Archetype::BoutiqueCrunch => Style::Boutique,
            Archetype::ModernHighGain => Style::Modern,
        }
    }
}

/// One amp's own controls, as the window shows them: knobs from 0 to 10, Output in dB. Each
/// style keeps its own, so switching style brings its settings back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Knobs {
    pub gain: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub presence: f32,
    pub master: f32,
    pub output_db: f32,
}

impl Knobs {
    /// Everything at noon, Output at `output_db`.
    pub fn noon(output_db: f32) -> Self {
        Self {
            gain: 5.0,
            bass: 5.0,
            mid: 5.0,
            treble: 5.0,
            presence: 5.0,
            master: 5.0,
            output_db,
        }
    }
}

/// Every style starts at the same Output: the archetypes match in level at noon.
impl Default for Knobs {
    fn default() -> Self {
        Self::noon(0.0)
    }
}

/// The overdrive pedal in front of the amp. Knobs 0–10.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pedal {
    pub on: bool,
    pub drive: f32,
    pub tone: f32,
    pub level: f32,
}

impl Default for Pedal {
    fn default() -> Self {
        Self {
            on: false,
            drive: 5.0,
            tone: 5.0,
            level: 5.0,
        }
    }
}

/// The amp: the style, the guitar's Input, each style's own knobs, the load and the cabinet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Amp {
    pub style: Style,
    pub input_db: f32,
    pub clean: Knobs,
    pub crunch: Knobs,
    pub lead: Knobs,
    pub chime: Knobs,
    pub boutique: Knobs,
    pub modern: Knobs,
    pub speaker_load: bool,
    /// The Crunch's inputs jumped.
    #[serde(default)]
    pub jumped: bool,
    /// The overdrive pedal.
    #[serde(default)]
    pub pedal: Pedal,
    pub cab: bool,
    /// The IR's file name in `amp_ir::ir_dir()`; empty for none.
    pub cab_ir: String,
    /// The five-slot rack of settings saved before the grid: read only to open them.
    pub rack: u64,
    /// The block grid (`Grid::encode`); empty in settings saved with the rack.
    pub grid: String,
    /// The amp block on, or bypassed.
    pub amp_on: bool,
    /// The In block's noise gate.
    pub gate: Gate,
    /// The delay, after the cabinet.
    pub delay: Delay,
    /// The reverb block.
    pub reverb: ReverbSettings,
    /// The Out block's filters.
    pub filters: Filters,
    /// Each row's level and pan where it merges: the main row first, then the branches.
    pub paths: [PathMix; MAX_ROWS],
}

/// A path's level (dB) and pan (-1 left to 1 right), as saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PathMix {
    pub level_db: f32,
    pub pan: f32,
}

impl From<PathMix> for PathControls {
    fn from(p: PathMix) -> Self {
        PathControls {
            level_db: p.level_db,
            pan: p.pan,
        }
    }
}

/// The delay's kind, as saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DelayType {
    #[default]
    Analog,
    Tape,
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

/// The delay. Time in milliseconds, knobs 0–10.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Delay {
    pub on: bool,
    pub kind: DelayType,
    pub time_ms: f32,
    pub feedback: f32,
    pub tone: f32,
    pub mix: f32,
}

/// The reverb block. Knobs 0–10, as on the window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReverbSettings {
    pub on: bool,
    pub kind: ReverbType,
    pub decay: f32,
    pub tone: f32,
    pub mix: f32,
}

impl Default for Delay {
    fn default() -> Self {
        let d = DelayControls::default();
        Self {
            on: d.on,
            kind: d.kind.into(),
            time_ms: d.time_ms,
            feedback: d.feedback * 10.0,
            tone: d.tone * 10.0,
            mix: d.mix * 10.0,
        }
    }
}

/// The reverb's kind, as saved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReverbType {
    #[default]
    Spring,
    Room,
    Plate,
    Hall,
}

impl ReverbType {
    /// In the order of the window's choice ([`amp_ui::REVERB_KINDS`]).
    const ALL: [ReverbType; 4] = [
        ReverbType::Spring,
        ReverbType::Room,
        ReverbType::Plate,
        ReverbType::Hall,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or_default()
    }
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

impl Default for ReverbSettings {
    fn default() -> Self {
        let r = ReverbControls::default();
        Self {
            on: r.on,
            kind: ReverbType::default(),
            decay: r.decay * 10.0,
            tone: r.tone * 10.0,
            mix: r.mix * 10.0,
        }
    }
}

impl ReverbSettings {
    pub fn controls(&self) -> ReverbControls {
        ReverbControls {
            on: self.on,
            kind: self.kind.into(),
            decay: self.decay / 10.0,
            tone: self.tone / 10.0,
            mix: self.mix / 10.0,
        }
    }
}

/// The In block's noise gate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gate {
    pub on: bool,
    pub threshold_db: f32,
    pub release_ms: f32,
}

impl Default for Gate {
    fn default() -> Self {
        let g = GateControls::default();
        Self {
            on: g.on,
            threshold_db: g.threshold_db,
            release_ms: g.release_ms,
        }
    }
}

/// The Out block's filters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filters {
    pub high_pass: bool,
    pub high_pass_hz: f32,
    pub low_pass: bool,
    pub low_pass_hz: f32,
}

impl Default for Filters {
    fn default() -> Self {
        let f = FilterControls::default();
        Self {
            high_pass: f.high_pass,
            high_pass_hz: f.high_pass_hz,
            low_pass: f.low_pass,
            low_pass_hz: f.low_pass_hz,
        }
    }
}

impl Default for Amp {
    fn default() -> Self {
        Self {
            style: Style::Clean,
            input_db: DEFAULT_INPUT_DB,
            clean: Knobs::default(),
            crunch: Knobs::default(),
            lead: Knobs::default(),
            chime: Knobs::default(),
            boutique: Knobs::default(),
            modern: Knobs::default(),
            speaker_load: true,
            jumped: false,
            pedal: Pedal::default(),
            cab: true,
            cab_ir: String::new(),
            rack: amp_ui::grid::DEFAULT_RACK_BITS,
            grid: String::new(),
            amp_on: true,
            gate: Gate::default(),
            delay: Delay::default(),
            reverb: ReverbSettings::default(),
            filters: Filters::default(),
            paths: [PathMix::default(); MAX_ROWS],
        }
    }
}

impl Amp {
    /// The chosen style's knobs.
    pub fn knobs(&self) -> &Knobs {
        match self.style {
            Style::Chime => &self.chime,
            Style::Clean => &self.clean,
            Style::Crunch => &self.crunch,
            Style::Lead => &self.lead,
            Style::Boutique => &self.boutique,
            Style::Modern => &self.modern,
        }
    }

    pub fn knobs_mut(&mut self) -> &mut Knobs {
        match self.style {
            Style::Chime => &mut self.chime,
            Style::Clean => &mut self.clean,
            Style::Crunch => &mut self.crunch,
            Style::Lead => &mut self.lead,
            Style::Boutique => &mut self.boutique,
            Style::Modern => &mut self.modern,
        }
    }

    /// The grid, or for settings saved with the rack, the rack as a grid.
    pub fn grid(&self) -> Grid {
        Grid::decode(&self.grid).unwrap_or_else(|| Grid::from_rack_bits(self.rack))
    }

    pub fn set_grid(&mut self, grid: Grid) {
        self.grid = grid.encode();
    }

    pub fn controls(&self) -> Controls {
        let k = self.knobs();
        let grid = self.grid();
        // A block out of the grid is off.
        let has = |kind| grid.contains(BlockId::new(kind, 0));
        Controls {
            archetype: self.style.archetype(),
            gain: k.gain / 10.0,
            bass: k.bass / 10.0,
            mid: k.mid / 10.0,
            treble: k.treble / 10.0,
            presence: k.presence / 10.0,
            master: k.master / 10.0,
            input_db: self.input_db,
            output_db: k.output_db,
            speaker_load: self.speaker_load,
            jumped: self.jumped,
            overdrive: amp_core::OverdriveControls {
                on: self.pedal.on && has(BlockKind::Overdrive),
                drive: self.pedal.drive / 10.0,
                tone: self.pedal.tone / 10.0,
                level: self.pedal.level / 10.0,
            },
            amp_on: self.amp_on && has(BlockKind::Amp),
            gate: GateControls {
                on: self.gate.on && grid.has_input(),
                threshold_db: self.gate.threshold_db,
                release_ms: self.gate.release_ms,
            },
        }
    }

    /// What the audio thread needs.
    pub fn live(&self) -> Live {
        Live {
            controls: self.controls(),
            cab: self.cab && self.grid().contains(BlockId::new(BlockKind::Cab, 0)),
            delay: DelayControls {
                on: self.delay.on && self.grid().contains(BlockId::new(BlockKind::Delay, 0)),
                kind: self.delay.kind.into(),
                time_ms: self.delay.time_ms,
                feedback: self.delay.feedback / 10.0,
                tone: self.delay.tone / 10.0,
                mix: self.delay.mix / 10.0,
            },
            reverb: ReverbControls {
                on: self.reverb.on && self.grid().contains(BlockId::new(BlockKind::Reverb, 0)),
                ..self.reverb.controls()
            },
            filters: FilterControls {
                high_pass: self.filters.high_pass && self.grid().has_output(),
                high_pass_hz: self.filters.high_pass_hz,
                low_pass: self.filters.low_pass && self.grid().has_output(),
                low_pass_hz: self.filters.low_pass_hz,
            },
            paths: self.paths.map(PathControls::from),
            grid: self.grid(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub audio: Audio,
    pub amp: Amp,
}

pub fn path() -> PathBuf {
    if let Some(p) = std::env::var_os("AMP_SIM_SETTINGS") {
        return PathBuf::from(p);
    }
    let home = amp_ir::home_dir();
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Amp Sim/settings.json")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"))
            .join("Amp Sim")
            .join("settings.json")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("amp-sim/settings.json")
    }
}

impl Settings {
    /// The saved settings, or the defaults if there are none or they do not parse.
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_fills_missing_fields() {
        let mut s = Settings::default();
        s.audio.input = Some("Interface".into());
        s.audio.input_channel = 1;
        s.amp.crunch.gain = 7.5;
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        let partial: Settings = serde_json::from_str(r#"{"amp":{"crunch":{"gain":3.0}}}"#).unwrap();
        assert_eq!(partial.amp.crunch.gain, 3.0);
        assert_eq!(partial.amp.chime, Knobs::noon(0.0));
        // Settings saved before newer styles or the rack existed start at noon / default rack.
        assert_eq!(partial.amp.lead, Knobs::noon(0.0));
        assert_eq!(partial.amp.boutique, Knobs::noon(0.0));
        assert_eq!(partial.amp.modern, Knobs::noon(0.0));
        assert_eq!(partial.amp.grid(), Grid::default());
        assert_eq!(partial.audio.buffer, DEFAULT_BUFFER);
        assert_eq!(partial.amp.input_db, DEFAULT_INPUT_DB);
    }

    #[test]
    fn removing_blocks_from_the_grid_bypasses_them() {
        let mut amp = Amp::default();
        amp.pedal.on = true;
        assert!(amp.live().controls.overdrive.on);
        assert!(amp.live().cab);
        assert!(amp.live().controls.amp_on);

        let mut grid = amp.grid();
        assert!(grid.remove(0, 0));
        assert!(grid.remove(0, 1));
        assert!(grid.remove(0, 2));
        amp.set_grid(grid);

        assert!(!amp.live().controls.overdrive.on);
        assert!(!amp.live().cab);
        assert!(!amp.live().controls.amp_on);
    }

    #[test]
    fn settings_saved_with_the_rack_open_as_a_grid() {
        let amp = Amp {
            rack: 0x3_0021,
            grid: String::new(),
            ..Amp::default()
        };
        let grid = amp.grid();
        assert_eq!(grid.get(0, 4), Some(BlockId::new(BlockKind::Cab, 0)));
        assert!(grid.has_input() && grid.has_output());
    }

    #[test]
    fn defaults_are_noon() {
        let c = Amp::default().controls();
        assert_eq!(c.archetype, Archetype::AmericanClean);
        assert_eq!(c.gain, 0.5);
        assert!(c.speaker_load);
        assert!(!c.jumped);
    }

    #[test]
    fn each_style_keeps_its_own_knobs() {
        let mut amp = Amp::default();
        assert_eq!(amp.crunch.output_db, 0.0);
        amp.style = Style::Crunch;
        amp.knobs_mut().gain = 8.0;
        assert_eq!(amp.controls().gain, 0.8);
        amp.style = Style::Clean;
        assert_eq!(amp.controls().gain, 0.5);
        assert_eq!(amp.controls().output_db, 0.0);
    }
}
