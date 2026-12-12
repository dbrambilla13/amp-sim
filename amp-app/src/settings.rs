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
}

impl Style {
    pub const ALL: [(Style, &'static str); 3] = [
        (Style::Chime, "British Chime"),
        (Style::Clean, "American Clean"),
        (Style::Crunch, "British Crunch"),
    ];

    pub fn archetype(self) -> Archetype {
        match self {
            Style::Chime => Archetype::BritishChime,
            Style::Clean => Archetype::AmericanClean,
            Style::Crunch => Archetype::BritishCrunch,
        }
    }
}

/// The amp's controls as the window shows them: knobs from 0 to 10, levels in dB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Amp {
    pub style: Style,
    pub input_db: f32,
    pub gain: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub presence: f32,
    pub master: f32,
    pub output_db: f32,
    pub speaker_load: bool,
    pub cab: bool,
    /// Output follows the guitar's loudness: with it on, Output 0 dB is unity.
    pub auto_output: bool,
    /// The IR's file name in `amp_ir::ir_dir()`; empty for none.
    pub cab_ir: String,
}

impl Default for Amp {
    fn default() -> Self {
        Self {
            style: Style::Clean,
            input_db: DEFAULT_INPUT_DB,
            gain: 5.0,
            bass: 5.0,
            mid: 5.0,
            treble: 5.0,
            presence: 5.0,
            master: 5.0,
            output_db: 0.0,
            speaker_load: true,
            cab: true,
            auto_output: false,
            cab_ir: String::new(),
        }
    }
}

impl Amp {
    pub fn controls(&self) -> Controls {
        Controls {
            archetype: self.style.archetype(),
            gain: self.gain / 10.0,
            bass: self.bass / 10.0,
            mid: self.mid / 10.0,
            treble: self.treble / 10.0,
            presence: self.presence / 10.0,
            master: self.master / 10.0,
            input_db: self.input_db,
            output_db: self.output_db,
            speaker_load: self.speaker_load,
        }
    }

    /// What the audio thread needs.
    pub fn live(&self) -> Live {
        Live {
            controls: self.controls(),
            cab: self.cab,
            auto_output: self.auto_output,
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
        s.amp.gain = 7.5;
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        let partial: Settings = serde_json::from_str(r#"{"amp":{"gain":3.0}}"#).unwrap();
        assert_eq!(partial.amp.gain, 3.0);
        assert_eq!(partial.audio.buffer, DEFAULT_BUFFER);
        assert_eq!(partial.amp.input_db, DEFAULT_INPUT_DB);
    }

    #[test]
    fn defaults_are_noon() {
        let c = Amp::default().controls();
        assert_eq!(c.archetype, Archetype::AmericanClean);
        assert_eq!(c.gain, 0.5);
        assert!(c.speaker_load);
    }
}
