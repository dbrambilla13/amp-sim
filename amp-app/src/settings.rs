//! What the app remembers between runs: the audio setup and the amp's controls, as JSON in
//! `~/Library/Application Support/Amp Sim/settings.json` (`~/.config/amp-sim` elsewhere;
//! `AMP_SIM_SETTINGS` names another file).

use std::path::PathBuf;

use amp_core::{Archetype, Controls};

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
}

impl Style {
    pub const ALL: [(Style, &'static str); 4] = [
        (Style::Chime, "British Chime"),
        (Style::Clean, "American Clean"),
        (Style::Crunch, "British Crunch"),
        (Style::Lead, "British Lead"),
    ];

    /// Output level the style starts from, in dB: the British Crunch and Lead are the loudest
    /// at noon.
    pub fn default_output_db(self) -> f32 {
        match self {
            Style::Crunch | Style::Lead => -12.0,
            Style::Chime | Style::Clean => 0.0,
        }
    }

    pub fn archetype(self) -> Archetype {
        match self {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
            Style::Lead => Archetype::BritishLead,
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

    fn clean() -> Self {
        Self::noon(Style::Clean.default_output_db())
    }

    fn crunch() -> Self {
        Self::noon(Style::Crunch.default_output_db())
    }

    fn lead() -> Self {
        Self::noon(Style::Lead.default_output_db())
    }

    fn chime() -> Self {
        Self::noon(Style::Chime.default_output_db())
    }
}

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
    #[serde(default = "Knobs::clean")]
    pub clean: Knobs,
    #[serde(default = "Knobs::crunch")]
    pub crunch: Knobs,
    #[serde(default = "Knobs::lead")]
    pub lead: Knobs,
    #[serde(default = "Knobs::chime")]
    pub chime: Knobs,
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
}

impl Default for Amp {
    fn default() -> Self {
        Self {
            style: Style::Clean,
            input_db: DEFAULT_INPUT_DB,
            clean: Knobs::clean(),
            crunch: Knobs::crunch(),
            lead: Knobs::lead(),
            chime: Knobs::chime(),
            speaker_load: true,
            jumped: false,
            pedal: Pedal::default(),
            cab: true,
            cab_ir: String::new(),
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
        }
    }

    pub fn knobs_mut(&mut self) -> &mut Knobs {
        match self.style {
            Style::Chime => &mut self.chime,
            Style::Clean => &mut self.clean,
            Style::Crunch => &mut self.crunch,
            Style::Lead => &mut self.lead,
        }
    }

    pub fn controls(&self) -> Controls {
        let k = self.knobs();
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
                on: self.pedal.on,
                drive: self.pedal.drive / 10.0,
                tone: self.pedal.tone / 10.0,
                level: self.pedal.level / 10.0,
            },
        }
    }

    /// What the audio thread needs.
    pub fn live(&self) -> Live {
        Live {
            controls: self.controls(),
            cab: self.cab,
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
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Amp Sim/settings.json")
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
        // Settings saved before the British Lead existed start it at noon.
        assert_eq!(partial.amp.lead, Knobs::noon(-12.0));
        assert_eq!(partial.audio.buffer, DEFAULT_BUFFER);
        assert_eq!(partial.amp.input_db, DEFAULT_INPUT_DB);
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
        assert_eq!(amp.crunch.output_db, -12.0);
        amp.style = Style::Crunch;
        amp.knobs_mut().gain = 8.0;
        assert_eq!(amp.controls().gain, 0.8);
        amp.style = Style::Clean;
        assert_eq!(amp.controls().gain, 0.5);
        assert_eq!(amp.controls().output_db, 0.0);
    }
}
